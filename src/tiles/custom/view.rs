//! How the tiles made by the person look.
use super::definition::Definition;
use super::images::Images;
use super::reading::{Reading, UNKNOWN};
use super::BLANKS;
use crate::graphics::{font, theme, Font, Image, Pixel, Span, BLACK, CLEAR, FOOTER_HEIGHT};
use crate::lang::tr;
use crate::tiles::pc::draw_bar;
use crate::tiles::{draw_footer, new_tile, LINE_HEIGHT};

const MARGIN: usize = 9;
const BAR_HEIGHT: usize = 12;
/// The dock takes about five steps in each second.
const STEPS: i32 = 5;
/// How much an image sinks when it is pressed.
const SINK: usize = 4;

/// At which moment an image is drawn.
pub struct Pose {
    pub step: i32,
    /// Steps from the last touch.
    pub since: i32,
    pub is_sunk: bool,
}

/// Letters, over a bar if there is one.
pub fn draw_reading(span: Span, definition: &Definition, reading: &Reading) -> Image {
    let (theme, small) = (theme(), font::small());
    let mut tile = new_tile(span);
    // the corners take some room
    let margin = MARGIN.max(theme.corners / 2);
    let width = tile.width - 2 * margin;
    let title = small.clean(reading.title.as_deref().unwrap_or(definition.title()));
    tile.paste(&small.line(&small.cut(&title, width), LINE_HEIGHT, theme.text, CLEAR), margin, 8);

    let color = reading.color.unwrap_or(definition.color());
    let top = 8 + LINE_HEIGHT;
    let mut bottom = tile.height - FOOTER_HEIGHT;
    if definition.has_bar() && reading.percent.is_some() {
        bottom -= BAR_HEIGHT + 10;
        draw_bar(&mut tile, reading.percent, bottom, |_| color);
    }
    let color = if reading.value == UNKNOWN { theme.gray } else { color };
    let value = font::big(&reading.value, width, bottom - top, color);
    let (x, y) = ((tile.width - value.width) / 2, top + (bottom - top - value.height) / 2);
    tile.paste(&value, x, y);
    draw_detail(&mut tile, &small, reading, &reading.detail);
    tile
}

/// The image, and below it what there is to say. Without a text, only the image.
/// notice: something about the last touch, instead of what it says.
pub fn draw_picture(
    images: &mut Images,
    span: Span,
    (definition, reading): (&Definition, &Reading),
    (image, pose): (&str, Pose),
    notice: Option<&str>,
) -> Image {
    let small = font::small();
    let text = match reading {
        _ if notice.is_some() => notice.unwrap_or_default(),
        Reading { is_error: true, .. } => &reading.detail,
        Reading { value, .. } if !BLANKS.contains(&value.as_str()) => value,
        _ => reading.title.as_deref().unwrap_or(definition.title()),
    };
    let text = small.clean(text);
    let mut tile = new_tile(span);
    let height = if text.is_empty() { tile.height } else { tile.height - FOOTER_HEIGHT };
    let color = reading.color.unwrap_or(definition.color());
    match images.frames(image, definition.frames(), (tile.width, height), color) {
        Some(frames) => {
            let on_touch = definition.moves_on_touch();
            let moved = if on_touch { pose.since } else { pose.step };
            let frame = (moved.max(0) as i64 * definition.speed() as i64 / STEPS as i64) as usize;
            // after a touch they are seen once
            let frame = if on_touch && frame >= frames.len() { 0 } else { frame };
            let frame = &frames[reading.frame.unwrap_or(frame) % frames.len()];
            if pose.is_sunk {
                tile.paste(&darker(frame), SINK, SINK);
            } else {
                tile.paste(frame, 0, 0);
            }
        }
        None => {
            let text = small.centered(tr("No image"), tile.width, height, theme().gray, CLEAR);
            tile.paste(&text, 0, 0);
        }
    }
    if !text.is_empty() {
        draw_detail(&mut tile, &small, reading, &text);
    }
    tile
}

fn draw_detail(tile: &mut Image, font: &Font, reading: &Reading, text: &str) {
    let color = if reading.is_error { theme().red } else { theme().text };
    draw_footer(tile, font, text, color);
}

fn darker(image: &Image) -> Image {
    let darken = |&pixel: &Pixel| crate::graphics::mix(pixel, BLACK, 30);
    Image { pixels: image.pixels.iter().map(darken).collect(), ..*image }
}
