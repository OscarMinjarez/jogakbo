//! The bars in front of the cover. Each beat is born in the middle and goes away to both sides; over
//! each bar there is a line that falls slowly.
use super::rhythm::Rhythm;
use super::{Artwork, Track, COVER_SCALE, MARGIN};
use crate::graphics::{mix, Image, Pixel, WHITE};

/// In fat pixels; with less room, all of them are shorter.
const HIGHEST: usize = 30;
/// How long a beat takes to go from one bar to the next one.
const TRAVEL_SECONDS: f64 = 0.05;
/// How much lower the last bar of each side is than the one in the middle.
const FALL_TO_THE_SIDES: f64 = 0.4;
/// How different can be those that are together.
const VARIETY: f64 = 0.35;
/// What is looked at to know how far a bar and its line have fallen.
const LOOK_BACK: f64 = 0.1;
/// How much they fall each time, from 0 to 1.
const BAR_FALL: f64 = 0.22;
const LINE_FALL: f64 = 0.07;
const LINE_LOOKS: usize = 10;
/// The top of a bar is this much lighter, in percent.
const TOP_LIGHT: usize = 45;

/// In fat pixels. It is two columns wide.
struct Bar {
    x: usize,
    height: usize,
    /// How high its line is; never under the bar.
    line: usize,
}

/// The cover with the bars in front, below this row. Each column takes this many fat pixels.
pub fn draw(track: &Track, artwork: &Artwork, rhythm: &Rhythm, column: usize, top: usize) -> Image {
    let mut image = artwork.background.clone();
    let highest = room(artwork, top);
    for bar in bars(track, artwork, rhythm, column, top) {
        let (x, width) = (bar.x as i32, 2 * column as i32);
        for row in 0..bar.height {
            let color = shade(artwork.bar_color, row, highest);
            image.rect(x, (artwork.bars_bottom - 1 - row) as i32, width, 1, color);
        }
        if bar.line > bar.height {
            image.rect(x, (artwork.bars_bottom - bar.line) as i32, width, 1, line_color(artwork.bar_color));
        }
    }
    image
}

/// The same in real pixels: round, thinner and in the middle.
pub fn draw_smooth(tile: &mut Image, track: &Track, artwork: &Artwork, rhythm: &Rhythm, top: usize) {
    const WIDTH: usize = 8;
    const LINE_HEIGHT: usize = 4;
    let step_width = 3 * COVER_SCALE;
    let count = (tile.width - 2 * MARGIN + step_width - WIDTH) / step_width;
    let left = (tile.width - count * step_width + step_width - WIDTH) / 2;
    let bottom = artwork.bars_bottom * COVER_SCALE;
    for (i, bar) in bars(track, artwork, rhythm, 1, top).take(count).enumerate() {
        let x = (left + i * step_width) as i32;
        let height = (bar.height * COVER_SCALE).max(WIDTH);
        tile.pill(x, (bottom - height) as i32, WIDTH as i32, height as i32, artwork.bar_color);
        if bar.line > bar.height + 1 {
            let y = (bottom - bar.line * COVER_SCALE) as i32;
            tile.pill(x, y, WIDTH as i32, LINE_HEIGHT as i32, line_color(artwork.bar_color));
        }
    }
}

fn bars<'a>(
    track: &Track,
    artwork: &Artwork,
    rhythm: &'a Rhythm,
    column: usize,
    top: usize,
) -> impl Iterator<Item = Bar> + 'a {
    let highest = room(artwork, top) as f64;
    let (count, playing) = (artwork.background.width.div_ceil(3 * column), track.playing);
    let pixels = move |height: f64| if playing { (height * highest).round().max(1.0) as usize } else { 1 };
    (0..count).map(move |i| Bar {
        x: i * 3 * column,
        height: pixels(fallen(rhythm, (i, count), 0.0)),
        line: pixels(line(rhythm, (i, count))),
    })
}

fn room(artwork: &Artwork, top: usize) -> usize {
    artwork.bars_bottom.saturating_sub(top + 4).min(HIGHEST)
}

/// How high the sound pushes a bar, from 0 to 1.
fn pushed((bar, count): (usize, usize), rhythm: &Rhythm, ago: f64) -> f64 {
    let middle = (count - 1) as f64 / 2.0;
    let from_middle = (bar as f64 - middle).abs();
    let level = rhythm.level(ago + from_middle * TRAVEL_SECONDS);
    let side = 1.0 - FALL_TO_THE_SIDES * from_middle / middle.max(1.0);
    // a wave that goes slowly along them
    let wave = (bar as f64 * 2.4 + rhythm.beats() * 0.4).sin();
    level * side * (1.0 - VARIETY / 2.0 + VARIETY / 2.0 * wave)
}

/// It goes up at once, and falls little by little.
fn fallen(rhythm: &Rhythm, bar: (usize, usize), ago: f64) -> f64 {
    highest(3, BAR_FALL, |before| pushed(bar, rhythm, ago + before))
}

fn line(rhythm: &Rhythm, bar: (usize, usize)) -> f64 {
    highest(LINE_LOOKS, LINE_FALL, |before| fallen(rhythm, bar, before))
}

/// Where something is now, if it was at these heights and falls this much each time.
fn highest(looks: usize, fall: f64, height: impl Fn(f64) -> f64) -> f64 {
    (0..looks).map(|look| height(look as f64 * LOOK_BACK) - look as f64 * fall).fold(0.0, f64::max)
}

/// Lighter towards the top.
fn shade(color: Pixel, row: usize, highest: usize) -> Pixel {
    mix(color, WHITE, (row / 3 * 3 * TOP_LIGHT / highest.max(1)) as u32)
}

fn line_color(color: Pixel) -> Pixel {
    mix(color, WHITE, 75)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beats_go_from_the_middle_to_the_sides() {
        const COUNT: usize = 21;
        let heights = |now: f64| -> Vec<f64> {
            let rhythm = Rhythm::made_up(now);
            (0..COUNT).map(|bar| fallen(&rhythm, (bar, COUNT), 0.0)).collect()
        };
        let all: Vec<_> = (0..40).map(|i| heights(f64::from(i) * 0.1)).collect();
        assert!(all.iter().flatten().all(|height| (0.0..=1.0).contains(height)));
        assert!(all.windows(2).all(|pair| pair[0] != pair[1]));
        let average = |bar: usize| all.iter().map(|heights| heights[bar]).sum::<f64>();
        assert!(average(COUNT / 2) > average(0) && average(COUNT / 2) > average(COUNT - 1));
    }

    #[test]
    fn a_line_is_never_under_its_bar() {
        for i in 0..50 {
            let rhythm = Rhythm::made_up(f64::from(i) * 0.13);
            assert!((0..20).all(|bar| line(&rhythm, (bar, 20)) >= fallen(&rhythm, (bar, 20), 0.0)));
        }
    }
}
