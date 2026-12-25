//! How loud the microphone is, for the animation. It only listens while another program already
//! does; nothing is stored, and only a number from 0 to 10 leaves this file.
use super::pactl;
use std::io::Read;
use std::process::{Child, Stdio};
use std::thread;

/// To tell this listener from the others.
pub const ID: &str = "jogakbo.meter";
pub const MAX_LEVEL: u8 = 10;
const RATE: usize = 8000;
const PER_SECOND: usize = 8;
const SAMPLE_BYTES: usize = 2;
/// In decibels: what is taken for silence, and a loud voice.
const SILENCE: f64 = -50.0;
const LOUD: f64 = -14.0;

#[derive(Default)]
pub struct Meter {
    listening: Option<(String, Child)>,
}

impl Meter {
    /// Listens to this microphone, or stops. changed receives the level each time that it is another.
    pub fn follow(&mut self, microphone: Option<&str>, changed: impl FnMut(u8) -> bool + Send + 'static) {
        if let Some((name, child)) = &mut self.listening {
            if microphone == Some(name.as_str()) && matches!(child.try_wait(), Ok(None)) {
                return;
            }
            pactl::end(child);
            self.listening = None;
        }
        self.listening = microphone.and_then(|name| Some((name.to_string(), listen(name, changed)?)));
    }

    pub fn is_listening(&self) -> bool {
        self.listening.is_some()
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        if let Some((_, child)) = &mut self.listening {
            pactl::end(child);
        }
    }
}

fn listen(microphone: &str, mut changed: impl FnMut(u8) -> bool + Send + 'static) -> Option<Child> {
    let mut child = pactl::command("parec")
        .args([
            &format!("--device={microphone}"),
            &format!("--rate={RATE}"),
            &format!("--property=application.id={ID}"),
        ])
        .args(["--client-name=Jogakbo", "--format=s16le", "--channels=1", "--latency-msec=60", "--raw"])
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let mut sound = child.stdout.take()?;
    thread::spawn(move || {
        let mut buffer = [0; RATE / PER_SECOND * SAMPLE_BYTES];
        let mut last = None;
        while sound.read_exact(&mut buffer).is_ok() {
            let level = level(&buffer);
            if last != Some(level) && !changed(level) {
                return;
            }
            last = Some(level);
        }
    });
    Some(child)
}

/// From 0 to 10, as the ear notices it.
fn level(sound: &[u8]) -> u8 {
    let samples = sound.as_chunks().0.iter().map(|&bytes| f64::from(i16::from_le_bytes(bytes)) / 32768.0);
    let count = samples.len().max(1) as f64;
    let power = samples.map(|sample| sample * sample).sum::<f64>() / count;
    let decibels = 10.0 * power.max(1e-12).log10();
    ((decibels - SILENCE) / (LOUD - SILENCE) * f64::from(MAX_LEVEL)).round().clamp(0.0, f64::from(MAX_LEVEL))
        as u8
}

#[test]
fn levels() {
    let sound = |height: i16| -> Vec<u8> {
        [height, -height].repeat(50).into_iter().flat_map(i16::to_le_bytes).collect()
    };
    assert_eq!((level(&sound(0)), level(&sound(32767)), level(&[])), (0, MAX_LEVEL, 0));
    let (quiet, normal) = (level(&sound(300)), level(&sound(2000)));
    assert!(0 < quiet && quiet < normal && normal < MAX_LEVEL, "{quiet} {normal}");
}
