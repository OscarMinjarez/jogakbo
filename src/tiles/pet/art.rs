//! Small drawings, written with a letter for each color.
use crate::graphics::{rgb, Image, Pixel};

pub fn paint(letter: u8) -> Option<Pixel> {
    Some(rgb(match letter {
        b'K' => 0x15161a, // black
        b'D' => 0x3a3d48, // dark
        b'S' => 0xb9c0cc, // silver
        b'W' => 0xf4f4ee, // white
        b'R' => 0xd8372f, // red
        b'O' => 0xf0862e, // orange
        b'Y' => 0xf6cf45, // yellow
        b'G' => 0x2f9e52, // green
        b'g' => 0x1d6b39, // dark green
        b'B' => 0x3f7fe0, // blue
        b'C' => 0x55d6e8, // cyan
        b'V' => 0x8f5be8, // violet
        b'P' => 0xf58ab8, // pink
        b'M' => 0xd6409a, // magenta
        b'N' => 0x7a4a2a, // brown
        b'T' => 0xdcb67a, // straw
        b't' => 0xb08a50, // dark straw
        _ => return None,
    }))
}

/// Its corner is at this point.
pub fn draw(image: &mut Image, x: i32, y: i32, rows: &str) {
    image.letters(x, y, rows, paint);
}

/// This point is the middle of its lower row.
pub fn stand(image: &mut Image, x: i32, y: i32, rows: &str) {
    let width = rows.lines().map(str::len).max().unwrap_or(0) as i32;
    draw(image, x - width / 2, y - rows.lines().count() as i32 + 1, rows);
}

/// A color that changes from one moment to another.
pub fn glitter(place: i32, step: i32, letters: &[u8]) -> Option<Pixel> {
    paint(letters[(place * 7 + step) as usize % letters.len()])
}
