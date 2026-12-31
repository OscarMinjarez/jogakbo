//! Counts the beats of the song, without jumps when the PC says that they come at another moment.
use crate::tiles::music::style::tempo;

/// How much of the difference with what the PC says is corrected each time.
const CORRECTION: f64 = 0.3;
/// After this long without counting, it starts again.
const LONGEST_PAUSE: f64 = 2.0;

#[derive(Clone, Copy)]
pub struct Clock {
    pub now: f64,
    pub beats: f64,
    bpm: f64,
    /// It was the PC who said it.
    is_known: bool,
}

impl Default for Clock {
    fn default() -> Clock {
        Clock { now: 0.0, beats: 0.0, bpm: tempo::USUAL, is_known: false }
    }
}

impl Clock {
    pub fn for_another_song(self) -> Clock {
        Clock { is_known: false, ..self }
    }

    pub fn seconds_per_beat(&self) -> f64 {
        60.0 / self.bpm
    }

    /// usual_tempo: until the PC says one.
    pub fn advance(&mut self, now: f64, usual_tempo: f64) {
        if !self.is_known {
            self.bpm = usual_tempo;
        }
        let elapsed = now - self.now;
        self.now = now;
        if (0.0..LONGEST_PAUSE).contains(&elapsed) {
            self.beats += elapsed / self.seconds_per_beat();
        }
    }

    /// next: when a beat comes.
    pub fn correct(&mut self, bpm: f64, next: f64) {
        (self.bpm, self.is_known) = (bpm, true);
        let beats_then = self.beats + (next - self.now) / self.seconds_per_beat();
        let error = beats_then - beats_then.round();
        self.beats = (self.beats - error * CORRECTION).max(0.0);
    }
}

#[test]
fn it_ends_up_with_the_beats_of_the_song() {
    const PERIOD: f64 = 60.0 / 126.0;
    let mut clock = Clock::default();
    let mut last = 0.0;
    for i in 0..60 {
        let now = 100.0 + f64::from(i) * 0.1;
        clock.advance(now, 90.0);
        assert!(clock.beats + 0.2 > last, "it goes back");
        last = clock.beats;
        clock.correct(126.0, (now / PERIOD).ceil() * PERIOD);
    }
    let expected = clock.now / PERIOD;
    let error = (clock.beats - expected) - (clock.beats - expected).round();
    assert!(error.abs() < 0.03, "{error}");
}
