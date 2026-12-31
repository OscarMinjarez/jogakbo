//! A question mark that a paw draws in the air.
use crate::graphics::{rgb, Image, Pixel, BLACK, WHITE};

/// What it takes to draw it.
const DRAW_SECONDS: f64 = 0.9;
/// Its squares, in the order in which they are drawn. The last one is the dot.
const SQUARES: [(i32, i32); 11] =
    [(0, 2), (0, 1), (1, 0), (2, 0), (3, 0), (4, 1), (4, 2), (3, 3), (2, 4), (2, 5), (2, 8)];
const SPACE: i32 = 2;
/// They overlap, so that the line has no holes.
const SIZE: i32 = 3;
const COLOR: Pixel = rgb(0xff7ab8);
/// Its corner, from the middle of the cat and its ground.
const PLACE: (i32, i32) = (9, -39);

/// How much of it is drawn, from 0 to 1.
pub fn part(since: f64) -> f64 {
    (since / DRAW_SECONDS).clamp(0.0, 1.0)
}

/// The newest square shines.
pub fn draw(image: &mut Image, (center, ground): (i32, i32), part: f64) {
    let drawn = (part * SQUARES.len() as f64).ceil() as usize;
    let (left, top) = (center + PLACE.0, ground + PLACE.1);
    let corners = || SQUARES.into_iter().take(drawn).map(|(x, y)| (left + x * SPACE, top + y * SPACE));
    for (x, y) in corners() {
        image.rect(x - 1, y - 1, SIZE + 2, SIZE + 2, BLACK);
    }
    for (i, (x, y)) in corners().enumerate() {
        let is_newest = i + 1 == drawn && part < 1.0;
        image.rect(x, y, SIZE, SIZE, if is_newest { WHITE } else { COLOR });
    }
}
