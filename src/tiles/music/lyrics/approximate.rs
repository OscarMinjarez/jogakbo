//! Lyrics that do not say when each line is sung: they are spread over the song. As the place is
//! only near the right one, several lines are seen and none of them stands out.
use super::draw::{darken, wrap, MARGIN};
use crate::graphics::{Font, Image, CLEAR, GRAY, TEXT};
use crate::lang::tr;

/// Parts of a song where the lyrics usually start and end.
const START: f64 = 0.07;
const END: f64 = 0.97;
/// What each line lasts besides its letters, and the space between verses, both in letters.
const LINE_LETTERS: usize = 10;
const SPACE_LETTERS: usize = 30;

const MAX_LINES: usize = 1000;
const MAX_LENGTH: usize = 200;

const TOP: usize = 5;
const TITLE_HEIGHT: usize = 19;
const ROW_HEIGHT: usize = 19;
const ROWS: usize = 5;

/// Each line with the second in which it may be sung.
#[derive(Debug, PartialEq)]
pub struct Approximate(Vec<(f64, String)>);

impl Approximate {
    /// None if there is nothing that the font can write.
    pub fn new(text: &str, seconds: f64, font: &Font) -> Option<Approximate> {
        let mut letters = 0;
        let mut lines = vec![];
        for line in text.lines().take(MAX_LINES).map(str::trim) {
            if line.is_empty() {
                letters += SPACE_LETTERS;
                continue;
            }
            let line: String = line.chars().take(MAX_LENGTH).collect();
            let length = line.chars().count();
            if font.can_write(&line) {
                lines.push((letters, font.clean(&line)));
            }
            letters += LINE_LETTERS + length;
        }
        let second = |before: usize| seconds * (START + (END - START) * before as f64 / letters as f64);
        let lines: Vec<_> = lines.into_iter().map(|(before, line)| (second(before), line)).collect();
        (!lines.is_empty()).then_some(Approximate(lines))
    }

    /// What fits in these rows around this second. Less than half of them were already sung.
    pub fn rows(&self, position: f64, font: &Font, width: usize, count: usize) -> Vec<String> {
        let current = self.0.partition_point(|(second, _)| *second <= position).saturating_sub(1);
        let (before, after) = self.0.split_at(current);
        let divided = |lines: &[(f64, String)]| -> Vec<String> {
            lines.iter().flat_map(|(_, line)| wrap(font, line, width)).collect()
        };
        let count_before = count.saturating_sub(1) / 2;
        let mut rows = divided(&before[before.len().saturating_sub(count_before)..]);
        rows.drain(..rows.len().saturating_sub(count_before));
        rows.extend(divided(&after[..after.len().min(count)]));
        rows.truncate(count);
        rows
    }

    pub fn draw(&self, tile: &mut Image, position: f64, font: &Font) {
        darken(tile);
        let width = tile.width - 2 * MARGIN;
        let title = font.cut(tr("Approximate lyrics"), width);
        tile.paste(&font.line(&title, TITLE_HEIGHT, GRAY, CLEAR), MARGIN, TOP);
        for (i, row) in self.rows(position, font, width, ROWS).iter().enumerate() {
            let row = font.line(&font.cut(row, width), ROW_HEIGHT, TEXT, CLEAR);
            tile.paste(&row, MARGIN, TOP + TITLE_HEIGHT + i * ROW_HEIGHT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::font;

    #[test]
    fn it_goes_on_with_the_song() {
        let font = font::small();
        let text: Vec<String> = (0..20).map(|i| format!("line {i}")).collect();
        let lyrics = Approximate::new(&text.join("\n"), 200.0, &font).unwrap();
        let rows = |position: f64| lyrics.rows(position, &font, 324, ROWS).join(",");
        assert_eq!(rows(0.0), "line 0,line 1,line 2,line 3,line 4");
        assert_eq!(rows(105.0), "line 8,line 9,line 10,line 11,line 12");
        assert_eq!(rows(200.0), "line 17,line 18,line 19");
    }

    #[test]
    fn long_lines_take_several_rows() {
        let font = font::small();
        let long = "many words ".repeat(9);
        let lyrics = Approximate::new(&format!("one\n{long}\nend"), 100.0, &font).unwrap();
        let rows = lyrics.rows(50.0, &font, 324, ROWS);
        assert!(rows.len() == ROWS && rows[0] == "one" && rows[4] == "end");
        assert_eq!(Approximate::new("\n \n", 100.0, &font), None);
        assert_eq!(Approximate::new("日本語", 100.0, &font), None);
    }
}
