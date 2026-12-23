//! The dock in a terminal, for example over SSH. Does not touch the screen.
use crate::{lang::tr, tiles::*, draw::*, screen::Grid, PUB, RUN};
use std::{collections::HashMap, fs::{self, File}, io::{Read, Write}, os::unix::fs::{FileExt, MetadataExt}, path::Path, time::{Duration, Instant, SystemTime}};
use unicode_width::UnicodeWidthChar;

/// Copies the real screen image using sixel (true pixels).
///
/// The terminal is split into blocks that start on whole cells and only the ones
/// that change are sent. A gap is left at the top so the fat pixels of the music
/// tile (6 px) line up with the sixel bands, which are also 6 px tall.
struct Mirror { m: Grid, cw: usize, ch: usize, bh: usize, lift: usize, height: usize, xs: Vec<(usize, usize)>, file: Option<(File, u64)>, before: Vec<Px>, level: HashMap<(usize, usize), u32> }

impl Mirror {
    fn new(m: Grid, cw: usize, ch: usize) -> Mirror {
        let bh = (1..).map(|k| k * ch).find(|v| v % 6 == 0).unwrap();
        let lift = (6 - m.my % 6) % 6;
        let mut xs: Vec<usize> = (0..m.cols.max(1)).map(|c| if c == 0 { 0 } else { (m.cell((c, 0)).0 - GAP / 2) / cw * cw }).collect();
        xs.dedup(); xs.push(m.w);
        Mirror { m, cw, ch, bh, lift, height: m.h + lift, xs: xs.windows(2).map(|p| (p[0], p[1])).collect(), file: None, before: vec![], level: HashMap::new() }
    }
    fn fits(&self, col: usize, lines_n: usize) -> bool { col * self.cw >= self.m.w && lines_n.saturating_sub(1) * self.ch >= self.height }
    fn reset(&mut self) { self.before.clear(); self.level.clear(); }
    /// Follows the service across restarts. None if the dock is off.
    fn load(&mut self) -> Option<Vec<Px>> {
        let path = format!("{PUB}/canvas"); let st = fs::metadata(&path).ok()?;
        if st.len() != (self.m.w * self.m.h * 4) as u64 { return None; }
        if self.file.as_ref().map(|a| a.1) != Some(st.ino()) { self.file = Some((File::open(&path).ok()?, st.ino())); self.reset(); }
        let mut b = vec![0; st.len() as usize]; self.file.as_ref()?.0.read_exact_at(&mut b, 0).ok()?;
        Some(b.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect())
    }
    /// Pixels x0..x1 of a row, counting the top gap; None if it is padding.
    fn row<'a>(&self, l: &'a [Px], y: usize, x0: usize, x1: usize) -> Option<&'a [Px]> {
        let y = y.checked_sub(self.lift).filter(|&y| y < self.m.h)?; Some(&l[y * self.m.w + x0..y * self.m.w + x1])
    }
    fn encode(&mut self, l: &[Px], (x0, x1): (usize, usize), (y0, y1): (usize, usize), key: (usize, usize), s: &mut String) {
        use std::fmt::Write;
        let wide = x1 - x0; let blank = vec![BLACK; wide];
        let rows: Vec<&[Px]> = (y0..y1).map(|y| self.row(l, y, x0, x1).unwrap_or(&blank)).collect();
        let level = self.level.entry(key).or_insert(0);
        let mut idx: HashMap<Px, usize> = HashMap::new(); let mut mask; let mut which = vec![];
        loop { // an image takes 256 colors: with more, similar ones are merged
            mask = ((0xff << *level) & 0xff) * 0x0001_0101; idx.clear(); which.clear();
            let mut prev = (u32::MAX, 0);
            for c in rows.iter().flat_map(|f| f.iter()).map(|c| c & mask) {
                if c != prev.0 { let n = idx.len(); prev = (c, *idx.entry(c).or_insert(n)); }
                which.push(prev.1 as u16);
            }
            if idx.len() <= 250 { break; }
            *level += 1;
        }
        let r = (1u32 << *level) - 1;
        let _ = write!(s, "\x1bP0;1;0q\"1;1;{wide};{}", y1 - y0);
        for (c, i) in &idx {
            let v = |d: u32| { let v = c >> d & 255; ((if v > 0 { v + r / 2 } else { 0 }).min(255) as f64 * 100.0 / 255.0).round() as u32 };
            let _ = write!(s, "#{i};2;{};{};{}", v(16), v(8), v(0));
        }
        for band in which.chunks(wide * 6) {
            let mut used: Vec<u16> = vec![]; let mut placed = [false; 256]; let mut m = vec![0u8; idx.len() * wide];
            for (i, &c) in band.iter().enumerate() {
                if !placed[c as usize] { placed[c as usize] = true; used.push(c); }
                m[c as usize * wide + i % wide] |= 1 << (i / wide);
            }
            for (k, &c) in used.iter().enumerate() {
                if k > 0 { s.push('$'); }
                let _ = write!(s, "#{c}");
                let f = &m[c as usize * wide..][..wide]; let fin = f.iter().rposition(|&v| v != 0).map_or(0, |p| p + 1);
                for g in f[..fin].chunk_by(|a, b| a == b) {
                    let ch = (63 + g[0]) as char;
                    if g.len() > 3 { let _ = write!(s, "!{}{ch}", g.len()); } else { for _ in g { s.push(ch); } }
                }
            }
            s.push('-');
        }
        s.push_str("\x1b\\");
    }
    /// What must be written to catch up; (x1, y1) = origin cell.
    fn updates(&mut self, l: Vec<Px>, x1: usize, y1: usize) -> String {
        use std::fmt::Write;
        let mut s = String::new();
        for f in 0..self.height.div_ceil(self.bh) {
            let (y0, fin) = (f * self.bh, ((f + 1) * self.bh).min(self.height.next_multiple_of(6)));
            let differs = |&(a, b): &(usize, usize)| self.before.is_empty() || (y0..fin).any(|y| self.row(&l, y, a, b) != self.row(&self.before, y, a, b));
            let flags: Vec<bool> = self.xs.iter().map(differs).collect();
            let mut i = 0;
            while i < flags.len() {
                if !flags[i] { i += 1; continue; }
                let mut j = i; while j + 1 < flags.len() && flags[j + 1] { j += 1; }
                let (a, b) = (self.xs[i].0, self.xs[j].1);
                let _ = write!(s, "\x1b[{};{}H", y1 + y0 / self.ch + 1, x1 + a / self.cw + 1);
                self.encode(&l, (a, b), (y0, fin), (i, f), &mut s); i = j + 1;
            }
        }
        self.before = l; s
    }
}

/// Terminal without echo or line buffering; dropping it restores its state.
struct Terminal(libc::termios);
impl Terminal {
    fn open() -> Result<Terminal, String> {
        unsafe {
            let mut t: libc::termios = std::mem::zeroed();
            if libc::isatty(1) == 0 || libc::tcgetattr(0, &mut t) != 0 { return Err(tr("Use ssh -t to open the dock in a terminal").into()); }
            let r = Terminal(t); t.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG); t.c_cc[libc::VMIN] = 1; t.c_cc[libc::VTIME] = 0;
            libc::tcsetattr(0, libc::TCSADRAIN, &t);
            write_out("\x1b[?1049h\x1b[?25l\x1b]0;Dock\x07"); Ok(r)
        }
    }
}
impl Drop for Terminal {
    fn drop(&mut self) { write_out("\x1b[0m\x1b[?25h\x1b[?1049l"); unsafe { libc::tcsetattr(0, libc::TCSADRAIN, &self.0); } }
}
/// False if the terminal is gone.
fn write_out(t: &str) -> bool { let mut o = std::io::stdout().lock(); o.write_all(t.as_bytes()).and_then(|_| o.flush()).is_ok() }
fn term_size() -> (usize, usize) {
    let mut v: libc::winsize = unsafe { std::mem::zeroed() }; unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut v); }
    if v.ws_col == 0 || v.ws_row == 0 { (80, 24) } else { (v.ws_col as usize, v.ws_row as usize) }
}
/// Keys pressed before the timeout; None if the input was closed.
fn keys(ms: u64) -> Option<Vec<u8>> {
    let mut p = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
    if unsafe { libc::poll(&mut p, 1, ms as i32) } <= 0 { return Some(vec![]); }
    let mut b = [0; 256]; let n = std::io::stdin().read(&mut b).ok().filter(|&n| n > 0)?; Some(b[..n].to_vec())
}

/// (width, height) of a cell in pixels if the terminal supports sixel.
fn query() -> Option<(usize, usize)> {
    write_out("\x1b[16t\x1b[c"); let (mut r, t) = (String::new(), Instant::now());
    while t.elapsed() < Duration::from_secs(3) { r += &String::from_utf8_lossy(&keys(100)?); if let Some(v) = parse_reply(&r) { return v; } }
    None
}
/// Some once the full reply has arrived.
fn parse_reply(r: &str) -> Option<Option<(usize, usize)>> {
    let rest = &r[r.find("\x1b[?")? + 3..]; let da = &rest[..rest.find('c')?];
    if !da.split(';').skip(1).any(|v| v == "4") { return Some(None); }
    let cell = r.find("\x1b[6;").and_then(|i| { let v = r[i + 4..].split('t').next()?; let (h, w) = v.split_once(';')?; Some((w.parse().ok()?, h.parse().ok()?)) });
    Some(Some(cell.filter(|&(w, h): &(usize, usize)| (1..200).contains(&w) && (1..200).contains(&h)).unwrap_or((10, 20))))
}

// ------------------------------------------- colored block version

fn col(c: Px) -> String { format!("{};{};{}", c >> 16 & 255, c >> 8 & 255, c & 255) }
/// One cell per letter; scrolls if it does not fit. Strips control codes.
fn line(text: &str, width: usize, c: Px, background: Px, shift: usize) -> String {
    let odd = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}');
    let mut t: Vec<char> = text.chars().filter(|&c| !odd(c)).collect();
    let w = |c: &char| c.width().unwrap_or(0);
    if t.iter().map(w).sum::<usize>() > width { t.extend("    ".chars()); let k = shift % t.len(); t.rotate_left(k); }
    let (mut r, mut n) = (String::new(), 0);
    for c in &t { if n + w(c) > width { break; } r.push(*c); n += w(c); }
    format!("\x1b[38;2;{};48;2;{}m{r}{}", col(c), col(background), " ".repeat(width - n))
}
fn columns(t: &str) -> usize { t.chars().map(|c| c.width().unwrap_or(0)).sum() }
fn center(t: &str, width: usize) -> String { " ".repeat(width.saturating_sub(columns(t)) / 2) + t }
/// Image -> lines of half blocks; e = reduction (1 or 2).
fn blocks(l: &Img, height: usize, e: usize) -> Vec<String> {
    (e / 2..height - e).step_by(2 * e).map(|y| {
        let (mut s, mut before) = (String::new(), None);
        for x in (e / 2..l.w).step_by(e) {
            let p = (l.px[y * l.w + x], l.px[(y + e) * l.w + x]);
            if before != Some(p) { s += &format!("\x1b[38;2;{};48;2;{}m", col(p.0), col(p.1)); before = Some(p); }
            s.push('\u{2580}');
        }
        s
    }).collect()
}
fn view_music(mu: &mut Music, g: i32, now: f64, e: usize) -> Vec<String> {
    let wide = COVER_W / e; mu.prepare(now); let pos = mu.position(now);
    let Some((m, a)) = mu.art() else {
        let mut v = vec![line("", wide, GRAY, EMPTY, 0); 44 / e / 2 + 4]; let k = v.len() / 2;
        v[k] = line(&center(tr("No music"), wide), wide, GRAY, EMPTY, 0); return v;
    };
    let mut l = a.background.clone();
    for x in (0..COVER_W).filter(|x| x / e % 3 != 2) { let b = (Music::bar(x / e / 3, g, m.playing) * 2).min(40) as i32; l.r(x as i32, 44 - b, 1, b, a.tint); }
    if !m.playing { l.r(24, 17, 3, 14, WHITE); l.r(31, 17, 3, 14, WHITE); }
    let shift = ((now - a.start - 3.0) * 3.0).max(0.0) as usize;
    let filled = if m.dur > 0.0 { (wide as f64 * pos / m.dur) as usize } else { 0 }.min(wide);
    let left_text = if m.dur > 0.0 { format!("{} / {}", min_sec(pos), min_sec(m.dur)) } else { min_sec(pos) };
    let from = source_text(m); let nd = columns(from).min(wide);
    let mut v = blocks(&l, 44, e);
    v.push(format!("\x1b[1m{}\x1b[22m", line(&m.title, wide, WHITE, BACKGROUND, shift)));
    v.push(line(&m.artist, wide, TEXT, BACKGROUND, shift));
    v.push(line(&"\u{2501}".repeat(filled), filled, a.tint, BACKGROUND, 0) + &line(&"\u{2501}".repeat(wide - filled), wide - filled, BORDER, BACKGROUND, 0));
    v.push(line(&left_text, wide - nd, TEXT, BACKGROUND, 0) + &line(from, nd, if m.app == "Spotify" { GREEN } else { YELLOW }, BACKGROUND, 0));
    v
}
fn view_claude(st: usize, n: usize, f: i32, e: usize) -> Vec<String> {
    let (t, c) = caption(st, n); let mut v = blocks(&scene(STATES[st].0, f), CH, e); v.truncate(26 / e);
    v.push(line(&center(&t, CW / e), CW / e, c, GROUND, 0)); v
}

fn grid() -> Option<Grid> {
    let t = fs::read_to_string(format!("{PUB}/size")).ok()?; let (w, h) = t.trim().split_once(' ')?;
    Some(Grid::new(w.parse().ok()?, h.parse().ok()?))
}

/// An exact copy of the screen if the terminal supports images and is big enough; otherwise a version with colored blocks.
pub fn view(blocks_only: bool) -> Result<(), String> {
    let _t = Terminal::open()?;
    let cell = if blocks_only { None } else { query() };
    let mut mirror: Option<Mirror> = None; let mut mu = Music::new(); let run = Path::new(RUN);
    let (mut size, mut last_st, mut shown, mut f, mut g) = ((0, 0), usize::MAX, Vec::<String>::new(), 0, 0);
    loop {
        let t0 = Instant::now(); let now = seconds(SystemTime::now()); let mut out = String::new();
        let fresh = term_size();
        if fresh != size { size = fresh; out += "\x1b[0m\x1b[2J"; shown.clear(); if let Some(e) = &mut mirror { e.reset(); } }
        if let (Some((w, h)), Some(m)) = (cell, grid()) {
            if mirror.as_ref().map(|e| e.m) != Some(m) { mirror = Some(Mirror::new(m, w, h)); out += "\x1b[0m\x1b[2J"; shown.clear(); }
        }
        let canvas = mirror.as_mut().filter(|e| e.fits(size.0, size.1)).and_then(|e| e.load());
        if let (Some(e), Some(l)) = (&mut mirror, canvas) {
            if !shown.is_empty() { out += "\x1b[0m\x1b[2J"; shown.clear(); e.reset(); }
            out += &e.updates(l, (size.0 - e.m.w.div_ceil(e.cw)) / 2, (size.1 - 1 - e.height.div_ceil(e.ch)) / 2);
        } else {
            if let Some(e) = &mut mirror { e.reset(); }
            let (st, n) = claude_state(run, now); mu.load(run, now);
            if st != last_st { f = 1; last_st = st; }
            let e = if size.0 >= 116 && size.1 >= 26 { 1 } else { 2 };
            let (v, x1) = if size.0 < 59 || size.1 < 15 { (vec![tr("Enlarge the window").chars().take(size.0).collect::<String>()], 0) } else {
                let (a, b) = (view_music(&mut mu, g, now, e), view_claude(st, n, f, e)); let gap = (size.0 - (COVER_W + CW) / e).min(40);
                let v = (0..a.len().max(b.len())).map(|i| format!("{}\x1b[0m{}{}", a.get(i).cloned().unwrap_or_else(|| "\x1b[0m".to_string() + &" ".repeat(COVER_W / e)), " ".repeat(gap), b.get(i).map_or("", |b| b))).collect();
                (v, (size.0 - (COVER_W + CW) / e - gap) / 2)
            };
            if shown.len() != v.len() { shown = vec![String::new(); v.len()]; out += "\x1b[0m\x1b[2J"; }
            let y1 = (size.1 - v.len().min(size.1)) / 2;
            for (i, l) in v.iter().enumerate() { if *l != shown[i] { out += &format!("\x1b[{};{}H{l}\x1b[0m", y1 + i + 1, x1 + 1); } }
            shown = v; if !asleep(st) || g % 3 == 0 { f += 1; } g += 1;
        }
        if !out.is_empty() && !write_out(&format!("\x1b[?2026h{out}\x1b[?2026l")) { return Ok(()); }
        match keys(200u64.saturating_sub(t0.elapsed().as_millis() as u64).max(20)) {
            None => return Ok(()),
            Some(k) if matches!(k.first(), Some(b'q' | b'Q' | 3 | 4)) => return Ok(()),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Reads the sixel back and compares it with the image.
    #[test]
    fn sixel_round_trip() {
        let m = Grid::new(400, 211); let mut e = Mirror::new(m, 10, 20);
        let l: Vec<Px> = (0..400 * 211).map(|i| rgb([0, 0xffffff, 0xff0000, 0x00ff00][(i / 7 + i / 400 / 5) % 4])).collect();
        let s = e.updates(l.clone(), 0, 0); let mut d = vec![0u32; 400 * 400];
        for p in s.split("\x1b[").skip(1) {
            let (pos, r) = p.split_once('H').unwrap(); let (y, x) = pos.split_once(';').unwrap();
            let (y0, x0) = ((y.parse::<usize>().unwrap() - 1) * 20, (x.parse::<usize>().unwrap() - 1) * 10);
            let r = r.split_once('q').unwrap().1.strip_suffix("\x1b\\").unwrap(); let b = r.as_bytes();
            let (mut i, mut x, mut y, mut c, mut pal) = (0, 0, 0, 0, HashMap::new());
            let nums = |i: &mut usize| { let a = *i; while *i < b.len() && (b[*i].is_ascii_digit() || b[*i] == b';') { *i += 1; } r[a..*i].split(';').map(|v| v.parse::<usize>().unwrap()).collect::<Vec<_>>() };
            while i < b.len() {
                let k = b[i]; i += 1; let mut n = 1;
                match k {
                    b'"' => { nums(&mut i); continue; }
                    b'#' => { let v = nums(&mut i); c = v[0]; if v.len() == 5 { let q = |i: usize| (v[i] * 255 / 100) as u32; pal.insert(c, rgb(q(2) << 16 | q(3) << 8 | q(4))); } continue; }
                    b'$' => { x = 0; continue; }
                    b'-' => { x = 0; y += 6; continue; }
                    b'!' => { n = nums(&mut i)[0]; i += 1; }
                    _ => {}
                }
                let v = b[i - 1] - 63;
                for _ in 0..n { for j in 0..6 { if v >> j & 1 == 1 { d[(y0 + y + j) * 400 + x0 + x] = pal[&c]; } } x += 1; }
            }
        }
        for y in 0..211 { assert!(d[(y + e.lift) * 400..][..400] == l[y * 400..][..400], "row {y}"); }
        assert_eq!(e.updates(l, 0, 0), "");
    }
    #[test]
    fn terminal_replies() {
        assert_eq!(parse_reply("\x1b[6;20;10t\x1b[?61;4;6c"), Some(Some((10, 20))));
        assert_eq!(parse_reply("\x1b[?61;4c"), Some(Some((10, 20))));
        assert_eq!(parse_reply("\x1b[?1;2c"), Some(None));
        assert_eq!(parse_reply("\x1b[6;20"), None);
    }
}
