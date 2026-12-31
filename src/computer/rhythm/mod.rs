//! How the music moves, for the bars and the cat: how loud it is and when its beats come. The sound is
//! never heard here: Windows says how loud each program is, for its own volume bars.
mod listener;
mod loudness;
mod tempo;

pub use listener::start;

use loudness::Loudness;
use serde_json::json;
use tempo::Tempo;

/// How many times per second the volume is read.
const RATE: usize = 50;
/// How many of them go in each line.
const READS_PER_LINE: usize = 5;
/// With less energy, what seems to be a beat is usually a voice or a piano.
const LEAST_ENERGY: f32 = 0.5;

#[derive(Default)]
struct Rhythm {
    loudness: Loudness,
    tempo: Tempo,
    /// The loudest one since the last line, and how many there were.
    peak: f32,
    reads: usize,
}

impl Rhythm {
    /// peak: from 0 to 1. Returns a line every now and then.
    fn hear(&mut self, peak: f32) -> Option<String> {
        self.tempo.hear(peak);
        self.peak = self.peak.max(peak);
        self.reads += 1;
        if self.reads < READS_PER_LINE {
            return None;
        }
        self.reads = 0;
        self.loudness.hear(std::mem::take(&mut self.peak));
        Some(self.describe())
    }

    fn describe(&self) -> String {
        let percent = |value: f32| (value * 100.0).round();
        let mut beat = json!({
            "level": percent(self.loudness.level()),
            "energy": percent(self.loudness.energy()),
        });
        let is_clear = self.loudness.energy() >= LEAST_ENERGY;
        if let Some(next) = self.tempo.next_beat().filter(|_| is_clear) {
            beat["bpm"] = next.bpm.into();
            beat["next"] = (next.seconds * 1000.0).round().into();
        }
        format!("{}\n", json!({"beat": beat}))
    }
}
