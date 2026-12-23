//! Composes the tiles and sends them to the screen.
use crate::{tiles::*, draw::*, font::{self, Font}, lang::{self, fill, tr}, screen::*, PUB, RUN};
use std::{collections::HashSet, fs::{self, File, OpenOptions}, io, os::{fd::AsRawFd, unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt}}, path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant, SystemTime}};

const N: usize = 6;
const TILES: [(&str, usize, usize); N] = [("music", 2, 2), ("claude", 1, 1), ("weather", 1, 1), ("messages", 1, 1), ("pc", 1, 1), ("pet", 2, 1)]; // name, columns and rows
type Cells = [Option<(usize, usize)>; N];

/// Cell of each tile: the configured one, or the first free one where it fits.
fn layout(c: &Conf, m: &Grid) -> Cells {
    let mut taken = HashSet::new();
    let mut out: Cells = [None; N];
    let mut fits = |k: usize, x: usize, y: usize, out: &mut Cells| {
        let (_, n, a) = TILES[k];
        let z: Vec<_> = (0..n * a).map(|i| (x + i % n, y + i / n)).collect();
        if x + n > m.cols || y + a > m.rows || z.iter().any(|p| taken.contains(p)) { return false; }
        taken.extend(z); out[k] = Some((x, y)); true
    };
    let mut auto = vec![];
    for (k, (name, ..)) in TILES.iter().enumerate() {
        let v = c.get(name).unwrap_or("auto");
        if v == "no" { continue; }
        let p = v.split_once(',').and_then(|(a, b)| Some((a.trim().parse::<usize>().ok()?.checked_sub(1)?, b.trim().parse::<usize>().ok()?.checked_sub(1)?)));
        if p.is_some_and(|(x, y)| x < m.cols && y < m.rows && fits(k, x, y, &mut out)) { continue; }
        if v != "auto" { eprintln!("{}", fill("dock.conf: {} = {} does not fit in {}x{}; using auto", &[name, &v, &m.cols, &m.rows])); }
        auto.push(k);
    }
    for k in auto { // music at the top left with the pet beside it; the rest go down the right side
        let mut l: Vec<_> = (0..m.cols).flat_map(|x| (0..m.rows).map(move |y| (x, y))).collect();
        if k != 0 {
            if k == 5 || out[0].is_some() && m.cols <= 2 { l.sort_by_key(|&(x, y)| (y, x)); } else { l.sort_by_key(|&(x, y)| (m.cols - x, y)); }
        }
        let _ = l.into_iter().any(|(x, y)| fits(k, x, y, &mut out));
    }
    out
}

struct Dock { run: PathBuf, scr: Option<Screen>, copy: Option<File>, m: Grid, l: Img, cells: Cells, font: Font, mu: Music, cl: Weather, ms: Messages, pc: Pc, pet: Pet, f: i32, g: i32, before: Option<usize> }

impl Dock {
    fn new(run: &Path, w: usize, h: usize, scr: Option<Screen>, copy: Option<File>, c: &Conf) -> Dock {
        let m = Grid::new(w, h); let mut l = Img::new(w, h, BLACK);
        for x in 0..m.cols { for y in 0..m.rows { let (x, y) = m.cell((x, y)); l.r(x as i32, y as i32, TW as i32, TH as i32, EMPTY); } }
        Dock { run: run.into(), scr, copy, m, l, cells: layout(c, &m), font: font::small(), mu: Music::new(), cl: Weather::new(), ms: Messages::new(), pc: Pc::new(), pet: Pet::new(), f: 0, g: 0, before: None }
    }
    /// Puts a tile in its cell. Nothing is written if it did not change.
    fn paste(&mut self, cell: (usize, usize), t: &Img) -> io::Result<()> {
        let (x, y) = self.m.cell(cell); let mut dirty = false;
        for j in 0..t.h {
            let o = (y + j) * self.l.w + x; let d = &mut self.l.px[o..o + t.w];
            if d == t.row(j) { continue; }
            d.copy_from_slice(t.row(j)); dirty = true;
            if let Some(c) = &self.copy { c.write_all_at(&bytes(t.row(j)), o as u64 * 4)?; }
        }
        if let (true, Some(p)) = (dirty, &self.scr) { p.put(&self.l, x, y, t.w, t.h)?; }
        Ok(())
    }
    fn step(&mut self, now: f64) -> io::Result<()> {
        let (st, n) = claude_state(&self.run, now); self.mu.load(&self.run, now); self.cl.load(&self.run); self.ms.load(&self.run); self.pc.load(&self.run);
        if self.before != Some(st) { self.f = 1; self.before = Some(st); }
        if !asleep(st) || self.g % 3 == 0 || self.f == 1 {
            if let Some(c) = self.cells[1] { let t = claude_tile(&self.font, st, self.f, n); self.paste(c, &t)?; }
            self.f = (self.f + 1) % 1_000_000_000;
        }
        if let Some(c) = self.cells[0] { let t = self.mu.render(self.g, now); self.paste(c, &t)?; }
        if let (Some(c), 0) = (self.cells[2], self.g % 2) { let t = self.cl.render(self.g / 2, now); self.paste(c, &t)?; }
        if let Some(c) = self.cells[3] { let t = self.ms.render(self.g, now); self.paste(c, &t)?; }
        if let Some(c) = self.cells[4] { let t = self.pc.render(now); self.paste(c, &t)?; }
        if let Some(c) = self.cells[5] { if let Some(t) = self.pet.render(self.g, now, &self.mu, &self.cl, &self.pc) { self.paste(c, &t)?; } }
        if self.g % 100 == 0 { // everything once in a while, in case something wrote over it
            if let Some(p) = &self.scr { p.put(&self.l, 0, 0, self.l.w, self.l.h)?; }
            if let (0, Some(c)) = (self.g, &self.copy) { c.write_all_at(&bytes(&self.l.px), 0)?; }
        }
        self.g = (self.g + 1) % 1_000_000_000; Ok(())
    }
}

fn bytes(p: &[Px]) -> Vec<u8> { p.iter().flat_map(|c| c.to_le_bytes()).collect() }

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
    let mut d = Dock::new(Path::new(RUN), scr.w, scr.h, Some(scr), Some(copy), &c);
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
fn print_layout(c: &Conf, m: &Grid) {
    println!("{}", fill("Tiles: {}x{}", &[&m.cols, &m.rows]));
    for (p, (n, ..)) in layout(c, m).iter().zip(TILES) {
        match p { Some((x, y)) => println!("{}", fill("  {}: column {}, row {}", &[&n, &(x + 1), &(y + 1)])), None => println!("{}", fill("  {}: not shown", &[&n])) }
    }
}

/// Draws the dock into an image, as it would look on another screen.
pub fn simulate(size: &str, out: &str, extra: &[String]) -> Result<(), String> {
    let t = size.split_once('x').and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?))).filter(|t| (1..=16384).contains(&t.0) && (1..=16384).contains(&t.1));
    let (width, height) = t.ok_or(tr("The size is written like 1920x1080"))?;
    let c = Conf::from(&extra.join("\n"));
    if let Some(l) = c.get("language") { lang::set(Some(l)); }
    let m = Mode { width, height, stride: 0, bits: 32, channels: [(16, 8), (8, 8), (0, 8)], x0: 0, y0: 0, mm: c.number("mm", 1, 5000).unwrap_or(0) };
    let z = c.number("scale", 1, 8).unwrap_or_else(|| auto_scale(&m));
    let (w, h) = if c.number("rotation", 0, 3).unwrap_or(0) % 2 == 1 { (height / z, width / z) } else { (width / z, height / z) };
    // data and now are case sensitive or have decimals: taken as they are
    let arg = |k: &str| extra.iter().find_map(|e| e.strip_prefix(k));
    let now = arg("now=").and_then(|v| v.parse().ok()).unwrap_or_else(|| seconds(SystemTime::now()));
    let mut d = Dock::new(Path::new(arg("data=").unwrap_or(RUN)), w, h, None, None, &c);
    for i in 0..c.number("steps", 1, 100_000).unwrap_or(1) { d.step(now + i as f64 * 0.2).map_err(|e| e.to_string())?; }
    print_layout(&c, &d.m);
    fs::write(out, if out.ends_with(".bgrx") { bytes(&d.l.px) } else { d.l.png() }).map_err(|e| format!("{out}: {e}"))
}

pub fn states(out: &str) -> Result<(), String> {
    let f = font::small(); let mut l = Img::new((TW + 6) * STATES.len(), TH, BLACK);
    for i in 0..STATES.len() { l.paste(&claude_tile(&f, i, 9 + i as i32, 1), i * (TW + 6), 0); }
    fs::write(out, l.png()).map_err(|e| format!("{out}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cells() {
        let r = |t: &str, w, h| layout(&Conf::from(t), &Grid::new(w, h));
        assert_eq!(r("", 1280, 800), [Some((0, 0)), Some((6, 0)), Some((6, 1)), Some((6, 2)), Some((6, 3)), Some((2, 0))]);
        assert_eq!(r("", 540, 1170), [Some((0, 0)), Some((0, 2)), Some((1, 2)), Some((0, 3)), Some((1, 3)), Some((0, 4))]);
        assert_eq!(r("", 480, 320), [None, Some((1, 0)), Some((0, 0)), None, None, None]);
        assert_eq!(r("", 128, 64), [None; N]);
        assert_eq!(r("music = 3,2 # here\nclaude=no\nweather = 0,9", 1280, 800), [Some((2, 1)), None, Some((6, 0)), Some((6, 1)), Some((6, 2)), Some((0, 0))]);
        assert_eq!(r("music = 7,1\nweather=99999999999999999999,1\nmessages=7,4", 1280, 800), [Some((0, 0)), Some((6, 0)), Some((6, 1)), Some((6, 3)), Some((6, 2)), Some((2, 0))]);
    }
}
