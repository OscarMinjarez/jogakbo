//! The lyrics over the cover: the line that is being sung and, smaller, the one that follows.
use super::Lines;
use crate::graphics::{Font, Image, Pixel, CLEAR, TEXT, WHITE};

/// Height that they take, at the top of the tile.
pub const HEIGHT: usize = 120;
const TOP: usize = 10;
pub const MARGIN: usize = 12;
const NEXT_HEIGHT: usize = 24;
/// How much of the light of the cover is left behind the letters.
const LIGHT: f64 = 0.4;

/// A way of writing the line that is being sung.
#[derive(Clone, Copy)]
pub struct Style<'a> {
    pub font: &'a Font,
    /// How many real pixels each pixel of the letters takes.
    scale: usize,
    max_lines: usize,
    pub line_height: usize,
}

impl<'a> Style<'a> {
    pub fn new(font: &'a Font, scale: usize, max_lines: usize, line_height: usize) -> Style<'a> {
        Style { font, scale, max_lines, line_height }
    }

    pub fn draw(&self, line: &str, color: Pixel) -> Image {
        self.font.line(line, self.line_height / self.scale, color, CLEAR).upscale(self.scale)
    }
}

/// fonts: from the largest to the smallest. The last one is for the line that follows.
pub fn draw(tile: &mut Image, lines: &Lines, position: f64, fonts: [&Font; 3]) {
    darken(tile);
    let (current, next) = lines.at(position);
    let width = tile.width - 2 * MARGIN;
    let small = fonts[2];
    let (style, current) = fit(current, width, styles(fonts));
    let mut y = TOP;
    for line in current {
        tile.paste(&style.draw(&line, WHITE), MARGIN, y);
        y += style.line_height;
    }
    if y + NEXT_HEIGHT <= HEIGHT {
        tile.paste(&small.line(&small.cut(next, width), NEXT_HEIGHT, TEXT, CLEAR), MARGIN, y);
    }
}

/// The usual one, and the one for long lines. The largest pixel font has very thin strokes: the
/// smallest one, enlarged, takes the same and its squares can be seen.
pub fn styles([large, medium, small]: [&Font; 3]) -> [Style<'_>; 2] {
    let usual = if small.is_pixel() { Style::new(small, 2, 3, 32) } else { Style::new(large, 1, 2, 36) };
    [usual, Style::new(medium, 1, 3, 27)]
}

/// The text in the first style where all of it fits; if there is none, in the last one and cut.
pub fn fit<'a>(text: &str, width: usize, [usual, long]: [Style<'a>; 2]) -> (Style<'a>, Vec<String>) {
    let lines = wrap(usual.font, text, width / usual.scale);
    let is_narrow = |line: &String| usual.font.text_width(line) <= width / usual.scale;
    if lines.len() <= usual.max_lines && lines.iter().all(is_narrow) {
        return (usual, lines);
    }
    let width = width / long.scale;
    let mut lines = wrap(long.font, text, width);
    if lines.len() > long.max_lines {
        lines[long.max_lines - 1] += " ..";
        lines.truncate(long.max_lines);
    }
    (long, lines.iter().map(|line| long.font.cut(line, width)).collect())
}

/// Divides the text into lines, between words.
pub fn wrap(font: &Font, text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if font.text_width(&format!("{line} {word}")) <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.into()),
        }
    }
    lines
}

pub fn darken(tile: &mut Image) {
    let end = tile.width * HEIGHT.min(tile.height);
    for pixel in &mut tile.pixels[..end] {
        let [blue, green, red, _] = pixel.to_le_bytes().map(|value| (f64::from(value) * LIGHT) as u8);
        *pixel = Pixel::from_le_bytes([blue, green, red, 255]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::font;

    #[test]
    fn long_lines_get_smaller_and_then_are_cut() {
        let (large, medium) = (font::large(), font::medium());
        let styles = [Style::new(&large, 1, 2, 36), Style::new(&medium, 1, 3, 27)];
        let lines = |text: &str| -> Vec<(String, usize)> {
            let (style, lines) = fit(text, 324, styles);
            lines.into_iter().map(|line| (line, style.line_height)).collect()
        };
        assert!(lines("").is_empty());
        assert_eq!(lines("one two"), [("one two".to_string(), 36)]);
        let medium_lines = lines("a line with quite a lot of words that needs three of them");
        assert_eq!((medium_lines.len(), medium_lines[0].1), (3, 27));
        let cut = lines(&"many words ".repeat(20));
        assert!(cut.len() == 3 && cut[2].0.ends_with(".."));
        assert!(lines(&"x".repeat(100))[0].0.ends_with(".."));
    }

    #[test]
    fn squares_that_can_be_seen_in_the_pixel_themes() {
        let (large, medium, small) = (font::large(), font::medium(), font::small());
        let [usual, _] = styles([&large, &medium, &small]);
        let line = usual.draw("abc", WHITE);
        assert_eq!((usual.scale, line.width, line.height), (2, 2 * small.text_width("abc"), 32));
        let is_square = |x: usize, y: usize| line.row(y)[x] == line.row(y / 2 * 2)[x / 2 * 2];
        assert!((0..line.height).all(|y| (0..line.width).all(|x| is_square(x, y))));
    }
}
