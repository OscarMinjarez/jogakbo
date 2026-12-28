//! The lyrics in a tile of their own: the line that is being sung in the middle, those around it
//! dimmer, and the color of the cover behind.
use super::approximate::Approximate;
use super::draw::{fit, styles, wrap, Style};
use super::{timing, Lines, Status, Text, Timing};
use crate::graphics::{blend, mix, Font, Image, Pixel, Span, BLACK, CLEAR, WHITE};
use crate::lang::tr;

const MARGIN: usize = 14;
/// Between two lines that are sung one after the other.
const SPACE: usize = 8;
/// How much of the background the lines have, from the nearest to the current one.
const DIMMED: [u32; 3] = [35, 50, 60];
/// What is seen in a pause of the voice.
const PAUSE: &str = "...";

/// position: second of the song. fonts: from the largest to the smallest.
pub fn draw_tile(
    span: Span,
    status: &Status,
    (position, now): (f64, f64),
    timing: &Timing,
    background: Pixel,
    fonts: [&Font; 3],
) -> Image {
    // the line that is being sung is seen above the buttons, to compare it with the voice
    let hidden = if timing.is_shown(now) { timing::HEIGHT } else { 0 };
    let mut tile = Image::new(span.width(), span.height() - hidden, background);
    let position = position + timing.offset;
    let text = text_color(background);
    let [_, medium, small] = fonts;
    let (current, others) = if span.columns > 1 {
        (styles(fonts), Style::new(medium, 1, 2, 27))
    } else {
        ([Style::new(medium, 1, 3, 27), Style::new(small, 1, 4, 22)], Style::new(small, 1, 2, 22))
    };
    match status {
        Status::Found(Text::Timed(lines)) => draw_lines(&mut tile, lines, position, text, current, others),
        Status::Found(Text::Approximate(lyrics)) => {
            draw_approximate(&mut tile, lyrics, position, text, others);
        }
        status => {
            let color = mix(text, background, DIMMED[0]);
            draw_message(&mut tile, message(status), color, others);
        }
    }
    if timing.is_shown(now) {
        let lyrics = std::mem::replace(&mut tile, Image::new(span.width(), span.height(), background));
        tile.paste(&lyrics, 0, 0);
        timing.draw(&mut tile, background, text);
    }
    tile
}

fn message(status: &Status) -> &'static str {
    match status {
        Status::Off => tr("The title and the artist are sent to lrclib.net"),
        Status::NoSong => tr("Play something on Spotify"),
        Status::Searching => tr("Looking for the lyrics"),
        Status::Offline => tr("No connection"),
        Status::Found(_) | Status::Missing => tr("This song has no lyrics"),
    }
}

fn draw_message(tile: &mut Image, message: &str, color: Pixel, style: Style) {
    let (font, height) = (style.font, style.line_height);
    let width = tile.width - 2 * MARGIN;
    let lines = wrap(font, message, width);
    let mut y = tile.height.saturating_sub(lines.len() * height) / 2;
    for line in lines {
        tile.paste(&font.centered(&font.cut(&line, width), width, height, color, CLEAR), MARGIN, y);
        y += height;
    }
}

fn draw_lines(tile: &mut Image, lines: &Lines, position: f64, text: Pixel, sizes: [Style; 2], other: Style) {
    let background = tile.pixels[0];
    let width = tile.width - 2 * MARGIN;
    let (before, current, after) = lines.around(position);
    let is_waiting = current.is_none_or(str::is_empty);
    let (style, rows) = fit(if is_waiting { PAUSE } else { current.unwrap_or(PAUSE) }, width, sizes);
    let top = tile.height.saturating_sub(rows.len() * style.line_height) / 2;
    let mut y = top;
    for row in rows {
        tile.paste(&style.draw(&row, text), MARGIN, y);
        y += style.line_height;
    }

    let color = |distance: usize| mix(text, background, DIMMED[distance.min(DIMMED.len() - 1)]);
    // the ones that do not fit whole are not drawn
    let mut bottom = top;
    for (distance, line) in before.enumerate() {
        let (_, rows) = fit(line, width, [other; 2]);
        let height = rows.len() * other.line_height + SPACE;
        let Some(start) = bottom.checked_sub(height).filter(|&start| start >= MARGIN) else { break };
        for (i, row) in rows.iter().enumerate() {
            tile.paste(&other.draw(row, color(distance)), MARGIN, start + i * other.line_height);
        }
        bottom = start;
    }
    for (distance, line) in after.enumerate() {
        let (_, rows) = fit(line, width, [other; 2]);
        if y + SPACE + rows.len() * other.line_height + MARGIN > tile.height {
            break;
        }
        y += SPACE;
        for row in rows {
            tile.paste(&other.draw(&row, color(distance)), MARGIN, y);
            y += other.line_height;
        }
    }
}

/// Without times, no line stands out: only the place is near the right one.
fn draw_approximate(tile: &mut Image, lyrics: &Approximate, position: f64, text: Pixel, style: Style) {
    let width = tile.width - 2 * MARGIN;
    let title = mix(text, tile.pixels[0], DIMMED[1]);
    tile.paste(&style.draw(&style.font.cut(tr("Approximate lyrics"), width), title), MARGIN, MARGIN);
    let top = MARGIN + style.line_height;
    let count = tile.height.saturating_sub(top + MARGIN) / style.line_height;
    for (i, row) in lyrics.rows(position, style.font, width, count.max(1)).iter().enumerate() {
        let row = style.draw(&style.font.cut(row, width), text);
        tile.paste(&row, MARGIN, top + i * style.line_height);
    }
}

/// White or black: the one that is easier to read over this color.
fn text_color(background: Pixel) -> Pixel {
    let channel = |shift: u32| (f64::from(background >> shift & 255) / 255.0).powf(2.2);
    let luminance = 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0);
    // where both have the same contrast
    if luminance > 0.18 {
        BLACK
    } else {
        WHITE
    }
}

/// The color that takes the most of the cover, not an average of all of them. Similar tones count
/// together; black, white and grays only win if there is little else.
pub fn main_color(cover: &Image) -> Pixel {
    const TONES: usize = 12;
    const GRAYS: usize = 3;
    const GRAY_WEIGHT: f64 = 0.35;
    // how many pixels, and the sum of their red, green and blue
    let mut groups = [(0.0, [0.0; 3]); TONES + GRAYS];
    for pixel in &cover.pixels {
        let [blue, green, red, _] = pixel.to_le_bytes().map(f64::from);
        let (max, min) = (red.max(green).max(blue), red.min(green).min(blue));
        let range = max - min;
        let group = if max < 45.0 || range < max * 0.2 {
            TONES + (max as usize * GRAYS / 256)
        } else {
            let tone = if max == red {
                (green - blue) / range
            } else if max == green {
                (blue - red) / range + 2.0
            } else {
                (red - green) / range + 4.0
            };
            (tone.rem_euclid(6.0) * TONES as f64 / 6.0).round() as usize % TONES
        };
        groups[group].0 += 1.0;
        for (sum, value) in groups[group].1.iter_mut().zip([red, green, blue]) {
            *sum += value;
        }
    }
    let weight = |group: usize| groups[group].0 * if group < TONES { 1.0 } else { GRAY_WEIGHT };
    let best = (0..groups.len()).max_by(|&a, &b| weight(a).total_cmp(&weight(b))).unwrap_or(0);
    let (count, sums) = groups[best];
    let [red, green, blue] = sums.map(|sum| (sum / f64::max(count, 1.0)) as u8);
    blend(BLACK, Pixel::from_le_bytes([blue, green, red, 255]), 255)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{font, rgb};

    #[test]
    fn the_color_that_takes_the_most() {
        let mut cover = Image::new(10, 10, rgb(0xe8c840));
        cover.rect(0, 0, 10, 4, rgb(0xb02020));
        assert_eq!(main_color(&cover), rgb(0xe8c840)); // not orange
        let mut dark = Image::new(10, 10, rgb(0x101010));
        dark.rect(0, 0, 10, 4, rgb(0x2040c0));
        assert_eq!(main_color(&dark), rgb(0x2040c0));
        assert_eq!(main_color(&Image::new(10, 10, rgb(0x101010))), rgb(0x101010));
    }

    #[test]
    fn the_text_can_be_read() {
        assert_eq!(text_color(rgb(0xedd87f)), BLACK);
        assert_eq!(text_color(rgb(0x203060)), WHITE);
    }

    #[test]
    fn the_current_line_stands_out() {
        let (large, medium, small) = (font::large(), font::medium(), font::small());
        let lines = Lines::parse("[00:01.00] one\n[00:05.00] two\n[00:09.00] three", &small).unwrap();
        let text = Text::Timed(lines);
        let status = Status::Found(&text);
        let draw = |span, second| {
            draw_tile(span, &status, (second, 0.0), &Timing::default(), BLACK, [&large, &medium, &small])
        };
        let tile = draw(Span::new(2, 2), 6.0);
        let has =
            |rows: std::ops::Range<usize>, color| rows.into_iter().any(|y| tile.row(y).contains(&color));
        let middle = tile.height / 2;
        assert!(has(middle - 18..middle + 18, WHITE) && !has(0..middle - 18, WHITE));
        let dimmed = mix(WHITE, BLACK, DIMMED[0]);
        assert!(has(0..middle - 18, dimmed) && has(middle + 18..tile.height, dimmed));
        assert_ne!(tile.pixels, draw(Span::new(2, 2), 10.0).pixels);
        draw(Span::new(1, 1), 0.0);
    }

    #[test]
    fn lyrics_without_times() {
        let (large, medium, small) = (font::large(), font::medium(), font::small());
        let text = (0..20).map(|i| format!("line {i}\n")).collect::<String>();
        let text = Text::Approximate(Approximate::new(&text, 200.0, &small).unwrap());
        let draw = |span, second| {
            draw_tile(
                span,
                &Status::Found(&text),
                (second, 0.0),
                &Timing::default(),
                BLACK,
                [&large, &medium, &small],
            )
            .pixels
        };
        for span in [Span::new(1, 1), Span::new(3, 1), Span::new(2, 2)] {
            assert_ne!(draw(span, 0.0), draw(span, 150.0));
        }
    }
}
