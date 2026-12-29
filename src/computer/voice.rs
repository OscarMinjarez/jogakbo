//! From how loud a microphone is, how loud somebody talks. The noise of the room does not count.

pub const MAX_LEVEL: u8 = 10;

/// In decibels. Digital silence, for which there are none, is taken as the first one.
const NOTHING: f64 = -60.0;
const LOUD: f64 = -14.0;
/// A voice is over the noise by at least this much.
const OVER_NOISE: f64 = 9.0;
/// Where a voice can start: less is never one, and more always is.
const QUIETEST: f64 = -45.0;
const SURE: f64 = -24.0;
/// How fast the noise is taken as louder, each time. Between words it goes down at once.
const RISE: f64 = 0.05;
/// How fast the level falls, each time, so that it does not blink with each syllable.
const FALL: f64 = 2.0;

#[derive(Default)]
pub struct Voice {
    noise: Option<f64>,
    level: f64,
}

impl Voice {
    /// peak: from 0 to 1, ten times per second. Returns from 0 to 10.
    pub fn hear(&mut self, peak: f32) -> u8 {
        let decibels = (20.0 * f64::from(peak).log10()).max(NOTHING);
        let noise = self.noise.map_or(decibels, |noise| decibels.min(noise + RISE));
        self.noise = Some(noise);
        let silence = (noise + OVER_NOISE).clamp(QUIETEST, SURE);
        let level = (decibels - silence) / (LOUD - silence) * f64::from(MAX_LEVEL);
        self.level = level.max(self.level - FALL).clamp(0.0, f64::from(MAX_LEVEL));
        self.level.round() as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hear(voice: &mut Voice, peak: f32, times: usize) -> u8 {
        (0..times).map(|_| voice.hear(peak)).last().unwrap()
    }

    #[test]
    fn the_noise_of_the_room_is_silence() {
        for noise in [0.0, 0.002, 0.01, 0.03] {
            let mut voice = Voice::default();
            assert_eq!(hear(&mut voice, noise, 100), 0, "{noise}");
            let (normal, loud) = (voice.hear(0.15), voice.hear(0.5));
            assert!(3 <= normal && normal < loud, "{noise}: {normal} {loud}");
            assert_eq!(hear(&mut voice, noise, 6), 0);
        }
    }

    /// A fan that starts later is a voice only for a while.
    #[test]
    fn a_new_noise_is_learned() {
        let mut voice = Voice::default();
        hear(&mut voice, 0.001, 50);
        assert!(voice.hear(0.03) > 0);
        assert_eq!(hear(&mut voice, 0.03, 600), 0);
    }

    #[test]
    fn talking_for_long_is_still_a_voice() {
        let mut voice = Voice::default();
        for _ in 0..100 {
            voice.hear(0.005); // between words
            assert!(hear(&mut voice, 0.2, 10) >= 5);
        }
    }
}
