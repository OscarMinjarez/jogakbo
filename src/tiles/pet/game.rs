//! Touching the cat with the beat, while it dances.
use crate::tiles::music::Moment;

/// How far from the beat it still counts.
const TOLERANCE_SECONDS: f64 = 0.14;
/// What it takes to notice a finger.
const DELAY_SECONDS: f64 = 0.05;
/// After this long without touching it, it starts again.
const PATIENCE_SECONDS: f64 = 3.0;
/// From here on, the cat shows off.
const MANY: u32 = 4;

#[derive(Default)]
pub struct Game {
    hits: u32,
    /// When the last one was.
    hit_at: f64,
}

impl Game {
    /// False if it was not part of the game: then it is only petted.
    pub fn tap(&mut self, moment: &Moment, now: f64) -> bool {
        let was_playing = self.hits(now) > 0;
        let beats = moment.beats - DELAY_SECONDS / moment.seconds_per_beat;
        let is_hit = (beats - beats.round()).abs() * moment.seconds_per_beat <= TOLERANCE_SECONDS;
        self.hits = if is_hit { self.hits(now) + 1 } else { 0 };
        if is_hit {
            self.hit_at = now;
        }
        is_hit || was_playing
    }

    /// In a row.
    pub fn hits(&self, now: f64) -> u32 {
        if (0.0..PATIENCE_SECONDS).contains(&(now - self.hit_at)) {
            self.hits
        } else {
            0
        }
    }

    pub fn is_showing_off(&self, now: f64) -> bool {
        self.hits(now) >= MANY
    }

    /// Seconds since the last one.
    pub fn since_hit(&self, now: f64) -> Option<f64> {
        (self.hits(now) > 0).then_some(now - self.hit_at)
    }
}

#[test]
fn hits_in_a_row() {
    let tap = |game: &mut Game, now: f64| {
        let moment = Moment { beats: now * 2.0, seconds_per_beat: 0.5, ..Moment::default() };
        game.tap(&moment, now)
    };
    let mut game = Game::default();
    assert!(!tap(&mut game, 10.3), "it is only petted");
    for beat in 0..4 {
        assert!(tap(&mut game, 20.05 + f64::from(beat) * 0.5));
    }
    assert!(game.is_showing_off(21.6) && game.hits(21.6) == 4);
    assert_eq!(game.hits(26.0), 0, "it got tired of waiting");
    assert!(tap(&mut game, 30.0) && tap(&mut game, 30.3), "the last one was wrong, but it is not petted");
    assert_eq!(game.hits(30.3), 0);
}
