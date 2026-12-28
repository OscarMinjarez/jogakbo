//! What the cat can wear.
mod clothes;
mod hats;
mod held;

pub use clothes::{Clothes, Front};
pub use hats::Hat;
pub use held::Held;

use super::art::paint;
use crate::graphics::{Image, Pixel};

#[derive(Clone, Copy)]
pub struct Outfit {
    pub hat: Hat,
    pub has_shades: bool,
    pub clothes: Clothes,
    pub held: Held,
}

impl Outfit {
    pub const NONE: Outfit =
        Outfit { hat: Hat::Headphones, has_shades: false, clothes: Clothes::NONE, held: Held::Nothing };
}

/// From the corner of the head.
pub fn draw_shades(image: &mut Image, (x, y): (i32, i32)) {
    let (Some(black), Some(shine)) = (paint(b'K'), paint(b'C')) else { return };
    image.rect(x, y + 6, 12, 1, black);
    for lens in [x + 1, x + 7] {
        image.rect(lens, y + 6, 4, 3, black);
        image.dot(lens + 1, y + 7, shine);
    }
}

/// Around the neck, with an end that hangs.
pub fn draw_scarf(image: &mut Image, (x, y): (i32, i32), color: Pixel) {
    image.rect(x + 1, y + 12, 10, 2, color);
    image.rect(x + 8, y + 14, 2, 4, color);
}
