//! What the cat does because of something that happened: the song got loud, started or is ending, or
//! somebody touched the cat with the beat.
use super::dance::Act;
use super::game::Game;
use crate::tiles::music::{Energy, Moment};
use crate::tiles::Music;

/// It does not leap more often than this.
const REST_SECONDS: f64 = 15.0;
/// For how long there are lights and confetti after a leap.
const PARTY_SECONDS: f64 = 4.0;

pub struct Reactions {
    song: String,
    energy: Energy,
    /// What it started to do, and when.
    started: Option<(Act, f64)>,
    leapt_at: f64,
    pub game: Game,
}

impl Default for Reactions {
    fn default() -> Reactions {
        Reactions {
            song: String::new(),
            energy: Energy::Normal,
            started: None,
            leapt_at: f64::NEG_INFINITY,
            game: Game::default(),
        }
    }
}

impl Reactions {
    pub fn follow(&mut self, music: &Music, now: f64) {
        if let Some(song) = music.song_name() {
            self.notice(song, music.is_favorite(), music.moment(now).energy, now);
        }
    }

    fn notice(&mut self, song: String, is_favorite: bool, energy: Energy, now: f64) {
        if self.song != song {
            self.song = song;
            self.started = is_favorite.then_some((Act::Welcome, now));
        } else if energy == Energy::Wild && self.energy < energy && now - self.leapt_at > REST_SECONDS {
            self.started = Some((Act::Leap, now));
            self.leapt_at = now;
        }
        self.energy = energy;
    }

    /// False if it is only petted.
    pub fn tap(&mut self, moment: &Moment, now: f64) -> bool {
        self.game.tap(moment, now)
    }

    /// What it does now instead of dancing, and since how many seconds ago.
    /// remaining: seconds until the song ends, if it is known.
    pub fn act(&self, remaining: Option<f64>, now: f64) -> Option<(Act, f64)> {
        let spin = self.game.since_hit(now).map(|since| (Act::Spin, since));
        let started = self.started.map(|(act, at)| (act, now - at));
        let bow = remaining.map(|remaining| (Act::Bow, Act::Bow.seconds() - remaining));
        [spin, bow, started].into_iter().flatten().find(|(act, since)| (0.0..act.seconds()).contains(since))
    }

    pub fn is_party(&self, now: f64) -> bool {
        (0.0..PARTY_SECONDS).contains(&(now - self.leapt_at))
    }
}

#[test]
fn it_reacts_to_the_song() {
    let mut reactions = Reactions::default();
    let mut hear = |song: &str, is_favorite, energy, now| {
        reactions.notice(song.into(), is_favorite, energy, now);
        (reactions.act(None, now).map(|(act, _)| act), reactions.is_party(now))
    };
    assert_eq!(hear("one", false, Energy::Normal, 0.0), (None, false));
    assert_eq!(hear("one", false, Energy::Calm, 1.0), (None, false));
    assert_eq!(hear("one", false, Energy::Wild, 2.0), (Some(Act::Leap), true));
    assert_eq!(hear("one", false, Energy::Wild, 5.0), (None, true));
    assert_eq!(hear("one", false, Energy::Normal, 7.0), (None, false));
    assert_eq!(hear("one", false, Energy::Wild, 8.0), (None, false), "it is still resting");
    assert_eq!(hear("two", true, Energy::Normal, 20.0), (Some(Act::Welcome), false));
    assert_eq!(reactions.act(Some(2.0), 60.0), Some((Act::Bow, 1.5)));
    assert_eq!(reactions.act(Some(50.0), 60.0), None);
}
