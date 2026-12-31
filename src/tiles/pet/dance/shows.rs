//! What goes with each style. The same steps and clothes are used by several of them.
use super::acts::Act;
use super::choreography::Choreography;
use super::moves::*;
use super::outfits::outfit;
use super::pose::Pose;
use super::{sign, signatures};
use crate::tiles::music::{Energy, Moment, Part, Signature, Style, Voice};
use crate::tiles::pet::scenery::{Rising, Stage};
use crate::tiles::pet::wardrobe::{Held, Outfit};

/// Beats before going on to the next of its dances.
const BEATS_OF_EACH: f64 = 16.0;
/// Between one of the group and the next, when they draw the question mark.
const CANON_SECONDS: f64 = 0.15;
/// If it is not known when to draw it, there is another one every so many.
const BEATS_OF_A_SIGN: f64 = 8.0;
/// It starts to move this long before a beat, to be there on time.
const AHEAD_SECONDS: f64 = 0.1;

pub struct Show {
    dances: &'static [&'static Dance],
    pub outfit: Outfit,
    pub stage: Stage,
    pub rising: Rising,
    /// Since how many seconds ago it draws a question mark.
    asking: Option<f64>,
    /// The steps of all the song, and in which second of it they are.
    choreography: Option<(&'static Choreography, f64)>,
}

impl Show {
    /// With the steps that everybody knows, if this is their part of the song. If it is not known when
    /// that is, every other time.
    pub fn with_signature(self, signature: Signature, part: Part, moment: &Moment) -> Show {
        let turn = (moment.beats / BEATS_OF_EACH) as usize;
        let since = match part {
            Part::Hook(Some(since)) => since,
            Part::Unknown if !turn.is_multiple_of(2) => return self,
            Part::Hook(None) | Part::Unknown => moment.beats % BEATS_OF_A_SIGN * moment.seconds_per_beat,
            Part::At(at) => return self.with_choreography(signature, at),
            Part::Chorus | Part::Verse => return self,
        };
        let (dances, rising) = signatures::steps(signature);
        // the steps need both paws
        let outfit = Outfit { held: Held::Nothing, ..self.outfit };
        let asking = signatures::asks(signature).then_some(since);
        Show { dances, rising: rising.unwrap_or(self.rising), outfit, asking, ..self }
    }

    fn with_choreography(self, signature: Signature, at: f64) -> Show {
        let Some(steps) = signatures::choreography(signature) else { return self };
        let asking = steps.asking(at);
        let rising = if asking.is_some() { Rising::Nothing } else { self.rising };
        let outfit = Outfit { held: Held::Nothing, ..self.outfit };
        Show { choreography: Some((steps, at)), asking, rising, outfit, ..self }
    }

    /// How much of the question mark is drawn.
    pub fn sign(&self, number: usize) -> Option<f64> {
        self.asking.map(|since| sign::part(since - number as f64 * CANON_SECONDS))
    }

    /// act: what it does instead of dancing, and since how many seconds ago.
    /// number: which one of the group it is, for what they do one after the other.
    pub fn pose(&self, moment: &Moment, act: Option<(Act, f64)>, number: usize) -> Pose {
        let acting = act.and_then(|(act, since)| act.pose(since));
        let pose = acting.unwrap_or_else(|| match (self.choreography, self.sign(number)) {
            (Some((steps, at)), _) => steps.pose(at, number),
            (None, Some(part)) => self.asking(part, moment),
            (None, None) => self.dancing(moment),
        });
        match self.outfit.held {
            // both paws are busy
            _ if acting.is_some() => pose,
            held if held.is_microphone() => pose.with_microphone(moment.voice),
            held if held.is_blown() => pose.with_wind_instrument(moment.voice),
            _ => pose,
        }
    }

    /// When the sign is finished, an arm goes over the head, as if it were another one.
    fn asking(&self, part: f64, moment: &Moment) -> Pose {
        if part == 1.0 {
            ARCH.pose(moment)
        } else {
            self.dances[0].once(part)
        }
    }

    fn dancing(&self, moment: &Moment) -> Pose {
        let ahead = Moment { beats: moment.beats + AHEAD_SECONDS / moment.seconds_per_beat, ..*moment };
        let pose = self.dance(moment).pose(moment).halfway(self.dance(&ahead).pose(&ahead));
        let pose = match moment.energy {
            Energy::Calm => pose.calmed(),
            Energy::Normal => pose,
            Energy::Wild => pose.livened(),
        };
        if matches!(moment.voice, Voice::Holding(_)) {
            pose.holding()
        } else {
            pose
        }
    }

    /// All of them in turn; when the song is calm, only the gentlest, and at its loudest, the liveliest.
    fn dance(&self, moment: &Moment) -> &Dance {
        let turn = (moment.beats / BEATS_OF_EACH) as usize;
        let liveliness = |dance: &&&Dance| dance.liveliness();
        match moment.energy {
            Energy::Calm => self.dances.iter().min_by_key(liveliness).unwrap_or(&self.dances[0]),
            Energy::Normal => self.dances[turn % self.dances.len()],
            Energy::Wild => {
                let average = self.dances.iter().map(|dance| dance.liveliness()).sum::<i32>()
                    / self.dances.len() as i32;
                let lively: Vec<_> =
                    self.dances.iter().filter(|dance| dance.liveliness() >= average).collect();
                lively[turn % lively.len()]
            }
        }
    }

    /// The usual one, if it is not known what is playing.
    pub fn new(style: Option<Style>) -> Show {
        let (dances, stage, rising): (&'static [&'static Dance], Stage, Rising) = match style {
            None => (&[&BOUNCE], Stage::Outdoors, Rising::Notes),
            Some(Style::Pop) => (&[&BOUNCE, &POINT, &FLOSS, &WAVES], Stage::Outdoors, Rising::Stars),
            Some(Style::Rock) => {
                (&[&RIFF, &HEADBANG, &TWIST, &JUMP], Stage::Lights(b'R', b'Y'), Rising::Notes)
            }
            Some(Style::Metal) => (&[&HEADBANG, &WINDMILL, &RIFF], Stage::Fire, Rising::Sparks),
            Some(Style::Electronic) => (&[&SHUFFLE, &JUMP, &ROBOT, &WAVES], Stage::Lasers, Rising::Nothing),
            Some(Style::Kpop) => (&[&POINT, &SHARP, &WAVES], Stage::Lights(b'C', b'P'), Rising::Stars),
            Some(Style::KpopBoys) => {
                (&[&SHARP, &WAVES, &ARM_WAVE, &GROOVE], Stage::Lights(b'V', b'B'), Rising::Stars)
            }
            Some(Style::KpopGirls) => (&[&HEARTS, &POINT, &WAVES], Stage::Lights(b'P', b'M'), Rising::Hearts),
            Some(Style::Jpop) => (&[&JUMP, &POINT], Stage::Lights(b'C', b'Y'), Rising::Petals),
            Some(Style::HipHop) => (&[&GROOVE, &ARM_WAVE, &SKANK], Stage::Speakers, Rising::Nothing),
            Some(Style::Reggaeton) => (&[&PERREO, &GROOVE], Stage::Speakers, Rising::Notes),
            Some(Style::Tropical) => (&[&CUMBIA, &TURNS], Stage::Bulbs, Rising::Notes),
            Some(Style::Banda) => (&[&QUEBRADITA, &STOMP, &TURNS], Stage::Bulbs, Rising::Notes),
            Some(Style::Mariachi) => (&[&FANFARE, &STOMP], Stage::PaperFlags, Rising::Petals),
            Some(Style::Corridos) => (&[&RIFF, &SKANK], Stage::Lights(b'G', b'O'), Rising::Notes),
            Some(Style::Showman) => (&[&SHOW, &POINT, &SING], Stage::Lights(b'Y', b'M'), Rising::Petals),
            Some(Style::Ballad) => (&[&SING, &SWAY], Stage::Spotlight, Rising::Petals),
            Some(Style::Soul) => (&[&SNAP, &SING], Stage::Spotlight, Rising::Notes),
            Some(Style::Disco) => (&[&FEVER, &CLAP, &TURNS], Stage::DiscoBall, Rising::Stars),
            Some(Style::Jazz) => (&[&SNAP, &TWIST, &SWAY], Stage::Spotlight, Rising::Notes),
            Some(Style::Classical) => (&[&CONDUCT, &WALTZ], Stage::Spotlight, Rising::Notes),
            Some(Style::Reggae) => (&[&SKANK, &SWAY], Stage::Outdoors, Rising::Notes),
            Some(Style::Country) => (&[&STOMP, &CLAP, &RIFF], Stage::Outdoors, Rising::Notes),
            Some(Style::Christmas) => (&[&BOUNCE, &CLAP, &TURNS], Stage::Bulbs, Rising::Stars),
            Some(Style::Norteno) => (&[&ACCORDION, &STOMP], Stage::Bulbs, Rising::Notes),
            Some(Style::Salsa) => (&[&SALSA, &TURNS], Stage::Lights(b'O', b'R'), Rising::Notes),
            Some(Style::Bachata) => (&[&BACHATA, &TURNS], Stage::Beach, Rising::Hearts),
            Some(Style::Merengue) => (&[&MERENGUE, &SALSA], Stage::Beach, Rising::Notes),
            Some(Style::Samba) => (&[&SAMBA, &MERENGUE], Stage::Lights(b'G', b'Y'), Rising::Confetti),
            Some(Style::Tango) => (&[&TANGO], Stage::Theater(b'V'), Rising::Petals),
            Some(Style::Flamenco) => (&[&FLAMENCO], Stage::Theater(b'R'), Rising::Nothing),
            Some(Style::Punk) => (&[&POGO, &HEADBANG], Stage::Alley, Rising::Nothing),
            Some(Style::Blues) => (&[&HARP], Stage::City, Rising::Notes),
            Some(Style::Funk) => (&[&MOONWALK, &FEVER, &ROBOT], Stage::DiscoBall, Rising::Nothing),
            Some(Style::Lofi) => (&[&NOD, &SWAY], Stage::City, Rising::Notes),
            Some(Style::Bollywood) => (&[&BHANGRA, &LANTERN], Stage::Palace, Rising::Marigolds),
            Some(Style::Trot) => (&[&TWO_STEP, &SING], Stage::Lights(b'M', b'Y'), Rising::Stars),
            Some(Style::Kids) => (&[&COPY_ME, &CLAP], Stage::Rainbow, Rising::Bubbles),
        };
        Show { dances, outfit: outfit(style), stage, rising, asking: None, choreography: None }
    }
}
