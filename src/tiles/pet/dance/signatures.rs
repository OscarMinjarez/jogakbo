//! What goes with the songs that have their own dance.
use super::choreography::{Choreography, WHAT_IS_LOVE};
use super::moves::*;
use crate::tiles::music::Signature;
use crate::tiles::pet::scenery::Rising;
use crate::tiles::pet::wardrobe::{Clothes, Front, Hat, Held, Outfit};

/// Its steps and, if it is not that of the style, what goes up around the cat.
pub fn steps(signature: Signature) -> (&'static [&'static Dance], Option<Rising>) {
    match signature {
        Signature::WhatIsLove => (&[&QUESTION], Some(Rising::Nothing)),
        Signature::Tt => (&[&CRY], Some(Rising::Tears)),
        Signature::CheerUp => (&[&SHY], None),
        Signature::Gee => (&[&CRAB], None),
        Signature::SorrySorry => (&[&RUB], None),
        Signature::DduDu => (&[&SHOTS], None),
        Signature::GangnamStyle => (&[&HORSE], None),
        Signature::Macarena => (&[&MACARENA], None),
        Signature::PayasoDeRodeo => (&[&RODEO], None),
        Signature::Asereje => (&[&KETCHUP], None),
        Signature::Ymca => (&[&LETTERS], None),
        Signature::Thriller => (&[&CLAWS], None),
        Signature::StayinAlive => (&[&FEVER], None),
        Signature::BillieJean => (&[&MOONWALK], None),
        Signature::SingleLadies => (&[&RING], None),
    }
}

/// Its steps from the beginning to the end, if they are known.
pub fn choreography(signature: Signature) -> Option<&'static Choreography> {
    (signature == Signature::WhatIsLove).then_some(&WHAT_IS_LOVE)
}

/// Whether its steps draw a question mark.
pub fn asks(signature: Signature) -> bool {
    signature == Signature::WhatIsLove
}

/// What each one of the group wears, if they are not dressed alike.
pub fn costume(signature: Signature, number: usize) -> Option<Outfit> {
    let wear = |hat, clothes| Outfit { hat, clothes, held: Held::Nothing, has_shades: false };
    // as in the films of its video: a princess and the yellow dress of La La Land
    match (signature, number) {
        (Signature::WhatIsLove, 0) => {
            Some(wear(Hat::Crown, Clothes::jacket(b'W', Front::Plain).trim(b'P').skirt(b'P').shiny()))
        }
        (Signature::WhatIsLove, 1) => Some(wear(Hat::None, Clothes::jacket(b'Y', Front::Plain).skirt(b'Y'))),
        (Signature::WhatIsLove, _) => {
            Some(wear(Hat::Bow, Clothes::jacket(b'C', Front::Plain).trim(b'W').skirt(b'B')))
        }
        _ => None,
    }
}
