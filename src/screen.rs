//! Framebuffer of any size, rotation, scale and color format.
use crate::{draw::*, lang::{fill, tr}};
use std::{collections::HashMap, fs::{self, File, OpenOptions}, io, os::{fd::AsRawFd, unix::fs::FileExt}, path::Path};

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

/// What is known about a screen. channels: (position, bits) of red, green and blue.
#[derive(Clone)]
pub struct Mode { pub width: usize, pub height: usize, pub stride: usize, pub bits: usize, pub channels: [(u32, u32); 3], pub x0: usize, pub y0: usize, pub mm: usize }

/// rotation is that of the Linux console: 0 normal, 1 right, 2 upside down, 3 left.
pub struct Screen { out: File, m: Mode, rotation: usize, z: usize, pub w: usize, pub h: usize, x0: usize, y0: usize, pub text: String }

/// Tiles of about 22 mm if the screen reports its size; always leaving room for the music.
pub fn auto_scale(m: &Mode) -> usize {
    let smaller = m.width.min(m.height);
    let z = if m.mm > 0 { (m.width as f64 / m.mm as f64 * 22.0 / TW as f64).round_ties_even() as usize } else { smaller / 1000 };
    z.min(smaller / (2 * (PAD + TH) + GAP)).max(1)
}

impl Screen {
    pub fn new(out: File, m: Mode, rotation: usize, z: usize) -> Result<Screen, String> {
        if !(2..=4).contains(&m.bits.div_ceil(8)) || m.channels.iter().any(|&(p, n)| n == 0 || n > 8 || p + n > m.bits as u32) {
            return Err(fill("Unsupported color format: {} bits {}", &[&m.bits, &format!("{:?}", m.channels)]));
        }
        let (lw, lh) = if rotation % 2 == 1 { (m.height, m.width) } else { (m.width, m.height) };
        let (w, h) = (lw / z, lh / z);
        let (pw, ph) = if rotation % 2 == 1 { (h, w) } else { (w, h) };
        let (x0, y0) = (m.x0 + (m.width - pw * z) / 2, m.y0 + (m.height - ph * z) / 2);
        Ok(Screen { out, m, rotation, z, w, h, x0, y0, text: String::new() })
    }
    fn color(&self, c: Px) -> [u8; 4] {
        let v = [16, 8, 0].iter().zip(&self.m.channels).fold(0, |v, (&s, &(p, n))| v | ((c >> s & 255) >> (8 - n)) << p);
        v.to_le_bytes()
    }
    /// Sends a rectangle of the canvas to the screen.
    pub fn put(&self, l: &Img, x: usize, y: usize, w: usize, h: usize) -> io::Result<()> {
        let (z, b) = (self.z, self.m.bits.div_ceil(8));
        let (px, py, wide, tall) = match self.rotation { 0 => (x, y, w, h), 1 => (self.h - y - h, x, h, w), 2 => (self.w - x - w, self.h - y - h, w, h), _ => (y, self.w - x - w, h, w) };
        let mut row = vec![0u8; wide * z * b];
        for j in 0..tall {
            let (start, step) = match self.rotation { // first canvas pixel of this row, and how far to advance
                0 => ((y + j) * l.w + x, 1),
                1 => ((y + h - 1) * l.w + x + j, -(l.w as isize)),
                2 => ((y + h - 1 - j) * l.w + x + w - 1, -1),
                _ => (y * l.w + x + w - 1 - j, l.w as isize),
            };
            for (i, d) in row.chunks_exact_mut(z * b).enumerate() {
                let c = self.color(l.px[start.wrapping_add_signed(step * i as isize)]);
                for p in d.chunks_exact_mut(b) { p.copy_from_slice(&c[..b]); }
            }
            for k in 0..z { self.out.write_all_at(&row, ((self.y0 + (py + j) * z + k) * self.m.stride + (self.x0 + px * z) * b) as u64)?; }
        }
        Ok(())
    }
    /// Opens the configured screen and finds out what it is like.
    pub fn open(c: &Conf) -> Result<Screen, String> {
        let path = match c.get("screen") { None | Some("auto") => "/dev/fb0", Some(r) => r };
        let e = |e: io::Error| fill("Cannot use {}: {}", &[&path, &e]);
        let f = OpenOptions::new().read(true).write(true).open(path).map_err(e)?;
        let mut v = [0u32; 40];
        if unsafe { libc::ioctl(f.as_raw_fd(), 0x4600 as _, v.as_mut_ptr()) } != 0 { return Err(e(io::Error::last_os_error())); } // FBIOGET_VSCREENINFO
        let name = fs::canonicalize(path).map_err(e)?;
        let stride = read_number(format!("/sys/class/graphics/{}/stride", name.file_name().unwrap().to_string_lossy())).ok_or(tr("Unknown row length of the screen"))?;
        let m = Mode { width: v[0] as usize, height: v[1] as usize, x0: v[4] as usize, y0: v[5] as usize, bits: v[6] as usize, stride,
            channels: [(v[8], v[9]), (v[11], v[12]), (v[14], v[15])], mm: if (21..5000).contains(&v[23]) { v[23] as usize } else { 0 } };
        // unless configured, the rotation of the text console
        let rotation = c.number("rotation", 0, 3).or_else(|| read_number("/sys/class/graphics/fbcon/rotate")).unwrap_or(0) % 4;
        let z = c.number("scale", 1, 8).unwrap_or_else(|| auto_scale(&m));
        let mm = if m.mm > 0 { fill("{} mm wide", &[&m.mm]) } else { tr("unknown physical size").into() };
        let text = fill("{}: {}x{}, {} bits, {}, rotation {}, scale {}", &[&path, &m.width, &m.height, &m.bits, &mm, &rotation, &z]);
        let mut p = Screen::new(f, m, rotation, z)?; p.text = text; Ok(p)
    }
}

fn read_number(p: impl AsRef<Path>) -> Option<usize> { fs::read_to_string(p).ok()?.trim().parse().ok() }

/// /etc/dock.conf: "name = value" lines; # starts a comment.
#[derive(Default)]
pub struct Conf(pub HashMap<String, String>);
impl Conf {
    pub fn load() -> Conf { Conf::from(&fs::read_to_string("/etc/dock.conf").unwrap_or_default()) }
    pub fn from(t: &str) -> Conf {
        Conf(t.lines().filter_map(|l| l.split('#').next()?.split_once('=')).map(|(k, v)| (k.trim().to_lowercase(), v.trim().to_lowercase())).collect())
    }
    pub fn get(&self, k: &str) -> Option<&str> { self.0.get(k).map(String::as_str).filter(|v| !v.is_empty()) }
    pub fn number(&self, k: &str, min: usize, max: usize) -> Option<usize> {
        let v = self.get(k).filter(|&v| v != "auto")?;
        let n = v.parse().ok().filter(|n| (min..=max).contains(n));
        if n.is_none() { eprintln!("{}", fill("dock.conf: {} = {} is not valid; using auto", &[&k, &v])); }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;
    const X: [(u32, u32); 3] = [(16, 8), (8, 8), (0, 8)];
    const B: [(u32, u32); 3] = [(0, 8), (8, 8), (16, 8)];
    const C: [(u32, u32); 3] = [(11, 5), (5, 6), (0, 5)];
    /// Every screen point must be the matching one of the canvas, and nothing may spill over.
    #[test]
    fn rotations_scales_and_colors() {
        for (n, (wide, tall, bits, chan)) in [(97, 61, 32, X), (80, 128, 32, B), (64, 41, 16, C), (50, 33, 24, X), (40, 30, 32, [(20, 8), (10, 8), (0, 8)])].into_iter().enumerate() {
            for rotation in 0..4 { for z in 1..4 {
                let path = std::env::temp_dir().join(format!("dock-test-{}-{n}-{rotation}-{z}", std::process::id()));
                let f = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).unwrap();
                fs::remove_file(&path).unwrap();
                let b = bits / 8; let stride = wide * b + 12; let y0 = 2; f.set_len((stride * (tall + 2 * y0)) as u64).unwrap();
                let p = Screen::new(f.try_clone().unwrap(), Mode { width: wide, height: tall, stride, bits, channels: chan, x0: 0, y0, mm: 0 }, rotation, z).unwrap();
                let mut l = Img::new(p.w, p.h, 0);
                for (i, c) in l.px.iter_mut().enumerate() { *c = rgb((i as u32).wrapping_mul(2654435761) >> 8); }
                p.put(&l, 0, 0, p.w, p.h).unwrap();
                for (i, c) in l.px.iter_mut().enumerate() { if (3..9).contains(&(i % p.w)) && (2..7).contains(&(i / p.w)) { *c = !*c | 0xff000000; } }
                p.put(&l, 3, 2, 6, 5).unwrap();       // a single tile
                assert_eq!(f.metadata().unwrap().size(), (stride * (tall + 2 * y0)) as u64);
                let mut d = vec![0; stride * (tall + 2 * y0)]; f.read_exact_at(&mut d, 0).unwrap();
                let (pw, ph) = if rotation % 2 == 1 { (p.h, p.w) } else { (p.w, p.h) };
                for y in 0..tall + 2 * y0 { for x in 0..stride / b {
                    let mut v = [0; 4]; v[..b].copy_from_slice(&d[y * stride + x * b..][..b]); let v = u32::from_le_bytes(v);
                    let (sx, sy) = ((wide - pw * z) / 2, y0 + (tall - ph * z) / 2);
                    let inside = x >= sx && y >= sy && (x - sx) / z < pw && (y - sy) / z < ph;
                    let e = if !inside { 0 } else {
                        let (a, b) = ((x - sx) / z, (y - sy) / z);
                        let (cx, cy) = [(a, b), (b, p.h.wrapping_sub(1 + a)), (p.w.wrapping_sub(1 + a), p.h.wrapping_sub(1 + b)), (p.w.wrapping_sub(1 + b), a)][rotation];
                        let c = l.px[cy * p.w + cx]; let q = |s: u32, i: usize| ((c >> s & 255) >> (8 - chan[i].1)) << chan[i].0;
                        q(16, 0) | q(8, 1) | q(0, 2)
                    };
                    assert_eq!(v, e, "screen {n} rotation {rotation} scale {z} at {x},{y}");
                } }
            } }
        }
    }
    #[test]
    fn grid_and_scale() {
        let e = |width, height, mm| { let m = Mode { width, height, stride: 0, bits: 32, channels: X, x0: 0, y0: 0, mm }; let z = auto_scale(&m); let d = Grid::new(width / z, height / z); (z, d.cols, d.rows) };
        assert_eq!(Grid::new(1280, 800), Grid { w: 1280, h: 800, cols: 7, rows: 4, mx: 16, my: 16 });
        assert_eq!([e(720, 1280, 62), e(1080, 2340, 68), e(1920, 1080, 520), e(3840, 2160, 0), e(800, 480, 154), e(480, 320, 73), e(128, 64, 0)],
                   [(1, 3, 6), (2, 2, 5), (1, 10, 5), (2, 10, 5), (1, 4, 2), (1, 2, 1), (1, 0, 0)]);
    }
}
