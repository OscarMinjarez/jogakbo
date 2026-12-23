//! How a screen is split into tiles, and the configuration.
use crate::{draw::*, lang::fill};
use std::collections::HashMap;

/// Splits the screen into tiles, with the grid centered.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Grid { pub w: usize, pub h: usize, pub cols: usize, pub rows: usize, pub mx: usize, pub my: usize }
impl Grid {
    pub fn new(w: usize, h: usize) -> Grid {
        let n = |v: usize, t: usize| (v + GAP).saturating_sub(2 * PAD) / (t + GAP);
        let m = |v: usize, n: usize, t: usize| (v + GAP).saturating_sub(n * (t + GAP)) / 2;
        let (cols, rows) = (n(w, TW), n(h, TH));
        Grid { w, h, cols, rows, mx: m(w, cols, TW), my: m(h, rows, TH) }
    }
    pub fn cell(&self, (c, f): (usize, usize)) -> (usize, usize) { (self.mx + c * (TW + GAP), self.my + f * (TH + GAP)) }
}

/// What is known about a screen. Only the framebuffer uses stride, bits, channels and x0, y0. channels: (position, bits) of red, green and blue.
#[derive(Clone)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct Mode { pub width: usize, pub height: usize, pub stride: usize, pub bits: usize, pub channels: [(u32, u32); 3], pub x0: usize, pub y0: usize, pub mm: usize }

/// Tiles of about 22 mm if the screen reports its size; always leaving room for the music.
pub fn auto_scale(m: &Mode) -> usize {
    let smaller = m.width.min(m.height);
    let z = if m.mm > 0 { (m.width as f64 / m.mm as f64 * 22.0 / TW as f64).round_ties_even() as usize } else { smaller / 1000 };
    z.min(smaller / (2 * (PAD + TH) + GAP)).max(1)
}

/// jogakbo.conf: "name = value" lines; # starts a comment.
#[derive(Default)]
pub struct Conf(pub HashMap<String, String>);
impl Conf {
    pub fn load() -> Conf { Conf::from(&crate::local::conf_text()) }
    pub fn from(t: &str) -> Conf {
        Conf(t.lines().filter_map(|l| l.split('#').next()?.split_once('=')).map(|(k, v)| (k.trim().to_lowercase(), v.trim().to_lowercase())).collect())
    }
    pub fn get(&self, k: &str) -> Option<&str> { self.0.get(k).map(String::as_str).filter(|v| !v.is_empty()) }
    pub fn number(&self, k: &str, min: usize, max: usize) -> Option<usize> {
        let v = self.get(k).filter(|&v| v != "auto")?;
        let n = v.parse().ok().filter(|n| (min..=max).contains(n));
        if n.is_none() { eprintln!("{}", fill("jogakbo.conf: {} = {} is not valid; using auto", &[&k, &v])); }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const X: [(u32, u32); 3] = [(16, 8), (8, 8), (0, 8)];
    #[test]
    fn grid_and_scale() {
        let e = |width, height, mm| { let m = Mode { width, height, stride: 0, bits: 32, channels: X, x0: 0, y0: 0, mm }; let z = auto_scale(&m); let d = Grid::new(width / z, height / z); (z, d.cols, d.rows) };
        assert_eq!(Grid::new(1280, 800), Grid { w: 1280, h: 800, cols: 7, rows: 4, mx: 16, my: 16 });
        assert_eq!([e(720, 1280, 62), e(1080, 2340, 68), e(1920, 1080, 520), e(3840, 2160, 0), e(800, 480, 154), e(480, 320, 73), e(128, 64, 0)],
                   [(1, 3, 6), (2, 2, 5), (1, 10, 5), (2, 10, 5), (1, 4, 2), (1, 2, 1), (1, 0, 0)]);
    }
}
