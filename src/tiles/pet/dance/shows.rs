//! What goes with each style. The same steps and clothes are used by several of them.
use super::moves::*;
use super::pose::Pose;
use crate::tiles::music::Style;
use crate::tiles::pet::scenery::{Rising, Stage};
use crate::tiles::pet::wardrobe::{Clothes, Front, Hat, Held, Outfit};

/// Steps before going on to the next of its dances.
const STEPS_OF_EACH: i32 = 48;

pub struct Show {
    dances: &'static [&'static Dance],
    pub outfit: Outfit,
    pub stage: Stage,
    pub rising: Rising,
}

impl Show {
    pub fn pose(&self, step: i32) -> Pose {
        self.dances[(step / STEPS_OF_EACH) as usize % self.dances.len()].pose(step)
    }

    /// The usual one, if it is not known what is playing.
    pub fn new(style: Option<Style>) -> Show {
        let (dances, stage, rising): (&'static [&'static Dance], Stage, Rising) = match style {
            None => (&[&BOUNCE], Stage::Outdoors, Rising::Notes),
            Some(Style::Pop) => (&[&BOUNCE, &POINT, &WAVES], Stage::Outdoors, Rising::Stars),
            Some(Style::Rock) => (&[&RIFF, &HEADBANG, &JUMP], Stage::Lights(b'R', b'Y'), Rising::Notes),
            Some(Style::Metal) => (&[&HEADBANG, &RIFF], Stage::Fire, Rising::Sparks),
            Some(Style::Electronic) => (&[&JUMP, &WAVES], Stage::Lasers, Rising::Nothing),
            Some(Style::Kpop) => (&[&POINT, &SHARP, &WAVES], Stage::Lights(b'C', b'P'), Rising::Stars),
            Some(Style::KpopBoys) => (&[&SHARP, &WAVES, &GROOVE], Stage::Lights(b'V', b'B'), Rising::Stars),
            Some(Style::KpopGirls) => (&[&HEARTS, &POINT, &WAVES], Stage::Lights(b'P', b'M'), Rising::Hearts),
            Some(Style::Jpop) => (&[&JUMP, &POINT], Stage::Lights(b'C', b'Y'), Rising::Petals),
            Some(Style::HipHop) => (&[&GROOVE, &SKANK], Stage::Speakers, Rising::Nothing),
            Some(Style::Reggaeton) => (&[&PERREO, &GROOVE], Stage::Speakers, Rising::Notes),
            Some(Style::Tropical) => (&[&CUMBIA, &TURNS], Stage::Bulbs, Rising::Notes),
            Some(Style::Banda) => (&[&QUEBRADITA, &STOMP, &TURNS], Stage::Bulbs, Rising::Notes),
            Some(Style::Mariachi) => (&[&STOMP, &SING], Stage::PaperFlags, Rising::Petals),
            Some(Style::Corridos) => (&[&RIFF, &SKANK], Stage::Lights(b'G', b'O'), Rising::Notes),
            Some(Style::Showman) => (&[&SHOW, &POINT, &SING], Stage::Lights(b'Y', b'M'), Rising::Petals),
            Some(Style::Ballad) => (&[&SING, &SWAY], Stage::Spotlight, Rising::Petals),
            Some(Style::Soul) => (&[&SNAP, &SING], Stage::Spotlight, Rising::Notes),
            Some(Style::Disco) => (&[&FEVER, &TURNS], Stage::DiscoBall, Rising::Stars),
            Some(Style::Jazz) => (&[&SNAP, &SWAY], Stage::Spotlight, Rising::Notes),
            Some(Style::Classical) => (&[&CONDUCT], Stage::Spotlight, Rising::Notes),
            Some(Style::Reggae) => (&[&SKANK, &SWAY], Stage::Outdoors, Rising::Notes),
            Some(Style::Country) => (&[&STOMP, &RIFF], Stage::Outdoors, Rising::Notes),
            Some(Style::Christmas) => (&[&BOUNCE, &TURNS], Stage::Bulbs, Rising::Stars),
        };
        Show { dances, outfit: outfit(style), stage, rising }
    }
}

fn outfit(style: Option<Style>) -> Outfit {
    let wear = |hat, clothes, held| Outfit { hat, clothes, held, has_shades: false };
    let Some(style) = style else { return Outfit::NONE };
    match style {
        Style::Pop => Outfit::NONE,
        Style::Rock => wear(Hat::None, Clothes::jacket(b'D', Front::Shirt), Held::ElectricGuitar),
        Style::Metal => {
            wear(Hat::LongHair, Clothes::jacket(b'D', Front::Plain).belt(b'S'), Held::ElectricGuitar)
        }
        Style::Electronic => Outfit { has_shades: true, ..Outfit::NONE },
        Style::Kpop => wear(Hat::Beret, Clothes::jacket(b'W', Front::Bow(b'V')), Held::Microphone),
        Style::KpopBoys => {
            wear(Hat::Fringe, Clothes::jacket(b'K', Front::Chain(b'S')).trim(b'S'), Held::Nothing)
        }
        Style::KpopGirls => {
            wear(Hat::Bow, Clothes::jacket(b'W', Front::Plain).skirt(b'P').shiny(), Held::Nothing)
        }
        Style::Jpop => {
            wear(Hat::Star, Clothes::jacket(b'W', Front::Bow(b'R')).skirt(b'B'), Held::LightStick(b'C'))
        }
        Style::HipHop => Outfit {
            has_shades: true,
            ..wear(Hat::Cap, Clothes::jacket(b'D', Front::Chain(b'Y')), Held::Nothing)
        },
        Style::Reggaeton => Outfit {
            has_shades: true,
            ..wear(Hat::Headphones, Clothes::jacket(b'P', Front::Chain(b'Y')), Held::Nothing)
        },
        Style::Tropical => wear(Hat::Straw, Clothes::jacket(b'C', Front::Shirt).trim(b'Y'), Held::Maracas),
        Style::Banda => {
            wear(Hat::Tejana, Clothes::jacket(b'R', Front::Shirt).trim(b'Y').belt(b'K'), Held::Nothing)
        }
        Style::Mariachi => {
            wear(Hat::Charro, Clothes::jacket(b'K', Front::Bow(b'R')).trim(b'Y'), Held::Nothing)
        }
        Style::Corridos => Outfit {
            has_shades: true,
            ..wear(Hat::Cap, Clothes::jacket(b'W', Front::Chain(b'Y')), Held::Guitar)
        },
        Style::Showman => {
            wear(Hat::None, Clothes::jacket(b'V', Front::Bow(b'Y')).trim(b'Y').shiny(), Held::Microphone)
        }
        Style::Ballad => wear(Hat::None, Clothes::jacket(b'K', Front::Bow(b'K')), Held::Microphone),
        Style::Soul => wear(Hat::Fedora, Clothes::jacket(b'M', Front::Shirt), Held::Microphone),
        Style::Disco => wear(Hat::Afro, Clothes::jacket(b'W', Front::Chain(b'Y')).shiny(), Held::Nothing),
        Style::Jazz => Outfit {
            has_shades: true,
            ..wear(Hat::Fedora, Clothes::jacket(b'D', Front::Bow(b'R')), Held::Nothing)
        },
        Style::Classical => wear(Hat::Wig, Clothes::jacket(b'K', Front::Bow(b'S')), Held::Baton),
        Style::Reggae => wear(Hat::Rasta, Clothes::NONE, Held::Nothing),
        Style::Country => wear(Hat::Cowboy, Clothes::jacket(b'B', Front::Shirt).belt(b'N'), Held::Guitar),
        Style::Christmas => wear(Hat::Santa, Clothes::jacket(b'R', Front::Plain).trim(b'W'), Held::Nothing),
    }
}
