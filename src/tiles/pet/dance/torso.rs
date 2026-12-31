//! Tilts the body: the hips stay in their place and the shoulders go to one side.
use crate::graphics::Image;

/// Draws something with each of its rows moved more the higher it is. rows: that of the shoulders, that move
/// the whole lean, and that of the hips, that do not move.
pub fn leaning(image: &mut Image, (shoulders, hips): (i32, i32), lean: i32, draw: impl FnOnce(&mut Image)) {
    if lean == 0 {
        return draw(image);
    }
    let before = image.clone();
    let mut straight = image.clone();
    draw(&mut straight);
    let width = image.width as i32;
    for (i, (pixel, before)) in straight.pixels.iter().zip(&before.pixels).enumerate() {
        if pixel != before {
            let (x, y) = (i as i32 % width, i as i32 / width);
            let moved = lean * (hips - y).clamp(0, hips - shoulders) / (hips - shoulders);
            image.dot(x + moved, y, *pixel);
        }
    }
}

#[test]
fn the_shoulders_move_and_the_hips_do_not() {
    use crate::graphics::{BLACK, WHITE};
    let mut image = Image::new(8, 5, BLACK);
    leaning(&mut image, (0, 4), 2, |image| image.rect(3, 0, 1, 5, WHITE));
    let place = |y: usize| image.row(y).iter().position(|pixel| *pixel == WHITE);
    assert_eq!([0, 2, 4].map(place), [Some(5), Some(4), Some(3)]);
}
