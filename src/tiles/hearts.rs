//! Hearts that float up when a tile is petted.
use crate::graphics::{Image, RED};

const HEART: &str = "\
.R.R.
RRRRR
RRRRR
.RRR.
..R..";

/// One more every few steps, going up from this point. They fade away at the end.
pub fn draw_hearts(image: &mut Image, x: i32, y: i32, poked: i32) {
    for (i, side) in [-9, 7, -2].into_iter().enumerate() {
        let age = poked - i as i32 * 3;
        if (0..8).contains(&age) {
            let sway = [0, 1, 0, -1][age as usize % 4];
            image.letters(x + side + sway, y - age * 2, HEART, |letter| (letter == b'R').then_some(RED));
        }
    }
}
