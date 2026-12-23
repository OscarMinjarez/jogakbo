//! The tiles: Claude, music, weather, messages, PC and pet.
use crate::draw::*;
use crate::input::base64;
use crate::font::{self, Font};
use crate::lang::{self, fill, tr};
use serde_json::Value;
use std::{fs, path::Path, time::{SystemTime, UNIX_EPOCH}};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

pub fn seconds(t: SystemTime) -> f64 { t.duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()) }
fn mtime(p: &Path) -> Option<SystemTime> { fs::metadata(p).ok()?.modified().ok() }
fn load_json(p: &Path) -> Option<Value> { serde_json::from_slice(&fs::read(p).ok()?).ok() }

// ---------------------------------------------------------------- Claude

/// States, from highest to lowest priority, and their text.
pub const STATES: [(&str, &str); 13] = [
    ("waiting", "Needs you"), ("agents", "With helpers"), ("running", "Running"), ("writing", "Coding"), ("reading", "Reading"),
    ("working", "Working"), ("web", "On the web"), ("thinking", "Thinking"), ("compacting", "Summarizing"), ("error", "Error"),
    ("done", "Done"), ("ready", "Ready"), ("asleep", "Sleeping")];
const ASLEEP: usize = 12;
fn index(e: &str) -> Option<usize> { STATES.iter().position(|x| x.0 == e) }

/// Winning state among all open sessions, and how many are active.
pub fn claude_state(run: &Path, now: f64) -> (usize, usize) {
    let mut alive = vec![];
    for e in fs::read_dir(run).into_iter().flatten().flatten() {
        let p = e.path();
        if e.file_name().as_encoded_bytes().starts_with(b".") { continue; }
        let (Ok(t), Some(m)) = (fs::read_to_string(&p), mtime(&p)) else { continue };
        let mut age = now - seconds(m);
        let v: Vec<&str> = t.split_whitespace().collect();
        if v.is_empty() { continue; }
        if age > 43200.0 { let _ = fs::remove_file(&p); continue; }
        let mut st = v[0];
        if index(st).is_none() { continue; }
        // the last action stays for 3 s: many actions last milliseconds
        if st == "thinking" && age < 3.0 { if let Some(a) = v.get(2).filter(|a| is_work(a)) { st = a; } }
        if matches!(st, "done" | "error") && age > 60.0 { st = "ready"; age -= 60.0; }
        else if (is_work(st) || matches!(st, "thinking" | "compacting")) && age > 1800.0 { st = "ready"; }
        if st == "ready" && age > 300.0 { st = "asleep"; }
        alive.extend(index(st));
    }
    let active = alive.iter().filter(|&&i| !matches!(STATES[i].0, "ready" | "asleep" | "done" | "error")).count();
    (alive.into_iter().min().unwrap_or(ASLEEP), active)
}
pub fn asleep(st: usize) -> bool { st == ASLEEP }
pub fn caption(st: usize, n: usize) -> (String, Px) {
    let (e, t) = STATES[st]; let t = tr(t);
    let c = match e { "waiting" => YELLOW, "done" => GREEN, "error" => RED, _ => TEXT };
    (if n > 1 { format!("{t} ({n})") } else { t.to_string() }, c)
}

pub fn claude_tile(font: &Font, st: usize, f: i32, n: usize) -> Img {
    let mut l = Img::new(TW, TH, BACKGROUND);
    l.paste(&scene(STATES[st].0, f).upscale(S), 0, 0);
    let (t, c) = caption(st, n);
    l.paste(&font.centered(&t, TW, LH, c, GROUND), 0, CH * S);
    l
}

// ---------------------------------------------------------------- Music

const COVER_PX: usize = 6; // fat pixels of the cover
pub const MUSIC_W: usize = 2 * TW + GAP; // 348 x 378
pub const MUSIC_H: usize = 2 * TH + GAP;
pub const COVER_W: usize = MUSIC_W / COVER_PX; // 58 x 63
const COVER_H: usize = MUSIC_H / COVER_PX;

pub struct Track { pub playing: bool, pub app: String, pub title: String, pub artist: String, pub pos: f64, pub dur: f64, img: Option<Vec<u8>> }

/// What only changes with the song or when pausing.
pub struct Art { pub background: Img, pub tint: Px, title: Img, artist: Img, pub start: f64 }

pub struct Music { f: Font, g: Font, stamp: Option<SystemTime>, pub t0: f64, pub m: Option<Track>, art: Option<Art>, key: Option<(String, String, String)>, start: f64 }

/// Where the music comes from, or that it is paused.
pub fn source_text(m: &Track) -> &str { if !m.playing { tr("Paused") } else if m.app == "Browser" { tr("Browser") } else { &m.app } }
pub fn min_sec(v: f64) -> String { format!("{}:{:02}", v as i64 / 60, v as i64 % 60) }

impl Music {
    pub fn new() -> Music { Music { f: font::small(), g: font::medium(), stamp: None, t0: 0.0, m: None, art: None, key: None, start: 0.0 } }
    pub fn load(&mut self, run: &Path, now: f64) {
        let p = run.join(".music");
        let Some(t) = mtime(&p).filter(|&t| now - seconds(t) <= 30.0) else { self.m = None; self.stamp = None; return };
        if self.stamp == Some(t) { return; }
        self.stamp = Some(t); self.t0 = seconds(t); self.art = None;
        self.m = load_json(&p).and_then(|v| {
            let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
            if v["state"] != "playing" && v["state"] != "paused" { return None; }
            let img = (v["img"]["w"] == COVER_W && v["img"]["h"] == COVER_H).then(|| base64(v["img"]["px"].as_str()?)).flatten().filter(|d| d.len() == COVER_W * COVER_H * 3);
            Some(Track { playing: v["state"] == "playing", app: s("app"), title: s("title"), artist: s("artist"), pos: v["pos"].as_f64()?, dur: v["dur"].as_f64()?, img })
        });
    }
    pub fn position(&self, now: f64) -> f64 {
        let Some(m) = &self.m else { return 0.0 };
        let p = m.pos + if m.playing { now - self.t0 } else { 0.0 };
        if m.dur > 0.0 { p.min(m.dur) } else { p }.max(0.0)
    }
    pub fn prepare(&mut self, now: f64) {
        let Some(m) = &self.m else { return };
        if self.art.is_some() { return; }
        let k = (m.title.clone(), m.artist.clone(), m.app.clone());
        if self.key.as_ref() != Some(&k) { self.key = Some(k); self.start = now; }
        let (mut background, mut tint) = (Img::new(COVER_W, COVER_H, BACKGROUND), ORANGE);
        if let Some(d) = &m.img {
            for (p, c) in background.px.iter_mut().zip(d.chunks_exact(3)) { *p = u32::from_le_bytes([c[0], c[1], c[2], 255]); }
            // bar color: the most vivid of the cover, lightened so it stands out
            let mut best = (-1, 0);
            for x in 0..COVER_W { for y in 0..COVER_H {
                let c = background.px[y * COVER_W + x]; let b = &c.to_le_bytes()[..3];
                let (a, z) = (*b.iter().max().unwrap() as i32, *b.iter().min().unwrap() as i32);
                if (a - z) * 2 + a > best.0 { best = ((a - z) * 2 + a, c); }
            } }
            let b = best.1.to_le_bytes(); let q = b[..3].iter().copied().max().unwrap().max(1) as u32;
            let v = |i: usize| (40 + b[i] as u32 * 215 / q).min(255) as u8;
            tint = u32::from_le_bytes([v(0), v(1), v(2), 255]);
        }
        // the cover is dimmed a bit, more towards the bottom so the text is readable
        for (i, p) in background.px.iter_mut().enumerate() {
            let y = i / COVER_W;
            let light = if y < 36 { 0.75 } else { (0.75 - (y as f64 - 35.0) * 0.06).max(0.22) } * if m.playing { 1.0 } else { 0.45 };
            let b = p.to_le_bytes().map(|v| (v as f64 * light) as u8);
            *p = u32::from_le_bytes([b[0], b[1], b[2], 255]);
        }
        let mut t = self.g.clean(&m.title); if t.is_empty() { t.push('?'); }
        self.art = Some(Art { background, tint, title: self.g.strip(&t, 32, WHITE, CLEAR), artist: self.f.strip(&self.f.clean(&m.artist), 22, TEXT, CLEAR), start: self.start });
    }
    pub fn art(&self) -> Option<(&Track, &Art)> { self.m.as_ref().zip(self.art.as_ref()) }
    pub fn bar(i: usize, f: i32, playing: bool) -> usize {
        if !playing { return 1; }
        let (i, f) = (i as f64, f as f64);
        2 + (9.0 * ((f * 0.55 + i * 1.9).sin() * (f * 0.23 + i * 0.7).sin()).abs() + 4.0 * (f * 0.9 + i * 2.7).sin().abs()) as usize
    }
    /// Text that does not fit waits 3 s and then scrolls in a loop.
    fn marquee(t: &Img, width: usize, secs: f64) -> Img {
        let mut r = Img::new(width, t.h, CLEAR);
        if t.w <= width { r.paste(t, 0, 0); return r; }
        let c = t.w + 48;
        let o = (((secs - 3.0) * 30.0).max(0.0) as usize % (c + 90)).saturating_sub(90);
        for y in 0..t.h { for x in 0..width { let k = (o + x) % c; if k < t.w { r.px[y * width + x] = t.px[y * t.w + k]; } } }
        r
    }
    pub fn render(&mut self, f: i32, now: f64) -> Img {
        self.prepare(now);
        let pos = self.position(now);
        let Some((m, a)) = self.art() else {
            let mut e = Img::new(COVER_W, COVER_H, EMPTY);
            for (x, y, w, h) in [(24, 18, 2, 18), (36, 16, 2, 18), (24, 16, 14, 4), (19, 34, 7, 5), (31, 32, 7, 5)] { e.r(x, y, w, h, BORDER); }
            let mut l = e.upscale(COVER_PX);
            l.paste(&self.f.centered(tr("No music"), MUSIC_W, 84, GRAY, EMPTY), 0, MUSIC_H - 84);
            return l;
        };
        let mut e = a.background.clone();
        for x in (0..COVER_W).filter(|x| x % 3 != 2) { // bars in front of the cover
            let b = (Self::bar(x / 3, f, m.playing) * 2).min(40) as i32;
            e.r(x as i32, 44 - b, 1, b, a.tint);
        }
        if !m.playing { e.r(24, 17, 3, 14, WHITE); e.r(31, 17, 3, 14, WHITE); }
        let mut l = e.upscale(COVER_PX);
        // bottom up: 8 + footer 22 + 6 + progress 6 + 10 + artist 22 + title 32 + 8
        let (wide, secs, y) = (MUSIC_W - 24, now - a.start, MUSIC_H - 114);
        l.paste(&Self::marquee(&a.title, wide, secs), 12, y + 8);
        l.paste(&Self::marquee(&a.artist, wide, secs), 12, y + 40);
        let filled = if m.dur > 0.0 { (wide as f64 / COVER_PX as f64 * pos / m.dur) as usize * COVER_PX } else { 0 };
        l.r(12, y as i32 + 72, wide as i32, 6, GRAY); l.r(12, y as i32 + 72, filled as i32, 6, a.tint);
        let left_text = if m.dur > 0.0 { format!("{} / {}", min_sec(pos), min_sec(m.dur)) } else { min_sec(pos) };
        let c = if m.app == "Spotify" { GREEN } else { YELLOW };
        let from = self.f.strip(source_text(m), 22, c, CLEAR);
        l.paste(&self.f.strip(&left_text, 22, TEXT, CLEAR), 12, y + 84);
        l.paste(&from, 12 + wide - from.w.min(wide), y + 84);
        l
    }
}

// ---------------------------------------------------------------- Weather

/// The weather shown by the Windows taskbar; the PC sends it (sender.ps1).
pub struct Weather { f: Font, g: Font, stamp: Option<SystemTime>, t: f64, d: Option<(i64, String, bool)> }

const SUN: Px = rgb(0xf7c948);
const MOON: Px = rgb(0xe8e4d0);
const CLOUD: Px = rgb(0xdfe6ec);
const CLOUD_DARK: Px = rgb(0x9aa7b4);
const DROP: Px = rgb(0x6db3f2);
const SKY_H: usize = 33;

fn rounded(v: f64) -> i32 { v.round_ties_even() as i32 }

/// Icon for the words used by Windows, and the language they are in.
fn kind(text: &str) -> (&'static str, usize) {
    let t: String = text.to_lowercase().nfkd().filter(|&c| !is_combining_mark(c)).nfc().collect();
    type Words = &'static [&'static str];
    const KEYWORDS: [(&str, [Words; 3]); 8] = [ // most specific first; English, Spanish, Korean
        ("storm", [&["thunder", "storm"], &["torment", "electric"], &["뇌우", "천둥", "폭풍"]]),
        ("snow", [&["snow", "sleet", "hail", "flurr"], &["niev", "nevad", "aguanieve", "granizo"], &["눈", "우박"]]),
        ("drizzle", [&["drizzle"], &["llovizna"], &["이슬비"]]), ("rain", [&["rain", "shower"], &["lluvia", "chubasc", "aguacer"], &["소나기", "비"]]),
        ("fog", [&["fog", "mist", "haz", "smok", "dust"], &["niebla", "neblina", "bruma", "calima", "humo", "polvo"], &["안개", "연무", "황사", "먼지"]]),
        ("partly", [&["partly", "mostly clear", "mostly sunny"], &["parcial", "algo", "algun", "intervalos", "mayormente despejado", "mayormente soleado"], &["구름 조금", "대체로 맑음", "부분적"]]),
        ("cloudy", [&["cloud", "overcast"], &["nub", "cubierto"], &["흐림", "구름"]]), ("clear", [&["clear", "sun"], &["despejad", "solead", "sol"], &["맑음", "화창"]])];
    for (k, words) in KEYWORDS { if let Some(l) = words.iter().position(|w| w.iter().any(|w| t.contains(w))) { return (k, l); } }
    ("cloudy", lang::current())
}
/// The words of Windows if they are already in the language of the dock; if not, a short equivalent.
fn weather_text(text: &str, day: bool) -> String {
    let (k, l) = kind(text);
    if l == lang::current() { return text.to_string(); }
    match k {
        "storm" => tr("Thunderstorm"), "snow" => tr("Snow"), "drizzle" => tr("Drizzle"), "rain" => tr("Rain"), "fog" => tr("Fog"),
        "partly" => tr("Partly cloudy"), "clear" => if day { tr("Sunny") } else { tr("Clear") }, _ => tr("Cloudy"),
    }.to_string()
}

fn disc(l: &mut Img, cx: i32, cy: i32, r: i32, c: Px, cut: Option<(i32, i32)>) {
    for y in -r..=r { for x in -r..=r {
        let outside = cut.is_some_and(|(a, b)| (x - a).pow(2) + (y - b).pow(2) <= r * r);
        if 10 * (x * x + y * y) <= 10 * r * r + 6 * r && !outside { l.r(cx + x, cy + y, 1, 1, c); }
    } }
}
fn cloud(l: &mut Img, x: i32, y: i32, c: Px, shade: Px) {
    for (cx, cy, r) in [(6, 8, 4), (13, 5, 6), (21, 8, 4)] { disc(l, x + cx, y + cy, r, c, None); }
    l.r(x + 3, y + 8, 22, 5, c); l.r(x + 3, y + 12, 22, 1, shade); l.r(x + 6, y + 11, 8, 1, shade);
}
fn sun_or_moon(l: &mut Img, cx: i32, cy: i32, day: bool, f: i32) {
    if !day { return disc(l, cx, cy, 7, MOON, Some((4, -3))); }
    disc(l, cx, cy, 6, SUN, None);
    for a in 0..8 {
        let (r0, g) = (9 + (a + f / 3 % 2) % 2, a as f64 * std::f64::consts::PI / 4.0);
        for r in r0..r0 + 3 { l.r(cx + rounded(r as f64 * g.cos()), cy + rounded(r as f64 * g.sin()), 1, 1, SUN); }
    }
}

fn sky(kind: &str, day: bool, f: i32) -> Img {
    let clear = matches!(kind, "clear" | "partly");
    let mut im = Img::new(CW, SKY_H, rgb(match (clear, day) { (true, true) => 0x2b5a84, (true, false) => 0x10172b, (false, true) => 0x39424d, _ => 0x1a2029 }));
    let l = &mut im;
    if clear && !day {
        for (i, (x, y)) in [(6, 6), (14, 20), (45, 5), (50, 22), (38, 27), (9, 28), (24, 3)].into_iter().enumerate() {
            l.r(x, y, 1, 1, if (f / 4 + i as i32) % 5 == 0 { GRAY } else { TEXT });
        }
    }
    let ff = f as f64;
    let sway = rounded(2.0 * (ff * 0.12).sin());
    match kind {
        "clear" => sun_or_moon(l, 28, 16, day, f),
        "partly" => { sun_or_moon(l, 36, 12, day, f); cloud(l, 9 + sway, 14, CLOUD, CLOUD_DARK); }
        "cloudy" => { cloud(l, 24 - sway, 5, CLOUD_DARK, GRAY); cloud(l, 6 + sway, 13, CLOUD, CLOUD_DARK); }
        "fog" => {
            cloud(l, 14, 2, CLOUD_DARK, GRAY);
            for i in 0..4 { l.r(6 + rounded(3.0 * (ff * 0.15 + i as f64 * 1.6).sin()), 18 + i * 4, 44 - i % 2 * 8, 2, if i % 2 == 1 { CLOUD } else { CLOUD_DARK }); }
        }
        _ => {
            let drizzle = kind == "drizzle";
            cloud(l, 14 + if drizzle { sway } else { 0 }, 2, if kind == "snow" { CLOUD } else { CLOUD_DARK }, GRAY);
            for i in 0..if drizzle { 5 } else { 8 } {
                if kind == "snow" {
                    l.r(13 + i * 4 + rounded((ff * 0.3 + i as f64).sin()), 17 + (f / 2 + i * 7) % 16, 2, 2, WHITE);
                } else {
                    let y = 17 + (f * 2 + i * 7) % 16;
                    l.r(16 + i * if drizzle { 6 } else { 3 } - (y - 17) / 5, y, 1, if drizzle { 2 } else { 4 }, DROP);
                }
            }
            if kind == "storm" && f % 14 < 4 && f % 14 != 2 {
                for (i, x) in [30, 29, 28, 27, 26, 28, 29, 28, 27, 26, 25].into_iter().enumerate() {
                    l.r(x, 15 + i as i32, if i == 4 { 5 } else if i < 8 { 3 } else { 2 }, 1, YELLOW);
                }
            }
        }
    }
    im
}

impl Weather {
    pub fn new() -> Weather { Weather { f: font::small(), g: font::large(), stamp: None, t: 0.0, d: None } }
    pub fn load(&mut self, run: &Path) {
        let p = run.join(".weather");
        let Some(t) = mtime(&p) else { self.d = None; self.stamp = None; return };
        if self.stamp == Some(t) { return; }
        self.stamp = Some(t); self.t = seconds(t);
        self.d = load_json(&p).and_then(|v| Some((v["temp"].as_i64()?, v["text"].as_str()?.to_string(), v["day"].as_bool()?)));
    }
    pub fn render(&self, f: i32, now: f64) -> Img {
        let age = (now - self.t).max(0.0) / 60.0;
        let (scene_img, temp, mut info, mut text) = match &self.d {
            Some((t, text, day)) if age < 360.0 => (sky(kind(text).0, *day, f), format!("{t}°"), String::new(), self.f.clean(&weather_text(text, *day))),
            _ => (sky("cloudy", false, 0), "--°".into(), String::new(), tr("No data").into()),
        };
        if self.f.width(&text) > TW { // does not fit: two lines
            if let Some((a, b)) = text.rsplit_once(' ') { (info, text) = (a.to_string(), b.to_string()); }
        }
        if self.d.is_some() && (10.0..360.0).contains(&age) { info = if age < 60.0 { fill("{} min ago", &[&format!("{age:.0}")]) } else { fill("{} h ago", &[&format!("{:.0}", age / 60.0)]) }; }
        let mut l = Img::new(TW, TH, BACKGROUND);
        l.paste(&scene_img.upscale(S), 0, 0);
        l.paste(&self.g.centered(&temp, TW, 34, WHITE, BACKGROUND), 0, SKY_H * S + 4);
        l.paste(&self.f.centered(&info, TW, 22, TEXT, BACKGROUND), 0, SKY_H * S + 38);
        l.paste(&self.f.centered(&text, TW, LH, TEXT, GROUND), 0, TH - LH);
        l
    }
}

// ---------------------------------------------------------------- Messages

/// Known apps: key, name, color, alert background and icon (C color, W white).
pub const APPS: [(&str, &str, Px, Px, &str); 2] = [
    ("whatsapp", "WhatsApp", rgb(0x25d366), rgb(0x0f3b24), "\
.....CCCCCC.....
...CCCCCCCCCC...
..CCCCCCCCCCCC..
.CCCWWCCCCCCCCC.
.CCWWWCCCCCCCCC.
CCCWWWWCCCCCCCCC
CCCWWWCCCCCCCCCC
CCCCWWCCCCCCCCCC
CCCCWWWCCCWCCCCC
CCCCCWWWCWWWCCCC
.CCCCCWWWWWWWCC.
.CCCCCCWWWWWCCC.
.CCCCCCCCCCCCC..
.CCCCCCCCCCCC...
CCCC.CCCCCC.....
CC.............."),
    ("discord", "Discord", rgb(0x7983f5), rgb(0x23274f), "\
.CCCCCCCCCCCCCC.
CCCCCCCCCCCCCCCC
CCCCCCCCCCCCCCCC
CCCCWWCCCCWWCCCC
CCCWWWWWWWWWWCCC
CCWWWWWWWWWWWWCC
CCWWWWWWWWWWWWCC
CCWWCCWWWWCCWWCC
CWWWCCWWWWCCWWWC
CWWWCCWWWWCCWWWC
CWWWWWWWWWWWWWWC
CWWWCWWWWWWCWWWC
CCWWWCCCCCCWWWCC
CCCCCCCCCCCCCCCC
CCCCCCCCCCCCCCCC
.CCCCCCCCCCCCCC."),
];
const ALERT_SECS: f64 = 12.0; // how long a message is announced, in seconds

type Notices = (Vec<(usize, u64)>, Option<Last>); // notices per app and the last one
struct Last { app: usize, from: String, ago: f64 }
/// Messaging notifications held by Windows; the PC only sends the app, how many and who the last one is from.
pub struct Messages { f: Font, stamp: Option<SystemTime>, t: f64, d: Option<Notices> }

fn icon(app: usize) -> Img {
    let mut l = Img::new(16, 16, CLEAR);
    for (y, row) in APPS[app].4.lines().enumerate() { for (x, k) in row.bytes().enumerate() {
        l.r(x as i32, y as i32, 1, 1, match k { b'C' => APPS[app].2, b'W' => WHITE, _ => continue });
    } }
    l.upscale(5)
}
fn envelope() -> Img {
    let mut l = Img::new(16, 16, CLEAR);
    l.r(0, 2, 16, 12, BORDER);
    for k in 0..7 { l.r(1 + k, 3 + k, 2, 1, GRAY); l.r(13 - k, 3 + k, 2, 1, GRAY); }
    l.upscale(5)
}
fn ago(s: f64) -> String {
    let m = s.max(0.0) as i64 / 60;
    match m { 0 => tr("now").into(), 1..=59 => fill("{} min", &[&m]), 60..=1439 => fill("{} h", &[&(m / 60)]), _ => fill("{} d", &[&(m / 1440)]) }
}

impl Messages {
    pub fn new() -> Messages { Messages { f: font::small(), stamp: None, t: 0.0, d: None } }
    pub fn load(&mut self, run: &Path) {
        let p = run.join(".messages");
        let Some(t) = mtime(&p) else { self.d = None; self.stamp = None; return };
        if self.stamp == Some(t) { return; }
        self.stamp = Some(t); self.t = seconds(t);
        let app = |v: &Value| APPS.iter().position(|a| v["app"] == a.0);
        self.d = load_json(&p).and_then(|v| {
            let apps = v["apps"].as_array()?.iter().take(APPS.len()).filter_map(|x| Some((app(x)?, x["count"].as_u64()?))).collect();
            let u = &v["last"];
            Some((apps, app(u).and_then(|a| Some(Last { app: a, from: self.f.clean(u["from"].as_str()?), ago: u["age"].as_f64()? }))))
        });
    }
    /// Only the latest message: app, sender and how many notices that app has.
    pub fn render(&self, f: i32, now: f64) -> Img {
        let (w, h) = (TW as i32, (CH * S) as i32);
        let mut l = Img::new(TW, TH, BACKGROUND);
        let age = (now - self.t).max(0.0);
        let data = self.d.as_ref().filter(|_| age < 180.0); // the PC repeats every minute
        let footer = |l: &mut Img, t: &str, c| l.paste(&self.f.centered(t, TW, LH, c, GROUND), 0, CH * S);
        let Some((apps, Some(u))) = data else {
            l.paste(&envelope(), 44, 40);
            footer(&mut l, if data.is_some() { tr("No messages") } else { tr("No data") }, GRAY);
            return l;
        };
        let (_, name, color, background, _) = APPS[u.app];
        let secs = u.ago + age; let fresh = secs < ALERT_SECS;
        if fresh { // the icon jumps and the border blinks
            l.r(0, 0, w, h, background);
            if f % 4 < 2 { l.r(0, 0, w, 6, color); l.r(0, h - 6, w, 6, color); l.r(0, 0, 6, h, color); l.r(w - 6, 0, 6, h, color); }
        }
        let y = 26 - if fresh { [0, 6, 12, 6, 0, 0][f as usize % 6] } else { 0 };
        l.paste(&icon(u.app), 44, y);
        let n = apps.iter().find(|a| a.0 == u.app).map_or(0, |a| a.1);
        if n > 1 { // how many, on the corner of the icon
            let t = self.f.strip(&if n > 99 { "99+".into() } else { n.to_string() }, 22, WHITE, RED);
            let (x, a) = (112, t.w + 12);
            l.r(x, y as i32 - 8, a as i32, 22, RED); l.paste(&t, x as usize + 6, y - 8);
        }
        let t = self.f.cut(if u.from.is_empty() { name } else { &u.from }, TW - 16);
        l.paste(&self.f.centered(&t, TW - 16, 22, WHITE, CLEAR), 8, 120);
        if fresh { footer(&mut l, tr("New message"), YELLOW); } else { footer(&mut l, &ago(secs), TEXT); }
        l
    }
}

// ---------------------------------------------------------------- PC

/// CPU and memory of the PC, and its offset from UTC.
pub struct Pc { f: Font, stamp: Option<SystemTime>, t: f64, d: Option<(f64, f64, f64)>, utc: Option<i64>, hist: Vec<f64> }
const HIST: usize = 25;

impl Pc {
    pub fn new() -> Pc { Pc { f: font::small(), stamp: None, t: 0.0, d: None, utc: None, hist: vec![] } }
    pub fn load(&mut self, run: &Path) {
        let p = run.join(".pc");
        let Some(t) = mtime(&p) else { self.d = None; self.stamp = None; return };
        if self.stamp == Some(t) { return; }
        if seconds(t) - self.t > 30.0 { self.hist.clear(); }
        self.stamp = Some(t); self.t = seconds(t);
        let v = load_json(&p).unwrap_or_default();
        self.utc = v["utc"].as_i64().or(self.utc);
        self.d = v["cpu"].as_f64().zip(v["used"].as_f64()).zip(v["total"].as_f64()).map(|((c, u), t)| (c, u, t));
        if let Some(d) = self.d { self.hist.push(d.0); if self.hist.len() > HIST { self.hist.remove(0); } }
    }
    /// Hour of the day where the PC is; the local one if it never sent anything.
    fn hour(&self, now: f64) -> i64 {
        if let Some(u) = self.utc { return (now as i64 + u * 60).rem_euclid(86400) / 3600; }
        unsafe { let mut t: libc::tm = std::mem::zeroed(); libc::localtime_r(&(now as _), &mut t); t.tm_hour as i64 }
    }
    pub fn render(&self, now: f64) -> Img {
        let mut l = Img::new(TW, TH, BACKGROUND); let wide = TW - 18;
        let d = self.d.filter(|_| now - self.t < 30.0);
        let tint = |p: f64| if p < 60.0 { GREEN } else if p < 85.0 { YELLOW } else { RED };
        let (cpu, ram) = d.map_or((0.0, 0.0), |d| (d.0, (d.1 / d.2 * 100.0).min(100.0)));
        for (y, t, p) in [(8, "CPU", cpu), (108, "RAM", ram)] {
            l.paste(&self.f.strip(t, 22, TEXT, CLEAR), 9, y);
            let v = self.f.strip(&if d.is_some() { format!("{p:.0}%") } else { "--".into() }, 22, WHITE, CLEAR);
            l.paste(&v, 9 + wide - v.w, y);
            for i in 0..HIST { // segmented bar
                l.r(9 + i as i32 * 6, y as i32 + 26, 5, 12, if d.is_some() && p >= (i as f64 + 0.5) * 4.0 { tint(p) } else { GROUND });
            }
        }
        l.r(9, 98, wide as i32 - 1, 1, BORDER);
        if d.is_some() { for (i, &c) in self.hist.iter().rev().enumerate() { // newest on the right
            let h = 2 + (c * 0.4) as i32 / 3 * 3;
            l.r(9 + (HIST - 1 - i) as i32 * 6, 98 - h, 5, h, tint(c));
        } }
        let (t, c) = match d { Some(d) => (fill("{} of {} GB", &[&format!("{:.1}", d.1), &format!("{:.0}", d.2)]), TEXT), None => (tr("PC offline").into(), GRAY) };
        l.paste(&self.f.centered(&t, TW, LH, c, GROUND), 0, CH * S);
        l
    }
}

// ---------------------------------------------------------------- Pet

const SCENE_W: usize = MUSIC_W / S; // 116 x 54 scene
const GROUND_Y: i32 = 47;
const FUR: Px = rgb(0xc4c8d4);
const STRIPE: Px = rgb(0x8389a0);
const PINK: Px = rgb(0xe89aa5);
const PUPIL: Px = rgb(0x20242c);

fn head(l: &mut Img, x: i32, y: i32, open: bool) { // 12 x 13
    l.r(x, y, 2, 1, FUR); l.r(x, y + 1, 3, 2, FUR); l.r(x + 10, y, 2, 1, FUR); l.r(x + 9, y + 1, 3, 2, FUR);
    l.r(x + 1, y + 2, 1, 1, PINK); l.r(x + 10, y + 2, 1, 1, PINK);
    l.r(x, y + 3, 12, 9, FUR); l.r(x + 1, y + 12, 10, 1, FUR);
    l.r(x + 4, y + 3, 1, 2, STRIPE); l.r(x + 7, y + 3, 1, 2, STRIPE);
    for dx in [2, 8] { if open { l.r(x + dx, y + 6, 2, 3, PUPIL); l.r(x + dx, y + 6, 1, 1, WHITE); } else { l.r(x + dx, y + 8, 2, 1, PUPIL); } }
    l.r(x + 5, y + 9, 2, 1, PINK); l.r(x + 4, y + 10, 1, 1, STRIPE); l.r(x + 7, y + 10, 1, 1, STRIPE);
}
/// Side view, 27 wide. facing_right: walking direction; step: 0 or 1, None when still.
fn cat(l: &mut Img, x: i32, facing_right: bool, step: Option<i32>, tail: i32, open: bool) {
    let y = GROUND_Y + 2;
    let mut r = |px: i32, dy: i32, w: i32, h: i32, c| l.r(if facing_right { x + px } else { x + 27 - px - w }, y + dy, w, h, c);
    r(3, -11, 3, 2, FUR); r(1 + tail, -17, 2, 4, FUR); r(2, -14, 2, 4, FUR); r(1 + tail, -18, 2, 1, STRIPE);
    for (i, px) in [5, 8, 15, 18].into_iter().enumerate() {
        let height = step.map_or(0, |p| (i as i32 + p) % 2);
        r(px + height, -5, 2, 5 - height, if i % 2 == 0 { STRIPE } else { FUR });
    }
    r(4, -12, 17, 8, FUR); r(3, -11, 1, 6, FUR);
    for px in [7, 10, 13] { r(px, -12, 1, 4, STRIPE); }
    head(l, if facing_right { x + 15 } else { x }, y - 21 + step.unwrap_or(0), open);
}
/// Front view, wearing headphones.
fn dancer(l: &mut Img, x: i32, f: i32, tint: Px) {
    let k = f / 2 % 4; let jump = [0, 2, 0, 2][k as usize]; let lean = [-1, 0, 1, 0][k as usize];
    let y = GROUND_Y + 2 - jump; let (left, right) = if k < 2 { (-7, 0) } else { (0, -7) };
    l.r(x + 11, y - 6, 4, 2, FUR); l.r(x + 14, y - 10 + jump, 2, 5, FUR); // tail
    l.r(x + 2, y - 3, 3, 3 + if k == 1 { 0 } else { jump }, FUR); l.r(x + 7, y - 3, 3, 3 + if k == 3 { 0 } else { jump }, FUR);
    l.r(x + 1, y - 12, 10, 10, FUR); l.r(x + 4, y - 10, 4, 7, WHITE);
    l.r(x - 2, y - 11 + left.max(-5), 3, 3, FUR); l.r(x - 3, y - 11 + left, 2, 4, FUR);
    l.r(x + 11, y - 11 + right.max(-5), 3, 3, FUR); l.r(x + 13, y - 11 + right, 2, 4, FUR);
    let (cx, cy) = (x + lean, y - 24);
    head(l, cx, cy, k % 2 == 0);
    l.r(cx + 2, cy + 1, 8, 1, tint); l.r(cx - 2, cy + 5, 3, 5, tint); l.r(cx + 11, cy + 5, 3, 5, tint); l.r(cx - 1, cy + 2, 1, 3, tint); l.r(cx + 12, cy + 2, 1, 3, tint);
}
fn sleeper(l: &mut Img, x: i32, f: i32) {
    let y = GROUND_Y + 2; let a = (f / 8 % 2 == 0) as i32; // breathing
    l.r(x + 2, y - 9 - a, 16, 2 + a, FUR); l.r(x, y - 7, 22, 6, FUR); l.r(x + 1, y - 1, 24, 1, STRIPE);
    for px in [5, 8, 11] { l.r(x + px, y - 9 - a, 1, 4, STRIPE); }
    head(l, x + 14, y - 13, false); l.r(x - 1, y - 3, 14, 3, STRIPE);
    for i in 0..3 {
        let k = (f / 2 + i * 6) % 18; let (zx, zy) = (x + 28 + k / 2, y - 14 - k);
        l.r(zx, zy, 4, 1, TEXT); l.r(zx + 2, zy + 1, 1, 1, TEXT); l.r(zx + 1, zy + 2, 1, 1, TEXT); l.r(zx, zy + 3, 4, 1, TEXT);
    }
}
fn umbrella(l: &mut Img, cx: i32, y: i32, height: i32) {
    l.r(cx, y, 1, height, TEXT); l.r(cx, y - 2, 1, 2, TEXT);
    for (j, w) in [5, 8, 10, 12, 13, 14].into_iter().enumerate() { l.r(cx - w, y + j as i32, w * 2 + 1, 1, RED); l.r(cx - w / 3, y + j as i32, w / 3 * 2 + 1, 1, ORANGE); }
    for k in 0..4 { l.r(cx - 14 + k * 8, y + 6, 5, 1, RED); }
}
fn landscape(kind: &str, day: bool, f: i32) -> Img {
    let clear = matches!(kind, "clear" | "partly");
    let mut im = Img::new(SCENE_W, CH, rgb(match (clear, day) { (true, true) => 0x2b5a84, (true, false) => 0x10172b, (false, true) => 0x39424d, _ => 0x1a2029 }));
    let l = &mut im; let wide = SCENE_W as i32;
    if clear && !day { for i in 0..14 { l.r(4 + i * 37 % 109, 3 + i * 11 % 27, 1, 1, if (f / 4 + i) % 5 == 0 { GRAY } else { TEXT }); } }
    if clear { sun_or_moon(l, 99, 13, day, f); }
    if kind != "clear" { // clouds drift slowly
        for (i, y) in [(0, 3), (1, 8), (2, 1)].into_iter().take(if kind == "partly" { 2 } else { 3 }) {
            let x = (f / 6 + i * 52) % (wide + 40) - 32;
            cloud(l, x, y, if clear || kind == "snow" { CLOUD } else { CLOUD_DARK }, if clear { CLOUD_DARK } else { GRAY });
        }
    }
    l.r(0, GROUND_Y, wide, CH as i32, rgb(if kind == "snow" { 0x9fb0c0 } else if day { 0x3f6b45 } else { 0x23402c }));
    l.r(0, GROUND_Y, wide, 1, rgb(if kind == "snow" { 0xecf5fb } else if day { 0x5b9160 } else { 0x33583d }));
    l.r(9, GROUND_Y - 14, 3, 15, rgb(0x6b4a35)); // tree
    for (x, y, r) in [(10, 24, 7), (5, 29, 5), (15, 29, 5)] { disc(l, x, y, r, rgb(if day { 0x4f8a57 } else { 0x2b4d35 }), None); }
    match kind {
        "rain" | "drizzle" | "storm" => {
            let (n, h) = if kind == "drizzle" { (12, 2) } else { (24, 4) };
            for i in 0..n { let y = 14 + (f * 3 + i * 17) % 36; l.r(i * 116 / n + 3 - (y - 14) / 9, y, 1, h, DROP); }
            if kind == "storm" && f % 24 < 3 && f % 24 != 1 { for i in 0..12 { l.r(72 - i / 2 + if i > 5 { 4 } else { 0 }, 14 + i, 2, 1, YELLOW); } }
        }
        "snow" => for i in 0..18 { l.r((i * 31 + rounded(2.0 * (f as f64 * 0.2 + i as f64).sin())).rem_euclid(wide), (f / 2 + i * 13) % 48, 1, 1, WHITE); },
        "fog" => for i in 0..5 { l.r(rounded(4.0 * (f as f64 * 0.1 + i as f64 * 1.6).sin()) + i % 2 * 14 - 4, 14 + i * 7, 104, 1, CLOUD_DARK); },
        _ => {}
    }
    im
}

/// A cat that dances to the music, sleeps at night and opens an umbrella when it rains.
pub struct Pet { f: Font }
impl Pet {
    pub fn new() -> Pet { Pet { f: font::small() } }
    /// None: nothing changes in this step (it only runs at full speed while dancing).
    pub fn render(&self, g: i32, now: f64, mu: &Music, cl: &Weather, pc: &Pc) -> Option<Img> {
        let playing = mu.m.as_ref().is_some_and(|m| m.playing);
        if !playing && g % 2 == 1 { return None; }
        let f = g / 2; let hour = pc.hour(now);
        let (kind, day) = match &cl.d { Some((_, t, day)) if now - cl.t < 21600.0 => (kind(t).0, *day), _ => ("clear", (7..19).contains(&hour)) };
        let mut l = landscape(kind, day, f);
        let wet = matches!(kind, "rain" | "drizzle" | "storm");
        let t = if playing {
            dancer(&mut l, 52, g, mu.art().map_or(ORANGE, |a| a.1.tint));
            for i in 0..4 { // notes
                let k = (g + i * 10) % 40; let x = if i % 2 == 0 { 40 - k / 4 } else { 72 + k / 4 }; let y = 34 - k * 3 / 4;
                let c = [YELLOW, GREEN, PINK, DROP][i as usize];
                l.r(x, y + 4, 3, 2, c); l.r(x + 2, y, 1, 5, c); l.r(x + 3, y, 2, 2, c);
            }
            if wet { umbrella(&mut l, 58, 14, 6); }
            tr("Dancing")
        } else if !(7..22).contains(&hour) {
            sleeper(&mut l, 46, f);
            if wet { umbrella(&mut l, 57, 20, 24); }
            tr("Sleeping")
        } else { // walks back and forth, resting at each end
            let (trip, rest) = (54, 20); let k = f % (2 * (trip + rest)); let back = k >= trip + rest; let k = k % (trip + rest);
            let walks = k < trip; let moved = k.min(trip); let x = if back { 80 - moved } else { 26 + moved };
            cat(&mut l, x, !back, walks.then_some(f % 2), f / 3 % 2, f % 13 != 0);
            if wet { umbrella(&mut l, x + if back { 6 } else { 21 }, 16, 12); }
            if wet { tr("Under the umbrella") } else if walks { tr("Strolling") } else { tr("Resting") }
        };
        let mut r = l.upscale(S); let mut tile = Img::new(MUSIC_W, TH, GROUND); tile.paste(&r, 0, 0);
        r = self.f.centered(t, MUSIC_W, LH, TEXT, GROUND); tile.paste(&r, 0, CH * S);
        Some(tile)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn pc_hour() {
        let mut p = super::Pc::new(); p.utc = Some(-420);
        assert_eq!((p.hour(1_700_000_000.0), p.hour(3600.0)), (15, 18));
    }
    #[test]
    fn app_icons_are_square() { for a in super::APPS { assert!(a.4.lines().count() == 16 && a.4.lines().all(|l| l.len() == 16), "{}", a.0); } }
    #[test]
    fn icons() {
        for (t, i) in [("Soleado", "clear"), ("Mayormente despejado", "partly"), ("Mayormente nublado", "cloudy"), ("Tormentas eléctricas aisladas", "storm"),
                       ("Lluvia ligera", "rain"), ("Mostly sunny", "partly"), ("Haze", "fog"), ("구름 많음", "cloudy"), ("맑음", "clear"), ("소나기", "rain"), ("", "cloudy")] { assert_eq!(super::kind(t).0, i, "{t}"); }
    }
}
