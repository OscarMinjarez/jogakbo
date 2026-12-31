//! What the cat wears for each style.
use crate::tiles::music::Style;
use crate::tiles::pet::wardrobe::{Clothes, Front, Hat, Held, Outfit};

pub fn outfit(style: Option<Style>) -> Outfit {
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
            wear(Hat::Charro, Clothes::jacket(b'K', Front::Bow(b'R')).trim(b'Y'), Held::Trumpet)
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
        Style::Norteno => {
            wear(Hat::Texana, Clothes::jacket(b'G', Front::Shirt).trim(b'W').belt(b'N'), Held::Accordion)
        }
        Style::Salsa => wear(Hat::Panama, Clothes::jacket(b'R', Front::Shirt).trim(b'O'), Held::Nothing),
        Style::Bachata => wear(Hat::None, Clothes::jacket(b'P', Front::Fur).trim(b'M'), Held::Rose),
        Style::Merengue => wear(Hat::Bandana, Clothes::jacket(b'Y', Front::Shirt).trim(b'B'), Held::Maracas),
        Style::Samba => wear(
            Hat::Feathers,
            Clothes::jacket(b'Y', Front::Plain).skirt(b'G').ruffles(b'Y').shiny(),
            Held::Tambourine,
        ),
        Style::Tango => wear(Hat::Slick, Clothes::jacket(b'K', Front::Bow(b'R')), Held::Rose),
        Style::Flamenco => wear(
            Hat::RoseComb,
            Clothes::jacket(b'R', Front::Plain).skirt(b'R').ruffles(b'K').belt(b'K'),
            Held::Fan,
        ),
        Style::Punk => wear(Hat::Mohawk, Clothes::jacket(b'K', Front::Chain(b'S')).belt(b'S'), Held::Nothing),
        Style::Blues => wear(Hat::Bowler, Clothes::jacket(b'B', Front::Shirt), Held::Harmonica),
        Style::Funk => wear(Hat::Fedora, Clothes::jacket(b'K', Front::Shirt).shiny(), Held::Nothing),
        Style::Lofi => wear(Hat::Beanie, Clothes::jacket(b't', Front::Plain), Held::Mug),
        Style::Bollywood => {
            wear(Hat::Turban, Clothes::jacket(b'M', Front::Plain).trim(b'Y').skirt(b'M'), Held::Nothing)
        }
        Style::Trot => {
            wear(Hat::Pompadour, Clothes::jacket(b'R', Front::Bow(b'K')).shiny(), Held::Microphone)
        }
        Style::Kids => wear(Hat::Propeller, Clothes::jacket(b'C', Front::Plain).belt(b'R'), Held::Balloon),
    }
}
