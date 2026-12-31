//! How the song that plays moves. The PC says it (computer/rhythm); if it does not, it is made up with
//! the usual tempo of the style.
mod clock;
mod made_up;

use super::lyrics::Voice;
use crate::tiles::{load_json, modified, seconds};
use clock::Clock;
use std::collections::VecDeque;
use std::{path::Path, time::SystemTime};

/// Without news for this long, it is made up.
const EXPIRE_SECONDS: f64 = 1.5;
/// The bars show what sounded during this time.
const REMEMBERED_SECONDS: f64 = 3.0;
/// The energy has to go this far from a limit to come back over it.
const DOUBT: f64 = 0.08;
const CALM_UNDER: f64 = 0.52;
const WILD_OVER: f64 = 0.93;

/// How intense a part of a song is.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug, Default)]
pub enum Energy {
    Calm,
    #[default]
    Normal,
    Wild,
}

/// A moment of the song, for whoever dances.
#[derive(Clone, Copy)]
pub struct Moment {
    /// How many there were. The part after the point is how far the next one is.
    pub beats: f64,
    pub seconds_per_beat: f64,
    pub energy: Energy,
    pub voice: Voice,
    /// Which line of the lyrics it is.
    pub line: usize,
}

impl Default for Moment {
    fn default() -> Moment {
        let (energy, voice) = (Energy::default(), Voice::default());
        Moment { beats: 0.0, seconds_per_beat: 0.5, energy, voice, line: 0 }
    }
}

pub struct Rhythm {
    stamp: Option<SystemTime>,
    clock: Clock,
    energy: Energy,
    /// What the PC said last: when, and how loud from 0 to 1.
    levels: VecDeque<(f64, f64)>,
    song: String,
}

impl Default for Rhythm {
    fn default() -> Rhythm {
        Rhythm {
            stamp: None,
            clock: Clock::default(),
            energy: Energy::Normal,
            levels: VecDeque::new(),
            song: String::new(),
        }
    }
}

impl Rhythm {
    /// usual_tempo: that of the style of this song.
    pub fn follow(&mut self, run: &Path, song: &str, usual_tempo: f64, now: f64) {
        if self.song != song {
            *self = Rhythm { song: song.into(), clock: self.clock.for_another_song(), ..Rhythm::default() };
        }
        self.clock.advance(now, usual_tempo);
        self.load(run, now);
        while self.levels.front().is_some_and(|&(at, _)| !(0.0..REMEMBERED_SECONDS).contains(&(now - at))) {
            self.levels.pop_front();
        }
    }

    fn load(&mut self, run: &Path, now: f64) {
        let path = run.join(".beat");
        let stamp = modified(&path);
        let is_recent = stamp.is_some_and(|stamp| now - seconds(stamp) < EXPIRE_SECONDS);
        if !is_recent {
            self.energy = Energy::Normal;
        }
        if !is_recent || self.stamp == stamp {
            return;
        }
        self.stamp = stamp;
        let (Some(data), Some(stamp)) = (load_json(&path), stamp) else { return };
        let (Some(level), Some(energy)) = (data["level"].as_f64(), data["energy"].as_f64()) else { return };
        self.levels.push_back((seconds(stamp), level / 100.0));
        self.energy = self.energy.after(energy / 100.0);
        if let Some((bpm, next)) = data["bpm"].as_f64().zip(data["next"].as_f64()) {
            self.clock.correct(bpm, seconds(stamp) + next / 1000.0);
        }
    }

    pub fn beats(&self) -> f64 {
        self.clock.beats
    }

    pub fn moment(&self, voice: Voice, line: usize) -> Moment {
        Moment {
            beats: self.clock.beats,
            seconds_per_beat: self.clock.seconds_per_beat(),
            energy: self.energy,
            voice,
            line,
        }
    }

    /// How loud it was some seconds ago, from 0 to 1.
    pub fn level(&self, ago: f64) -> f64 {
        if self.levels.is_empty() {
            return made_up::level(self.clock.beats - ago / self.clock.seconds_per_beat());
        }
        let at = self.clock.now - ago;
        let after = self.levels.partition_point(|&(time, _)| time <= at);
        match (after.checked_sub(1).map(|before| self.levels[before]), self.levels.get(after)) {
            (Some((start, from)), Some(&(end, to))) => from + (to - from) * (at - start) / (end - start),
            (Some((_, level)), None) => level,
            (None, _) => 0.0,
        }
    }
}

impl Energy {
    /// It does not change back and forth when it is near a limit.
    fn after(self, energy: f64) -> Energy {
        let limit = |usual: f64, is_over: bool| if is_over { usual - DOUBT } else { usual };
        if energy >= limit(WILD_OVER, self == Energy::Wild) {
            Energy::Wild
        } else if energy >= limit(CALM_UNDER, self > Energy::Calm) {
            Energy::Normal
        } else {
            Energy::Calm
        }
    }
}

#[cfg(test)]
impl Rhythm {
    pub fn made_up(now: f64) -> Rhythm {
        let mut rhythm = Rhythm::default();
        rhythm.clock.now = now;
        rhythm.clock.beats = now * 2.0;
        rhythm
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn energy_does_not_blink() {
        let mut energy = Energy::Normal;
        let mut after = |value| {
            energy = energy.after(value);
            energy
        };
        assert_eq!(after(0.3), Energy::Calm);
        assert_eq!(after(0.5), Energy::Calm);
        assert_eq!(after(0.55), Energy::Normal);
        assert_eq!(after(0.47), Energy::Normal);
        assert_eq!(after(0.95), Energy::Wild);
        assert_eq!(after(0.88), Energy::Wild);
        assert_eq!(after(0.8), Energy::Normal);
        assert_eq!(after(0.2), Energy::Calm);
    }

    #[test]
    fn levels_between_two_news() {
        let mut rhythm = Rhythm::made_up(10.0);
        rhythm.levels = [(9.0, 0.2), (9.5, 0.8)].into();
        for (ago, expected) in [(0.0, 0.8), (0.5, 0.8), (0.75, 0.5), (1.0, 0.2), (1.5, 0.0)] {
            assert!((rhythm.level(ago) - expected).abs() < 1e-9, "{ago}");
        }
    }
}
