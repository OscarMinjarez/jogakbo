//! The dock on the whole screen of a Linux device, without a desktop: draws on the framebuffer.
use crate::{dock::*, draw::*, lang::{fill, tr}, screen::*, tiles::seconds, PUB, RUN};
use std::{fs::{self, File, OpenOptions}, io, os::{fd::AsRawFd, unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt}}, path::Path,
    sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant, SystemTime}};

/// rotation is that of the Linux console: 0 normal, 1 right, 2 upside down, 3 left.
pub struct Screen { out: File, m: Mode, rotation: usize, z: usize, pub w: usize, pub h: usize, x0: usize, y0: usize, pub text: String }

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

static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn stop(_: libc::c_int) { STOP.store(true, Ordering::Relaxed); }

/// Virtual console in graphics mode; dropping it restores the previous one.
struct Console { tty: File, vt: i32, previous: i32 }
impl Console {
    fn request(&self, what: u32, v: i32) { unsafe { libc::ioctl(self.tty.as_raw_fd(), what as _, v); } }
    fn open(vt: i32) -> Result<Console, String> {
        let path = format!("/dev/tty{vt}");
        let tty = OpenOptions::new().read(true).write(true).custom_flags(libc::O_NOCTTY).open(&path).map_err(|e| fill("Cannot open {}: {}", &[&path, &e]))?;
        let mut e = [0u16; 3]; unsafe { libc::ioctl(tty.as_raw_fd(), 0x5603 as _, e.as_mut_ptr()); } // VT_GETSTATE
        let c = Console { tty, vt, previous: if e[0] == 0 || e[0] as i32 == vt { 1 } else { e[0] as i32 } };
        c.request(0x5606, vt); c.request(0x5607, vt); c.request(0x4B3A, 1); // VT_ACTIVATE, VT_WAITACTIVE, KDSETMODE graphics
        Ok(c)
    }
}
impl Drop for Console {
    fn drop(&mut self) { self.request(0x4B3A, 0); if self.vt != self.previous { self.request(0x5606, self.previous); } }
}

/// The screen, plus a copy of the canvas for whoever watches from a terminal.
struct Panel { scr: Screen, copy: File, copied: bool }
impl Output for Panel {
    fn rect(&mut self, l: &Img, x: usize, y: usize, w: usize, h: usize) -> io::Result<()> {
        for o in (y..y + h).map(|j| j * l.w + x) { self.copy.write_all_at(&bytes(&l.px[o..o + w]), o as u64 * 4)?; }
        self.scr.put(l, x, y, w, h)
    }
    fn refresh(&mut self, l: &Img) -> io::Result<()> {
        if !self.copied { self.copy.write_all_at(&bytes(&l.px), 0)?; self.copied = true; }
        self.scr.put(l, 0, 0, l.w, l.h)
    }
}

pub fn service() -> Result<(), String> {
    let c = Conf::load(); let scr = Screen::open(&c)?; eprintln!("{}", scr.text);
    for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] { unsafe { libc::signal(s, stop as extern "C" fn(libc::c_int) as libc::sighandler_t); } }
    let e = |e: io::Error| format!("{PUB}: {e}");
    fs::DirBuilder::new().recursive(true).mode(0o755).create(PUB).map_err(e)?;
    let path = format!("{PUB}/canvas"); let _ = fs::remove_file(&path); // the mirror may still have the old one open
    fs::write(format!("{PUB}/size"), format!("{} {}\n", scr.w, scr.h)).map_err(e)?;
    let copy = OpenOptions::new().write(true).create_new(true).mode(0o644).open(&path).map_err(e)?;
    copy.set_len((scr.w * scr.h * 4) as u64).map_err(e)?;
    let _console = Console::open(c.number("tty", 1, 63).unwrap_or(7) as i32)?;
    let mut d = Dock::new(Path::new(RUN), scr.w, scr.h, Some(Box::new(Panel { scr, copy, copied: false })), &c);
    while !STOP.load(Ordering::Relaxed) {
        let t = Instant::now();
        d.step(seconds(SystemTime::now())).map_err(|e| fill("Cannot draw: {}", &[&e]))?;
        std::thread::sleep(Duration::from_millis(200).saturating_sub(t.elapsed()).max(Duration::from_millis(20)));
    }
    Ok(())
}

pub fn info() -> Result<(), String> {
    let c = Conf::load(); let p = Screen::open(&c)?; println!("{}", p.text); print_layout(&c, &Grid::new(p.w, p.h)); Ok(())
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
                let path = std::env::temp_dir().join(format!("jogakbo-test-{}-{n}-{rotation}-{z}", std::process::id()));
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
}
