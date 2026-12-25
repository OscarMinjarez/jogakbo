//! Sound: the volume of the PC and that of the program that plays.
use super::microphone::Microphones;
use super::pactl;
use crate::computer::repeat::Repeat;
use crate::input::Command;
use serde_json::{json, Value};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

/// Without changes, everything is looked at again after this long.
const CHECK: Duration = Duration::from_secs(5);
/// If there is no sound server, or it was restarted.
const RETRY: Duration = Duration::from_secs(5);
const USUAL_OUTPUT: &str = "@DEFAULT_SINK@";

/// Programs that play music or videos: file (or how it calls itself) and name to show. YouTube
/// and Netflix sound through the browser.
const PLAYERS: [(&str, &str); 23] = [
    ("spotify", "Spotify"),
    ("brave", "Brave"),
    ("brave-browser", "Brave"),
    ("chrome", "Chrome"),
    ("google chrome", "Chrome"),
    ("chromium", "Chromium"),
    ("chromium-browser", "Chromium"),
    ("firefox", "Firefox"),
    ("firefox-bin", "Firefox"),
    ("firefox-esr", "Firefox"),
    ("librewolf", "LibreWolf"),
    ("msedge", "Edge"),
    ("microsoft edge", "Edge"),
    ("opera", "Opera"),
    ("vivaldi-bin", "Vivaldi"),
    ("vivaldi", "Vivaldi"),
    ("zen", "Zen"),
    ("vlc", "VLC"),
    ("mpv", "mpv"),
    ("elisa", "Elisa"),
    ("rhythmbox", "Rhythmbox"),
    ("strawberry", "Strawberry"),
    ("haruna", "Haruna"),
];

enum Event {
    Asked(Command),
    Changed,
    /// How loud the microphone is now.
    Heard(u8),
}

/// Works in its own thread, because sound can take a while to answer.
pub struct Mixer(Sender<Event>);

impl Mixer {
    /// output receives a line with the levels.
    pub fn start(output: impl FnMut(&str) + Send + 'static) -> Mixer {
        let (sender, events) = channel();
        let changes = sender.clone();
        thread::spawn(move || loop {
            pactl::watch(|| changes.send(Event::Changed).is_ok());
            if changes.send(Event::Changed).is_err() {
                return;
            }
            thread::sleep(RETRY);
        });
        let heard = sender.clone();
        thread::spawn(move || work(events, heard, output));
        Mixer(sender)
    }

    pub fn ask(&self, command: Command) {
        let _ = self.0.send(Event::Asked(command));
    }
}

fn work(events: Receiver<Event>, sender: Sender<Event>, mut output: impl FnMut(&str)) {
    let mut microphones = Microphones::default();
    let mut levels = Repeat::default();
    let mut player = String::new();
    let mut commands: Vec<Command> = vec![];
    loop {
        let heard = sender.clone();
        microphones.update(&commands, move |level| heard.send(Event::Heard(level)).is_ok(), &mut output);
        if let Some(mut channels) = channels(&mut player) {
            for command in latest(&commands) {
                obey(command, &mut channels);
            }
            levels.send(levels_line(&channels), &mut output);
        }
        commands.clear();
        // the voice changes many times per second: for it, nothing else is looked at
        let check_at = Instant::now() + CHECK;
        let mut has_changed = false;
        while !has_changed {
            let first = match events.recv_timeout(check_at.saturating_duration_since(Instant::now())) {
                Ok(event) => event,
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            // everything that happened meanwhile is looked at only once
            let mut level = None;
            for event in [first].into_iter().chain(events.try_iter()) {
                match event {
                    Event::Heard(heard) => level = Some(heard),
                    Event::Changed => has_changed = true,
                    Event::Asked(command) => {
                        has_changed = true;
                        commands.push(command);
                    }
                }
            }
            if let Some(level) = level {
                microphones.set_level(level, &mut output);
            }
        }
    }
}

/// While a finger slides many levels arrive: only the last one of those in a row matters.
fn latest(commands: &[Command]) -> impl Iterator<Item = &Command> {
    let is_replaced = |i: usize| match (&commands[i], commands.get(i + 1)) {
        (Command::Level(name, _), Some(Command::Level(next, _))) => name == next,
        _ => false,
    };
    commands.iter().enumerate().filter(move |(i, _)| !is_replaced(*i)).map(|(_, command)| command)
}

/// The PC or a program. A program can have several sounds open.
#[derive(Clone, PartialEq, Debug)]
struct Channel {
    name: String,
    percent: u8,
    muted: bool,
    is_playing: bool,
    /// The numbers of its sounds; empty for the PC.
    inputs: Vec<String>,
}

impl Channel {
    fn set_volume(&mut self, percent: u8) {
        self.percent = percent;
        self.each(|what, name| pactl::set_volume(what, name, percent));
    }

    fn set_mute(&mut self, muted: bool) {
        self.muted = muted;
        self.each(|what, name| pactl::set_mute(what, name, muted));
    }

    fn each(&self, action: impl Fn(&str, &str)) {
        if self.inputs.is_empty() {
            action("sink", USUAL_OUTPUT);
        }
        self.inputs.iter().for_each(|input| action("sink-input", input));
    }
}

fn obey(command: &Command, channels: &mut [Channel]) {
    let (Command::Level(name, _) | Command::Mute(name, _)) = command else { return };
    let Some(channel) = channels.iter_mut().find(|channel| channel.name == *name) else { return };
    match command {
        Command::Level(_, percent) => {
            channel.set_volume(*percent);
            if channel.muted && *percent > 0 {
                channel.set_mute(false);
            }
        }
        Command::Mute(_, muted) => channel.set_mute(*muted),
        _ => {} // others take care of them
    }
}

fn levels_line(channels: &[Channel]) -> String {
    let level =
        |channel: &Channel| json!({"name": channel.name, "level": channel.percent, "mute": channel.muted});
    format!("{}\n", json!({"volumes": channels.iter().map(level).collect::<Vec<_>>()}))
}

/// The PC and one player, which is remembered: the one that plays or, in silence, the last one
/// that did.
fn channels(player: &mut String) -> Option<Vec<Channel>> {
    let mut channels = vec![computer(&pactl::list("sinks")?, &pactl::info()?)?];
    if let Some(shown) = choose(players(&pactl::list("sink-inputs")?), player) {
        *player = shown.name.clone();
        channels.push(shown);
    }
    Some(channels)
}

fn computer(outputs: &[Value], info: &Value) -> Option<Channel> {
    let usual = outputs.iter().find(|output| output["name"] == info["default_sink_name"])?;
    Some(Channel {
        name: "PC".into(),
        percent: pactl::percent(usual),
        muted: usual["mute"].as_bool()?,
        is_playing: false,
        inputs: vec![],
    })
}

fn players(inputs: &[Value]) -> Vec<Channel> {
    let mut players: Vec<Channel> = vec![];
    for input in inputs {
        let (Some(name), Some(index)) = (player_name(input), input["index"].as_u64()) else { continue };
        let is_playing = input["corked"] == false;
        match players.iter_mut().find(|player| player.name == name) {
            Some(player) => {
                player.inputs.push(index.to_string());
                player.is_playing |= is_playing;
            }
            None => players.push(Channel {
                name: name.into(),
                percent: pactl::percent(input),
                muted: input["mute"] == true,
                is_playing,
                inputs: vec![index.to_string()],
            }),
        }
    }
    players
}

fn player_name(input: &Value) -> Option<&'static str> {
    let known = |property: &str| {
        let name = input["properties"][property].as_str()?.to_lowercase();
        PLAYERS.iter().find(|player| player.0 == name).map(|player| player.1)
    };
    known("application.process.binary").or_else(|| known("application.name"))
}

fn choose(mut players: Vec<Channel>, last: &str) -> Option<Channel> {
    let order = |player: &Channel| {
        (!player.is_playing, player.name != last, player.name != "Spotify", player.name.to_lowercase())
    };
    players.sort_by_key(order);
    players.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(index: u32, binary: &str, corked: bool) -> Value {
        json!({
            "index": index,
            "corked": corked,
            "mute": false,
            "volume": {"mono": {"value": 32768}},
            "properties": {"application.process.binary": binary, "application.name": "x"},
        })
    }

    #[test]
    fn programs() {
        let inputs = [
            input(1, "brave", true),
            input(2, "brave", false),
            input(3, "spotify", true),
            input(4, "plasmashell", false),
        ];
        let players = players(&inputs);
        assert_eq!(players.len(), 2);
        assert_eq!((&players[0].inputs[..], players[0].percent), (&["1".into(), "2".into()][..], 50));
        assert_eq!(choose(players.clone(), "Spotify").unwrap().name, "Brave");
        let silent = players.into_iter().map(|player| Channel { is_playing: false, ..player });
        assert_eq!(choose(silent.collect(), "Brave").unwrap().name, "Brave");
        assert_eq!(choose(vec![], "Brave"), None);
    }

    #[test]
    fn only_the_last_level_of_those_in_a_row() {
        let level = |name: &str, percent| Command::Level(name.into(), percent);
        let commands = [level("PC", 1), level("PC", 2), level("X", 3), Command::Media("play"), level("X", 4)];
        let kept: Vec<_> = latest(&commands).cloned().collect();
        assert_eq!(kept, commands[1..]);
    }

    #[test]
    fn the_pc() {
        let outputs = [json!({"name": "a", "mute": false}), json!({"name": "b", "mute": true})];
        assert!(computer(&outputs, &json!({"default_sink_name": "b"})).unwrap().muted);
        assert_eq!(computer(&outputs, &json!({"default_sink_name": "c"})), None);
    }
}
