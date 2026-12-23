//! Console fonts (PSF2) embedded in the program.
use crate::draw::{Img, Px};
use std::{collections::HashMap, sync::OnceLock};
use unicode_normalization::UnicodeNormalization;

/// Korean glyphs of GNU Unifont, 16x16, inflated the first time they are needed (see fonts/hangul.py).
fn hangul(c: char) -> Option<&'static [u8]> {
    static DATA: OnceLock<Vec<u8>> = OnceLock::new();
    let i = match c { '\u{ac00}'..='\u{d7a3}' => c as usize - 0xac00, '\u{3131}'..='\u{318e}' => c as usize - 0x3131 + 11172, _ => return None };
    DATA.get_or_init(|| miniz_oxide::inflate::decompress_to_vec_zlib(include_bytes!("../fonts/hangul.z")).unwrap_or_default()).get(i * 32..i * 32 + 32)
}

pub struct Font { data: &'static [u8], size: usize, pub h: usize, pub w: usize, glyphs: HashMap<char, usize> }

pub fn small() -> Font { Font::new(include_bytes!("../fonts/ter-116b.psf")) }
pub fn medium() -> Font { Font::new(include_bytes!("../fonts/ter-124b.psf")) }
pub fn large() -> Font { Font::new(include_bytes!("../fonts/ter-132b.psf")) }

impl Font {
    fn new(d: &'static [u8]) -> Font {
        let mut glyphs = HashMap::new();
        let mut add = |c: char, n: usize| { glyphs.entry(c).or_insert(n); };
        let (start, num, size, h, w);
        if d[..4] == [0x72, 0xb5, 0x4a, 0x86] {
            let v = |i: usize| u32::from_le_bytes(d[i * 4..i * 4 + 4].try_into().unwrap()) as usize;
            (start, num, size, h, w) = (v(2), v(4), v(5), v(6), v(7));
            for (n, e) in d[start + num * size..].split(|&b| b == 0xff).take(num).enumerate() {
                for c in String::from_utf8_lossy(e.split(|&b| b == 0xfe).next().unwrap()).chars() { add(c, n); }
            }
        } else {
            (start, num, size, h, w) = (4, if d[2] & 1 != 0 { 512 } else { 256 }, d[3] as usize, d[3] as usize, 8);
            let (mut n, mut simple) = (0, true);
            for u in d[start + num * size..].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])) {
                match u {
                    0xffff => { n += 1; simple = true; if n == num { break; } }
                    0xfffe => simple = false,
                    _ => if let (true, Some(c)) = (simple, char::from_u32(u as u32)) { add(c, n); },
                }
            }
        }
        Font { data: &d[start..start + num * size], size, h, w, glyphs }
    }
    pub fn has(&self, c: char) -> bool { self.glyphs.contains_key(&c) || hangul(c).is_some() }
    fn cell(&self, c: char) -> usize { if hangul(c).is_some() { 16 * (self.h / 16) } else { self.w } }
    /// Width of the text in pixels.
    pub fn width(&self, t: &str) -> usize { t.chars().map(|c| self.cell(c)).sum() }
    /// The text, shortened with ".." if it is wider than max pixels.
    pub fn cut(&self, t: &str, max: usize) -> String {
        if self.width(t) <= max { return t.to_string(); }
        let mut n = 2 * self.w;
        let r: String = t.chars().take_while(|&c| { n += self.cell(c); n <= max }).collect();
        r.trim_end().to_string() + ".."
    }
    /// Replaces what the font cannot draw with its unaccented version, or drops it.
    pub fn clean(&self, t: &str) -> String {
        let mut r = String::new();
        for c in t.nfc() {
            if self.has(c) { r.push(c); continue; }
            let before = r.len();
            r.extend(c.nfkd().filter(|&c| self.has(c)));
            if r.len() == before && c.is_alphabetic() { r.push('?'); }
        }
        r.split_whitespace().collect::<Vec<_>>().join(" ")
    }
    /// Full text on one line, vertically centered.
    pub fn strip(&self, t: &str, height: usize, color: Px, background: Px) -> Img {
        let mut l = Img::new(self.width(t), height, background);
        let (stride, y0) = (self.w.div_ceil(8), (height - self.h) / 2);
        let mut x0 = 0;
        for c in t.chars() {
            let at = x0; x0 += self.cell(c);
            if let Some(g) = hangul(c) {
                let z = self.h / 16; let y0 = (height - 16 * z) / 2;
                for y in 0..16 * z { for x in 0..16 * z { if g[y / z * 2 + x / z / 8] >> (7 - x / z % 8) & 1 == 1 { l.px[(y0 + y) * l.w + at + x] = color; } } }
                continue;
            }
            let g = &self.data[self.glyphs.get(&c).copied().unwrap_or(0) * self.size..][..self.size];
            for y in 0..self.h { for x in 0..self.w {
                if g[y * stride + x / 8] >> (7 - x % 8) & 1 == 1 { l.px[(y0 + y) * l.w + at + x] = color; }
            } }
        }
        l
    }
    pub fn centered(&self, t: &str, width: usize, height: usize, color: Px, background: Px) -> Img {
        let strip = self.strip(t, height, color, background);
        let mut l = Img::new(width, height, background);
        l.paste(&strip, width.saturating_sub(strip.w) / 2, 0);
        l
    }
}
