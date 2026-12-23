//! The letters: console fonts (PSF) embedded in the program, plus Korean.
use super::{Image, Pixel};
use std::{collections::HashMap, sync::OnceLock};
use unicode_normalization::UnicodeNormalization;

/// Korean letters are squares of 16 pixels, or a multiple.
const HANGUL_SIZE: usize = 16;
const HANGUL_BYTES: usize = HANGUL_SIZE * HANGUL_SIZE / 8;

pub struct Font {
    data: &'static [u8],
    /// Bytes that each letter takes in the data.
    glyph_bytes: usize,
    height: usize,
    width: usize,
    glyphs: HashMap<char, usize>,
}

pub fn small() -> Font {
    Font::new(include_bytes!("../../fonts/ter-116b.psf"))
}

pub fn medium() -> Font {
    Font::new(include_bytes!("../../fonts/ter-124b.psf"))
}

pub fn large() -> Font {
    Font::new(include_bytes!("../../fonts/ter-132b.psf"))
}

impl Font {
    fn new(file: &'static [u8]) -> Font {
        if file.starts_with(&[0x72, 0xb5, 0x4a, 0x86]) {
            Font::from_psf2(file)
        } else {
            Font::from_psf1(file)
        }
    }

    fn from_psf1(file: &'static [u8]) -> Font {
        const HEADER: usize = 4;
        let count = if file[2] & 1 != 0 { 512 } else { 256 };
        let height = file[3] as usize;
        let end = HEADER + count * height;

        // for each letter, its characters; after 0xfffe, sequences that are not used
        let mut glyphs = HashMap::new();
        let units = file[end..].as_chunks().0.iter().map(|&bytes| u16::from_le_bytes(bytes));
        for (glyph, characters) in
            units.collect::<Vec<_>>().split(|&unit| unit == 0xffff).take(count).enumerate()
        {
            let simple = characters.iter().take_while(|&&unit| unit != 0xfffe);
            for character in simple.filter_map(|&unit| char::from_u32(unit as u32)) {
                glyphs.entry(character).or_insert(glyph);
            }
        }
        Font { data: &file[HEADER..end], glyph_bytes: height, height, width: 8, glyphs }
    }

    fn from_psf2(file: &'static [u8]) -> Font {
        let field = |i: usize| u32::from_le_bytes(file[i * 4..i * 4 + 4].try_into().unwrap()) as usize;
        let (start, count, glyph_bytes) = (field(2), field(4), field(5));
        let end = start + count * glyph_bytes;

        // the same, but in UTF-8
        let mut glyphs = HashMap::new();
        for (glyph, characters) in file[end..].split(|&byte| byte == 0xff).take(count).enumerate() {
            let simple = characters.split(|&byte| byte == 0xfe).next().unwrap();
            for character in String::from_utf8_lossy(simple).chars() {
                glyphs.entry(character).or_insert(glyph);
            }
        }
        Font { data: &file[start..end], glyph_bytes, height: field(6), width: field(7), glyphs }
    }

    pub fn has(&self, character: char) -> bool {
        self.glyphs.contains_key(&character) || hangul(character).is_some()
    }

    /// Width of the text in pixels.
    pub fn text_width(&self, text: &str) -> usize {
        text.chars().map(|character| self.character_width(character)).sum()
    }

    fn character_width(&self, character: char) -> usize {
        if hangul(character).is_some() {
            HANGUL_SIZE * self.hangul_scale()
        } else {
            self.width
        }
    }

    fn hangul_scale(&self) -> usize {
        self.height / HANGUL_SIZE
    }

    /// The text, shortened with ".." if it is wider than this many pixels.
    pub fn cut(&self, text: &str, max_width: usize) -> String {
        if self.text_width(text) <= max_width {
            return text.to_string();
        }
        let mut width = self.text_width("..");
        let fits = |character: &char| {
            width += self.character_width(*character);
            width <= max_width
        };
        let start: String = text.chars().take_while(fits).collect();
        start.trim_end().to_string() + ".."
    }

    /// Replaces what the font cannot draw with its unaccented version, or drops it.
    pub fn clean(&self, text: &str) -> String {
        let mut clean = String::new();
        for character in text.nfc() {
            if self.has(character) {
                clean.push(character);
                continue;
            }
            let length = clean.len();
            clean.extend(character.nfkd().filter(|&part| self.has(part)));
            if clean.len() == length && character.is_alphabetic() {
                clean.push('?');
            }
        }
        clean.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Whether all its letters can be drawn, even if it is without their accents.
    pub fn can_write(&self, text: &str) -> bool {
        let is_known = |character: char| self.has(character) || character.nfkd().any(|part| self.has(part));
        text.nfc().filter(|character| character.is_alphabetic()).all(is_known)
    }

    /// The whole text in one line, as wide as it needs.
    pub fn line(&self, text: &str, height: usize, color: Pixel, background: Pixel) -> Image {
        let mut image = Image::new(self.text_width(text), height, background);
        let mut x = 0;
        for character in text.chars() {
            if let Some(glyph) = hangul(character) {
                let scale = self.hangul_scale();
                let y = (height - HANGUL_SIZE * scale) / 2;
                draw_glyph(&mut image, glyph, (HANGUL_SIZE, HANGUL_SIZE), scale, (x, y), color);
            } else {
                let index = self.glyphs.get(&character).copied().unwrap_or(0);
                let glyph = &self.data[index * self.glyph_bytes..][..self.glyph_bytes];
                let y = (height - self.height) / 2;
                draw_glyph(&mut image, glyph, (self.width, self.height), 1, (x, y), color);
            }
            x += self.character_width(character);
        }
        image
    }

    pub fn centered(
        &self,
        text: &str,
        width: usize,
        height: usize,
        color: Pixel,
        background: Pixel,
    ) -> Image {
        let line = self.line(text, height, color, background);
        let mut image = Image::new(width, height, background);
        image.paste(&line, width.saturating_sub(line.width) / 2, 0);
        image
    }
}

/// Each bit is a pixel; the rows start on whole bytes.
fn draw_glyph(
    image: &mut Image,
    glyph: &[u8],
    (width, height): (usize, usize),
    scale: usize,
    (left, top): (usize, usize),
    color: Pixel,
) {
    let row_bytes = width.div_ceil(8);
    for y in 0..height * scale {
        for x in 0..width * scale {
            let (column, row) = (x / scale, y / scale);
            if glyph[row * row_bytes + column / 8] >> (7 - column % 8) & 1 == 1 {
                image.pixels[(top + y) * image.width + left + x] = color;
            }
        }
    }
}

/// Korean letters of GNU Unifont, inflated the first time they are needed (see fonts/hangul.py).
fn hangul(character: char) -> Option<&'static [u8]> {
    static DATA: OnceLock<Vec<u8>> = OnceLock::new();
    const SYLLABLES: usize = 11172;
    let index = match character {
        '\u{ac00}'..='\u{d7a3}' => character as usize - 0xac00,
        '\u{3131}'..='\u{318e}' => character as usize - 0x3131 + SYLLABLES,
        _ => return None,
    };
    let data = DATA.get_or_init(|| {
        let compressed = include_bytes!("../../fonts/hangul.z");
        miniz_oxide::inflate::decompress_to_vec_zlib(compressed).unwrap_or_default()
    });
    data.get(index * HANGUL_BYTES..(index + 1) * HANGUL_BYTES)
}
