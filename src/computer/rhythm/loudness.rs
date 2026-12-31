//! From the volume of a song, how intense this part of it is, and how high its bars go.
use super::{RATE, READS_PER_LINE};
use std::collections::VecDeque;

const PER_SECOND: usize = RATE / READS_PER_LINE;
/// The part of the song that counts for its intensity.
const PART: usize = 5 * PER_SECOND;
/// What a loud song reaches, until this one is known.
const USUAL_LOUDEST: f32 = 0.7;
/// What is left each time of the loudest part that was heard: a third of it after ten minutes, for when
/// the volume is turned down.
const FORGET: f32 = 1.0 - 1.0 / (600 * PER_SECOND) as f32;
/// Less than this, compared with the loudest moment, is not a movement but noise.
const LEAST_RANGE: f32 = 0.15;

pub struct Loudness {
    /// The last ones, from 0 to 1.
    peaks: VecDeque<f32>,
    loudest_part: f32,
}

impl Default for Loudness {
    fn default() -> Loudness {
        Loudness { peaks: VecDeque::new(), loudest_part: USUAL_LOUDEST }
    }
}

impl Loudness {
    pub fn hear(&mut self, peak: f32) {
        self.peaks.push_back(peak);
        if self.peaks.len() > PART {
            self.peaks.pop_front();
        }
        self.loudest_part = (self.loudest_part * FORGET).max(self.average());
    }

    /// From 0 to 1, compared with the loudest part of what was heard.
    pub fn energy(&self) -> f32 {
        if self.loudest_part > 0.0 {
            self.average() / self.loudest_part
        } else {
            0.0
        }
    }

    /// From 0 to 1: high in each beat, and low between them, also when all of them are loud.
    pub fn level(&self) -> f32 {
        let highest = self.peaks.iter().copied().fold(0.0, f32::max);
        let lowest = self.peaks.iter().copied().fold(1.0, f32::min);
        let (Some(&now), true) = (self.peaks.back(), highest > 0.0) else { return 0.0 };
        let range = (highest - lowest).max(highest * LEAST_RANGE);
        let movement = 1.0 - (highest - now) / range;
        movement.clamp(0.0, 1.0) * (0.4 + 0.6 * self.energy())
    }

    fn average(&self) -> f32 {
        self.peaks.iter().sum::<f32>() / self.peaks.len().max(1) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hear(loudness: &mut Loudness, peaks: [f32; 2], seconds: usize) {
        (0..seconds * PER_SECOND).for_each(|i| loudness.hear(peaks[i % 2]));
    }

    #[test]
    fn a_quiet_part_has_less_energy() {
        let mut loudness = Loudness::default();
        hear(&mut loudness, [0.3, 0.2], 60);
        assert!(loudness.energy() < 0.5);
        hear(&mut loudness, [0.9, 0.7], 10);
        assert!(loudness.energy() > 0.95);
        hear(&mut loudness, [0.3, 0.2], 10);
        assert!(loudness.energy() < 0.5);
    }

    #[test]
    fn bars_move_also_when_everything_is_loud() {
        let mut loudness = Loudness::default();
        hear(&mut loudness, [0.7, 0.95], 5);
        assert!(loudness.level() > 0.9);
        loudness.hear(0.7);
        assert!(loudness.level() < 0.1);
    }

    #[test]
    fn silence() {
        let mut loudness = Loudness::default();
        hear(&mut loudness, [0.0, 0.0], 5);
        assert_eq!((loudness.level(), loudness.energy()), (0.0, 0.0));
    }

    /// It is as if the volume was turned down.
    #[test]
    fn it_gets_used_to_another_volume() {
        let mut loudness = Loudness::default();
        hear(&mut loudness, [0.12, 0.1], 30 * 60);
        assert!(loudness.energy() > 0.9);
    }
}
