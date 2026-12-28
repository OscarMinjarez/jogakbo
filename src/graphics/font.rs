//! The letters: console fonts (PSF) embedded in the program, plus Korean, for the pixel themes, and
//! any TrueType font for the smooth ones.
use super::palette::{blend, Pixel, CLEAR};
use super::{theme, Image};
use ab_glyph::{Font as _, FontArc, FontVec, Glyph, PxScale, ScaleFont};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::{collections::HashMap, sync::OnceLock};
use unicode_normalization::UnicodeNormalization;

/// Korean letters are squares of 16 pixels, or a multiple.
const HANGUL_SIZE: usize = 16;
const HANGUL_BYTES: usize = HANGUL_SIZE * HANGUL_SIZE / 8;

/// Bytes that a font can have.
const MAX_FILE: u64 = 32 << 20;
/// Height of the letters of the three sizes: in the pixel fonts, and of the smooth ones.
const SIZES: [(&[u8], f32); 3] = [
    (include_bytes!("../../fonts/ter-116b.psf"), 15.0),
    (include_bytes!("../../fonts/ter-124b.psf"), 21.0),
    (include_bytes!("../../fonts/ter-132b.psf"), 28.0),
];
/// The largest letters, compared with those of a pixel font, and the size of the smooth ones.
const MAX_SCALE: usize = 5;
const MAX_SIZE: f32 = 160.0;

/// Letters of one size.
pub struct Font {
    pixel: Rc<PixelFont>,
    /// What it does not have is drawn with the other one.
    smooth: Option<SmoothFont>,
}

struct SmoothFont {
    font: FontArc,
    scale: PxScale,
    /// Height of the capital letters.
    capital: f32,
    /// How each letter looks: it is drawn many times.
    ready: RefCell<HashMap<char, Rc<Mask>>>,
}

/// How much of each pixel a letter covers, from 0 to 255. x and y: from where it is written.
struct Mask {
    x: i32,
    y: i32,
    width: usize,
    opacity: Vec<u8>,
}

struct PixelFont {
    data: &'static [u8],
    /// Bytes that each letter takes in the data.
    glyph_bytes: usize,
    height: usize,
    width: usize,
    glyphs: HashMap<char, usize>,
}

/// Those of the theme in use.
pub fn small() -> Rc<Font> {
    theme().fonts[0].clone()
}

pub fn medium() -> Rc<Font> {
    theme().fonts[1].clone()
}

pub fn large() -> Rc<Font> {
    theme().fonts[2].clone()
}

/// The three sizes of a theme. file: a font of the person, which also makes the letters smooth.
pub fn family(is_smooth: bool, file: Option<&Path>) -> [Rc<Font>; 3] {
    thread_local! {
        static PIXEL: [Rc<PixelFont>; 3] = SIZES.map(|(file, _)| Rc::new(PixelFont::new(file)));
    }
    let own = || FontArc::try_from_slice(include_bytes!("../../fonts/inter.ttf")).ok();
    let font = file.and_then(read_font).or_else(|| own().filter(|_| is_smooth));
    let pixel = PIXEL.with(|fonts| fonts.each_ref().map(Rc::clone));
    let mut sizes = SIZES.iter().map(|(_, size)| *size);
    pixel.map(|pixel| {
        let size = sizes.next().unwrap_or_default();
        Rc::new(Font { pixel, smooth: font.clone().map(|font| SmoothFont::new(font, size)) })
    })
}

fn read_font(path: &Path) -> Option<FontArc> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_FILE {
        return None;
    }
    // in a collection, the first one
    let font = FontVec::try_from_vec_and_index(std::fs::read(path).ok()?, 0).ok()?;
    Some(FontArc::new(font))
}

/// A short text, as large as it fits.
pub fn big(text: &str, width: usize, height: usize, color: Pixel) -> Image {
    let small = small();
    if let Some(smooth) = &small.smooth {
        let (letters, capital) = (smooth.text_width(text).max(1.0), smooth.capital.max(1.0));
        // from the size that is already known
        let times = (width as f32 / letters).min(height as f32 * 0.8 / capital);
        let size = (smooth.scale.y * times).min(MAX_SIZE);
        if size >= smooth.scale.y && smooth.has_all(text) {
            let large = SmoothFont { scale: PxScale::from(size), ..smooth.with_capital(size) };
            let font = Font { pixel: small.pixel.clone(), smooth: Some(large) };
            return font.line(text, height, color, CLEAR);
        }
    }
    let sizes = [large(), medium(), small.clone()].map(|font| {
        let letter = font.pixel.height;
        let scale = (width / font.text_width(text).max(1)).min(height / letter).min(MAX_SCALE);
        (font, letter, scale)
    });
    let largest = sizes.into_iter().max_by_key(|(_, letter, scale)| letter * scale);
    match largest {
        Some((font, letter, scale)) if scale > 0 => font.line(text, letter, color, CLEAR).enlarge(scale),
        _ => small.line(&small.cut(text, width), small.pixel.height, color, CLEAR),
    }
}

impl SmoothFont {
    /// size: that of the letters as it is usually said, in pixels.
    fn new(font: FontArc, size: f32) -> SmoothFont {
        let units = font.units_per_em().unwrap_or(1000.0);
        let scale = PxScale::from(size * font.height_unscaled() / units);
        SmoothFont { font, scale, capital: 0.0, ready: RefCell::default() }.with_capital(scale.y)
    }

    /// The same letters in another size.
    fn with_capital(&self, scale: f32) -> SmoothFont {
        let scale = PxScale::from(scale);
        let glyph = self.font.glyph_id('H').with_scale(scale);
        let capital =
            self.font.outline_glyph(glyph).map_or(scale.y * 0.6, |outline| -outline.px_bounds().min.y);
        SmoothFont { font: self.font.clone(), scale, capital, ready: RefCell::default() }
    }

    fn has(&self, character: char) -> bool {
        self.font.glyph_id(character).0 != 0
    }

    fn has_all(&self, text: &str) -> bool {
        text.chars().all(|character| self.has(character))
    }

    /// The numbers take the same as a 0, so that they do not dance when they change.
    fn width(&self, character: char) -> f32 {
        let like = if character.is_ascii_digit() { '0' } else { character };
        let font = self.font.as_scaled(self.scale);
        font.h_advance(font.glyph_id(like))
    }

    fn text_width(&self, text: &str) -> f32 {
        text.chars().map(|character| self.width(character)).sum()
    }

    fn mask(&self, character: char) -> Rc<Mask> {
        if let Some(mask) = self.ready.borrow().get(&character) {
            return mask.clone();
        }
        let mut mask = Mask { x: 0, y: 0, width: 1, opacity: vec![] };
        let glyph: Glyph = self.font.glyph_id(character).with_scale(self.scale);
        let extra = if character.is_ascii_digit() {
            let font = self.font.as_scaled(self.scale);
            (self.width(character) - font.h_advance(glyph.id)) / 2.0
        } else {
            0.0
        };
        if let Some(outline) = self.font.outline_glyph(glyph) {
            let bounds = outline.px_bounds();
            let (width, height) = (bounds.width() as usize, bounds.height() as usize);
            mask = Mask {
                x: (bounds.min.x + extra).round() as i32,
                y: bounds.min.y as i32,
                width: width.max(1),
                opacity: vec![0; width.max(1) * height],
            };
            outline.draw(|x, y, covered| {
                if let Some(opacity) = mask.opacity.get_mut(y as usize * mask.width + x as usize) {
                    *opacity = (covered.clamp(0.0, 1.0) * 255.0) as u8;
                }
            });
        }
        let mask = Rc::new(mask);
        self.ready.borrow_mut().insert(character, mask.clone());
        mask
    }

    fn draw(&self, image: &mut Image, character: char, x: f32, color: Pixel) {
        let mask = self.mask(character);
        let base = ((image.height as f32 + self.capital) / 2.0).round() as i32;
        let left = x.round() as i32 + mask.x;
        for (row, line) in mask.opacity.chunks(mask.width).enumerate() {
            let y = base + mask.y + row as i32;
            if !(0..image.height as i32).contains(&y) {
                continue;
            }
            for (column, &opacity) in line.iter().enumerate().filter(|(_, opacity)| **opacity > 0) {
                let x = left + column as i32;
                if (0..image.width as i32).contains(&x) {
                    let pixel = &mut image.pixels[y as usize * image.width + x as usize];
                    *pixel = match opacity {
                        255 => color,
                        _ if *pixel == CLEAR => color & 0xff_ffff | u32::from(opacity) << 24,
                        _ => blend(*pixel, color, opacity.into()),
                    };
                }
            }
        }
    }
}

impl PixelFont {
    fn new(file: &'static [u8]) -> PixelFont {
        if file.starts_with(&[0x72, 0xb5, 0x4a, 0x86]) {
            PixelFont::from_psf2(file)
        } else {
            PixelFont::from_psf1(file)
        }
    }

    fn from_psf1(file: &'static [u8]) -> PixelFont {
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
        PixelFont { data: &file[HEADER..end], glyph_bytes: height, height, width: 8, glyphs }
    }

    fn from_psf2(file: &'static [u8]) -> PixelFont {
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
        PixelFont { data: &file[start..end], glyph_bytes, height: field(6), width: field(7), glyphs }
    }

    fn has(&self, character: char) -> bool {
        self.glyphs.contains_key(&character) || hangul(character).is_some()
    }

    fn width(&self, character: char) -> usize {
        if hangul(character).is_some() {
            HANGUL_SIZE * self.hangul_scale()
        } else {
            self.width
        }
    }

    fn hangul_scale(&self) -> usize {
        self.height / HANGUL_SIZE
    }

    fn draw(&self, image: &mut Image, character: char, x: usize, color: Pixel) {
        let height = image.height;
        let top = |letter: usize| height.saturating_sub(letter) / 2;
        if let Some(glyph) = hangul(character) {
            let scale = self.hangul_scale();
            draw_glyph(image, glyph, (HANGUL_SIZE, HANGUL_SIZE), scale, (x, top(HANGUL_SIZE * scale)), color);
        } else {
            let index = self.glyphs.get(&character).copied().unwrap_or(0);
            let glyph = &self.data[index * self.glyph_bytes..][..self.glyph_bytes];
            draw_glyph(image, glyph, (self.width, self.height), 1, (x, top(self.height)), color);
        }
    }
}

impl Font {
    /// Whether its letters are made of squares.
    pub fn is_pixel(&self) -> bool {
        self.smooth.is_none()
    }

    pub fn has(&self, character: char) -> bool {
        self.smooth_for(character).is_some() || self.pixel.has(character)
    }

    fn smooth_for(&self, character: char) -> Option<&SmoothFont> {
        self.smooth.as_ref().filter(|smooth| smooth.has(character))
    }

    /// Width of the text in pixels.
    pub fn text_width(&self, text: &str) -> usize {
        text.chars().map(|character| self.character_width(character)).sum::<f32>().ceil() as usize
    }

    fn character_width(&self, character: char) -> f32 {
        match self.smooth_for(character) {
            Some(smooth) => smooth.width(character),
            None => self.pixel.width(character) as f32,
        }
    }

    /// The text, shortened with ".." if it is wider than this many pixels.
    pub fn cut(&self, text: &str, max_width: usize) -> String {
        if self.text_width(text) <= max_width {
            return text.to_string();
        }
        let mut width = self.text_width("..") as f32;
        let fits = |character: &char| {
            width += self.character_width(*character);
            width <= max_width as f32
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
        let mut x = 0.0;
        for character in text.chars() {
            match self.smooth_for(character) {
                Some(smooth) => smooth.draw(&mut image, character, x, color),
                None => self.pixel.draw(&mut image, character, x as usize, color),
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
            let is_inside = top + y < image.height && left + x < image.width;
            if is_inside && glyph[row * row_bytes + column / 8] >> (7 - column % 8) & 1 == 1 {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{BLACK, WHITE};

    #[test]
    fn smooth_letters() {
        let [small, _, large] = family(true, None);
        assert!(small.has('ñ') && small.has('한'));
        assert_eq!(small.text_width("11:11"), small.text_width("88:88"));
        assert!(large.text_width("Hello") > small.text_width("Hello"));
        for (font, height) in [(&small, 21), (&large, 34)] {
            let line = font.line("Ágjpq|", height, WHITE, BLACK);
            let is_soft = |pixel: &&Pixel| !matches!(**pixel, WHITE | BLACK);
            assert!(line.pixels.contains(&WHITE) && line.pixels.iter().any(|pixel| is_soft(&pixel)));
        }
        assert!(small.text_width(&small.cut("a rather long text", 60)) <= 60);
        assert!(read_font(Path::new("/nonexistent.ttf")).is_none());
    }
}
