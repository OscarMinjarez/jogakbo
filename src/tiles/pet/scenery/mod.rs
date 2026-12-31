//! What is around the cat.
mod backdrop;
mod festivity;
mod landscape;
mod plants;
mod rising;
mod stage;

pub use festivity::hat as festive_hat;
pub use landscape::{draw, Outside};
pub use rising::Rising;
pub use stage::{Spot, Stage};

use crate::graphics::{mix, Image, Pixel};

/// Colors a point that is already painted.
pub(super) fn tint(image: &mut Image, x: i32, y: i32, color: Pixel, percent: u32) {
    if (0..image.width as i32).contains(&x) && (0..image.height as i32).contains(&y) {
        let i = y as usize * image.width + x as usize;
        image.pixels[i] = mix(image.pixels[i], color, percent);
    }
}
