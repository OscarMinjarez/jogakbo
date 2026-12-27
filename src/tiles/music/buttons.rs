//! Previous, play or pause, and next.
use super::MARGIN;
use crate::graphics::{theme, Image, Pixel, Span, ART_SCALE, BLACK, BORDER, CLEAR, WHITE};

/// What each one asks for, from left to right.
pub const ACTIONS: [&str; 3] = ["previous", "play", "next"];
pub const PLAY: usize = 1;
/// Height of their row, with the space below.
pub const AREA: usize = HEIGHT + MARGIN;

const HEIGHT: usize = 42;
const SPACE: usize = 8;
/// A finger is not precise: this far above and below still counts.
const TOUCH_MARGIN: usize = 10;

const PREVIOUS_ICON: &str = "\
WW..W...W
WW.WW..WW
WWWWW.WWW
WWWWWWWWW
WWWWW.WWW
WW.WW..WW
WW..W...W";
const NEXT_ICON: &str = "\
W...W..WW
WW..WW.WW
WWW.WWWWW
WWWWWWWWW
WWW.WWWWW
WW..WW.WW
W...W..WW";
const PLAY_ICON: &str = "\
W........
WWW......
WWWWW....
WWWWWWW..
WWWWWWWWW
WWWWWWW..
WWWWW....
WWW......
W........";
const PAUSE_ICON: &str = "\
WWW...WWW
WWW...WWW
WWW...WWW
WWW...WWW
WWW...WWW
WWW...WWW
WWW...WWW
WWW...WWW
WWW...WWW";

/// Draws the three of them; the one that was just pressed, in white.
pub fn draw(tile: &mut Image, top: usize, is_playing: bool, color: Pixel, pressed: Option<usize>) {
    let play_icon = if is_playing { PAUSE_ICON } else { PLAY_ICON };
    let width = (tile.width - 2 * MARGIN - 2 * SPACE) / 3;
    for (i, icon) in [PREVIOUS_ICON, play_icon, NEXT_ICON].into_iter().enumerate() {
        let x = MARGIN + i * (width + SPACE);
        let (background, ink) = match i {
            _ if pressed == Some(i) => (WHITE, BLACK),
            PLAY => (color, BLACK),
            _ => (BORDER, WHITE),
        };
        tile.pill(x as i32, top as i32, width as i32, HEIGHT as i32, background);
        if theme().is_smooth {
            let middle = (x + width / 2, top + HEIGHT / 2);
            draw_smooth_icon(tile, i, is_playing, (middle.0 as i32, middle.1 as i32), ink);
            continue;
        }
        let icon = draw_icon(icon, ink);
        tile.paste(&icon, x + (width - icon.width) / 2, top + (HEIGHT - icon.height) / 2);
    }
}

fn draw_smooth_icon(tile: &mut Image, button: usize, is_playing: bool, (x, y): (i32, i32), ink: Pixel) {
    if button != PLAY {
        let is_left = button < PLAY;
        for left in [-10, 0] {
            tile.triangle(x + left - i32::from(!is_left), y - 8, (11, 16), is_left, ink);
        }
        tile.pill(if is_left { x - 13 } else { x + 10 }, y - 8, 3, 16, ink);
    } else if is_playing {
        tile.pill(x - 9, y - 10, 6, 20, ink);
        tile.pill(x + 3, y - 10, 6, 20, ink);
    } else {
        tile.triangle(x - 7, y - 11, (19, 22), false, ink);
    }
}

fn draw_icon(icon: &str, color: Pixel) -> Image {
    let width = icon.lines().next().unwrap_or("").len();
    let mut image = Image::new(width, icon.lines().count(), CLEAR);
    image.letters(0, 0, icon, |letter| (letter == b'W').then_some(color));
    image.upscale(ART_SCALE)
}

/// Where their row starts: below the text or, in a low tile, over the cover.
pub fn top(span: Span, text_area: usize) -> usize {
    if span.rows > 1 {
        span.height() - AREA
    } else {
        (span.height() - text_area - HEIGHT) / 2
    }
}

/// The button under a point of the tile.
pub fn at(span: Span, top: usize, x: i32, y: i32) -> Option<usize> {
    let (first, last) = (top.saturating_sub(TOUCH_MARGIN), top + HEIGHT + TOUCH_MARGIN);
    let is_inside = (first as i32..last as i32).contains(&y);
    is_inside.then(|| (x.max(0) as usize * 3 / span.width()).min(2))
}
