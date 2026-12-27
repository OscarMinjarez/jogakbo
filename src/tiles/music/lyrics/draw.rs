//! The lyrics over the cover: the line that is being sung and, smaller, the one that follows.
use super::Lines;
use crate::graphics::{Font, Image, Pixel, CLEAR, TEXT, WHITE};

/// Height that they take, at the top of the tile.
pub const HEIGHT: usize = 120;
const TOP: usize = 10;
const MARGIN: usize = 12;
const NEXT_HEIGHT: usize = 24;
/// How much of the light of the cover is left behind the letters.
const LIGHT: f64 = 0.4;

/// fonts: from the largest to the smallest. The last one is for the line that follows.
pub fn draw(tile: &mut Image, lines: &Lines, position: f64, fonts: [&Font; 3]) {
    darken(tile);
    let (current, next) = lines.at(position);
    let width = tile.width - 2 * MARGIN;
    let [large, medium, small] = fonts;
    let mut y = TOP;
    for (font, line, height) in fit(current, width, [(large, 2, 36), (medium, 3, 27)]) {
        tile.paste(&font.line(&line, height, WHITE, CLEAR), MARGIN, y);
        y += height;
    }
    tile.paste(&small.line(&small.cut(next, width), NEXT_HEIGHT, TEXT, CLEAR), MARGIN, y);
}

/// The text in the first size (font, how many lines and their height) where all of it fits; if
/// there is none, in the last one and cut.
fn fit<'a>(text: &str, width: usize, sizes: [(&'a Font, usize, usize); 2]) -> Vec<(&'a Font, String, usize)> {
    let in_size = |(font, count, height): (&'a Font, usize, usize)| {
        let mut lines = wrap(font, text, width);
        let fits = lines.len() <= count && lines.iter().all(|line| font.text_width(line) <= width);
        if lines.len() > count {
            lines[count - 1] += " ..";
            lines.truncate(count);
        }
        let lines = lines.into_iter().map(|line| (font, font.cut(&line, width), height)).collect();
        (fits, lines)
    };
    let (fits, lines) = in_size(sizes[0]);
    if fits {
        lines
    } else {
        in_size(sizes[1]).1
    }
}

/// Divides the text into lines, between words.
fn wrap(font: &Font, text: &str, width: usize) -> Vec<String> {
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

fn darken(tile: &mut Image) {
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
        let sizes = [(&*large, 2, 36), (&*medium, 3, 27)];
        let lines = |text: &str| -> Vec<(String, usize)> {
            fit(text, 324, sizes).into_iter().map(|(_, line, height)| (line, height)).collect()
        };
        assert!(lines("").is_empty());
        assert_eq!(lines("one two"), [("one two".to_string(), 36)]);
        let medium_lines = lines("a line with quite a lot of words that needs three of them");
        assert_eq!((medium_lines.len(), medium_lines[0].1), (3, 27));
        let cut = lines(&"many words ".repeat(20));
        assert!(cut.len() == 3 && cut[2].0.ends_with(".."));
        assert!(lines(&"x".repeat(100))[0].0.ends_with(".."));
    }
}
