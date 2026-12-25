//! The microphone of this PC: whether some program is listening, and muting it for all of them.
use super::meter::{self, Meter};
use super::pactl;
use crate::computer::repeat::Repeat;
use crate::input::Command;
use serde_json::{json, Value};

#[derive(Default)]
pub struct Microphones {
    /// The names of those that were muted from the dock.
    muted_here: Vec<String>,
    /// As they were the last time.
    known: Vec<Microphone>,
    meter: Meter,
    level: Option<u8>,
    line: Repeat,
}

#[derive(Clone, PartialEq, Debug)]
struct Microphone {
    name: String,
    muted: bool,
    in_use: bool,
    /// The one that programs take unless another is chosen.
    is_usual: bool,
}

impl Microphones {
    /// Does what was asked and says how the microphone is. heard receives how loud it is while it is
    /// in use.
    pub fn update(
        &mut self,
        commands: &[Command],
        heard: impl FnMut(u8) -> bool + Send + 'static,
        output: &mut impl FnMut(&str),
    ) {
        let Some(mut microphones) = read() else { return };
        for command in commands {
            if let Command::Microphone { muted } = command {
                for microphone in self.set(&mut microphones, *muted) {
                    pactl::set_mute("source", &microphone, *muted);
                }
            }
        }
        let open = microphones.iter().find(|mic| mic.in_use && !mic.muted);
        self.meter.follow(open.map(|mic| mic.name.as_str()), heard);
        if !self.meter.is_listening() {
            self.level = None;
        }
        self.known = microphones;
        self.say(output);
    }

    pub fn set_level(&mut self, level: u8, output: &mut impl FnMut(&str)) {
        // one can arrive when it is no longer listening
        if self.meter.is_listening() {
            self.level = Some(level);
            self.say(output);
        }
    }

    fn say(&mut self, output: &mut impl FnMut(&str)) {
        if let Some(line) = describe(&self.known, self.level) {
            self.line.send(line, output);
        }
    }

    /// Mutes all of them, because a program can use one that is not the usual. Afterwards, those
    /// that were muted by other means stay as they were, except the usual one.
    /// Returns those that change.
    fn set(&mut self, microphones: &mut [Microphone], muted: bool) -> Vec<String> {
        let mut changed = vec![];
        for microphone in microphones.iter_mut().filter(|microphone| microphone.muted != muted) {
            let was_here = self.muted_here.contains(&microphone.name);
            if muted || was_here || microphone.is_usual || microphone.in_use {
                microphone.muted = muted;
                changed.push(microphone.name.clone());
            }
        }
        if muted {
            self.muted_here.extend(changed.iter().cloned());
        } else {
            self.muted_here.clear();
        }
        changed
    }
}

/// Muted only if nobody can hear anything: neither the usual ones nor those in use are open.
/// None if there is no microphone.
fn describe(microphones: &[Microphone], level: Option<u8>) -> Option<String> {
    let mut relevant = microphones.iter().filter(|mic| mic.is_usual || mic.in_use).peekable();
    relevant.peek()?;
    let muted = relevant.all(|mic| mic.muted);
    let in_use = microphones.iter().any(|mic| mic.in_use);
    Some(format!("{}\n", json!({"mic": {"muted": muted, "in_use": in_use, "level": level}})))
}

fn read() -> Option<Vec<Microphone>> {
    Some(microphones(&pactl::list("sources")?, &pactl::list("source-outputs")?, &pactl::info()?))
}

fn microphones(sources: &[Value], listeners: &[Value], info: &Value) -> Vec<Microphone> {
    // what sounds in the speakers can also be recorded: that is not a microphone
    let is_microphone = |source: &&Value| source["properties"]["device.class"] != "monitor";
    let read = |source: &Value| {
        let is_here = |listener: &&Value| listener["source"] == source["index"];
        Some(Microphone {
            name: source["name"].as_str()?.into(),
            muted: source["mute"].as_bool()?,
            in_use: listeners.iter().filter(is_here).any(is_listening),
            is_usual: source["name"] == info["default_source_name"],
        })
    };
    sources.iter().filter(is_microphone).filter_map(read).collect()
}

/// The volume settings, and this program, only look at how loud it is.
fn is_listening(listener: &Value) -> bool {
    listener["corked"] == false
        && listener["resample_method"] != "peaks"
        && listener["properties"]["application.id"] != "org.PulseAudio.pavucontrol"
        && listener["properties"]["application.id"] != meter::ID
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<Microphone> {
        let sources = [
            json!({"index": 1, "name": "speakers.monitor", "mute": false, "properties": {"device.class": "monitor"}}),
            json!({"index": 2, "name": "usual", "mute": false, "properties": {}}),
            json!({"index": 3, "name": "other", "mute": true, "properties": {}}),
            json!({"index": 4, "name": "third", "mute": false, "properties": {}}),
        ];
        let listeners = [
            json!({"source": 1, "corked": false}),
            json!({"source": 2, "corked": true}),
            json!({"source": 3, "corked": false, "resample_method": "peaks"}),
            json!({"source": 4, "corked": false}),
        ];
        microphones(&sources, &listeners, &json!({"default_source_name": "usual"}))
    }

    #[test]
    fn who_listens() {
        let microphones = example();
        let in_use: Vec<_> = microphones.iter().map(|mic| (mic.name.as_str(), mic.in_use)).collect();
        assert_eq!(in_use, [("usual", false), ("other", false), ("third", true)]);
        assert_eq!(
            describe(&microphones, Some(3)).unwrap(),
            "{\"mic\":{\"in_use\":true,\"level\":3,\"muted\":false}}\n"
        );
        assert!(!is_listening(&json!({"corked": false, "properties": {"application.id": meter::ID}})));
        assert_eq!(describe(&[], None), None);
    }

    #[test]
    fn what_was_muted_before_stays_muted() {
        let (mut state, mut microphones) = (Microphones::default(), example());
        assert_eq!(state.set(&mut microphones, true), ["usual", "third"]);
        assert!(describe(&microphones, None).unwrap().contains("\"muted\":true"));
        assert_eq!(state.set(&mut microphones, false), ["usual", "third"]);
    }
}
