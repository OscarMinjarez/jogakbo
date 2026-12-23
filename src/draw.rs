//! Images, colors and the scenes of the Claude mascot.

/// Pixel 0xAARRGGBB; 0 is transparent.
pub type Px = u32;
pub const fn rgb(h: u32) -> Px { 0xff00_0000 | h }

pub const CLEAR: Px = 0;
pub const BLACK: Px = rgb(0x000000);
pub const EMPTY: Px = rgb(0x0e0e0e);
pub const BACKGROUND: Px = rgb(0x191919);
pub const GROUND: Px = rgb(0x303030);
pub const BORDER: Px = rgb(0x404040);
pub const ORANGE: Px = rgb(0xd97757);
const SHADE: Px = rgb(0xbf694d);
const EYE: Px = BLACK;
pub const WHITE: Px = rgb(0xecf5fb);
const ICE: Px = rgb(0xc2d9ef);
pub const GRAY: Px = rgb(0x707070);
pub const TEXT: Px = rgb(0xc9c5bd);
pub const GREEN: Px = rgb(0x7fb77e);
pub const YELLOW: Px = rgb(0xf2c14e);
pub const RED: Px = rgb(0xe0564a);
const BLUE: Px = rgb(0x6a9bcc);

pub const TW: usize = 168; // tile
pub const TH: usize = 183;
pub const PAD: usize = 16; // minimum margin
pub const GAP: usize = 12; // gap between tiles
pub const S: usize = 3; // real pixels per art pixel
pub const CW: usize = TW / S; // scene; the text goes below
pub const CH: usize = 54;
pub const LH: usize = TH - CH * S;
const FLOOR: i32 = 49;

#[derive(Clone, PartialEq)]
pub struct Img { pub w: usize, pub h: usize, pub px: Vec<Px> }

impl Img {
    pub fn new(w: usize, h: usize, c: Px) -> Img { Img { w, h, px: vec![c; w * h] } }
    pub fn row(&self, y: usize) -> &[Px] { &self.px[y * self.w..(y + 1) * self.w] }
    /// Filled rectangle; whatever falls outside is clipped.
    pub fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: Px) {
        let (x0, x1) = (x.max(0), (x + w).min(self.w as i32));
        if x1 <= x0 { return; }
        for y in y.max(0)..(y + h).min(self.h as i32) {
            let o = y as usize * self.w;
            self.px[o + x0 as usize..o + x1 as usize].fill(c);
        }
    }
    /// Copies another image on top, skipping its transparent pixels.
    pub fn paste(&mut self, other: &Img, x: usize, y: usize) {
        for j in 0..other.h.min(self.h.saturating_sub(y)) {
            let n = other.w.min(self.w.saturating_sub(x));
            let d = &mut self.px[(y + j) * self.w + x..][..n];
            for (d, &c) in d.iter_mut().zip(other.row(j)) { if c != CLEAR { *d = c; } }
        }
    }
    pub fn upscale(&self, n: usize) -> Img {
        let mut r = Vec::with_capacity(self.px.len() * n * n);
        for y in 0..self.h * n { for x in 0..self.w * n { r.push(self.px[y / n * self.w + x / n]); } }
        Img { w: self.w * n, h: self.h * n, px: r }
    }
    pub fn png(&self) -> Vec<u8> {
        let mut d = Vec::with_capacity(self.h * (1 + 3 * self.w));
        for y in 0..self.h {
            d.push(0);
            for p in self.row(y) { d.extend_from_slice(&p.to_be_bytes()[1..]); }
        }
        let mut s = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut chunk = |t: &[u8], d: &[u8]| {
            let i = s.len() + 4;
            s.extend_from_slice(&(d.len() as u32).to_be_bytes());
            s.extend_from_slice(t); s.extend_from_slice(d);
            let mut c = !0u32;
            for &b in &s[i..] { c ^= b as u32; for _ in 0..8 { c = c >> 1 ^ (0xedb8_8320 & (c & 1).wrapping_neg()); } }
            s.extend_from_slice(&(!c).to_be_bytes());
        };
        let mut header = [(self.w as u32).to_be_bytes(), (self.h as u32).to_be_bytes()].concat();
        header.extend_from_slice(&[8, 2, 0, 0, 0]);
        chunk(b"IHDR", &header);
        chunk(b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&d, 6));
        chunk(b"IEND", b"");
        s
    }
}

const SNOWMAN: &str = "\
.........BBBWWWW........
.........BBBWWWWB.......
........BBBBWWWWWB......
......BBBWWWWWWWWWW.....
......BBBWDDWWWWDDW.....
......BBBWDDWWWWDDW.....
......BWWWWWWWWWWWW.....
......BBBWWWWWWWWWW.....
.......BBWWWWWWWWB......
.......BBBWWWWWBBB......
......BBWBBBBBBWWB......
......BWWWWWWWWWWB......
......BWWWWWWWWWWWW.....
.....BBWWWWWWWWWWWWW....
.....BBBWWWWWWWWWWWW....
.....BBBBWWWWWWWWWWWB...
.....BBBBWWWWWWWWWWWB...
.....BBBBWWWWWWWWWWWB...
.....BBBBWWWWWWWWWWWB...
...BBBBBBWWWWWWWWWWBB...
...BBBBBBBBBWWWWBBBBB...
...BBBBBBBBBWWWWBBBBB...
...BBBBBBBBBBBBBBBWWWW..
..BBBBWWWWWWWWWWWWWWWW..
..BBBBWWWWWWWWWWWWWWWW..
..BBBBWWWWWWWWWWWWWWWW..
..BBBBWWWWWWWWWWWWWWWWB.
..BBBBWWWWWWWWWWWWWWWWW.
BBBBBBBWWWWWWWWWWWWWWWW.
BBBBBBBBBBWWWWWWWWWWWWW.
BBBBBBBBBBBWWWWWWWWWWWWB
.BBBBBBBBBBBBBBBBBBBBBBB";

#[derive(Clone, Copy, PartialEq)]
enum Eyes { Open, Closed, Happy, Cross }

/// look: -1, 0, 1. left/right: arm height. y: jump height.
#[derive(Clone, Copy)]
struct Pose { y: i32, look: i32, eyes: Eyes, left: i32, right: i32 }
const IDLE: Pose = Pose { y: 0, look: 0, eyes: Eyes::Open, left: 0, right: 0 };

/// x = left edge of the body (24x18)
fn claude(l: &mut Img, x: i32, p: Pose) {
    let t = FLOOR - 24 - p.y;
    l.r(x - 6, t + 7 - p.left, 6, 6, ORANGE);
    l.r(x + 24, t + 7 - p.right, 6, 6, ORANGE);
    l.r(x, t, 24, 18, ORANGE);
    l.r(x + 21, t, 3, 18, SHADE);
    l.r(x + 27, t + 7 - p.right, 3, 6, SHADE);
    for dx in [0, 6, 15, 21] { l.r(x + dx, t + 18, 3, 6, if dx == 21 { SHADE } else { ORANGE }); }
    for dx in [4, 17] {
        let (ex, ey) = (x + dx + p.look * 3, t + 5);
        match p.eyes {
            Eyes::Open => l.r(ex, ey, 3, 3, EYE),
            Eyes::Closed => l.r(ex, ey + 2, 3, 1, EYE),
            Eyes::Happy => { l.r(ex, ey + 1, 1, 2, EYE); l.r(ex + 1, ey, 1, 1, EYE); l.r(ex + 2, ey + 1, 1, 2, EYE); }
            Eyes::Cross => for k in 0..3 { l.r(ex + k, ey + k, 1, 1, EYE); l.r(ex + 2 - k, ey + k, 1, 1, EYE); },
        }
    }
}

fn monitor(l: &mut Img, what: &str, f: i32) {
    let (x, y) = (38, 27);
    l.r(x, y, 18, 16, BORDER); l.r(x + 1, y + 1, 16, 14, BLACK);
    l.r(x + 7, y + 16, 4, 4, BORDER); l.r(x + 4, y + 20, 10, 2, BORDER);
    match what {
        "writing" => {
            let n = f % 28;
            for (j, (w, c)) in [(9, BLUE), (12, ORANGE), (7, GREEN), (11, TEXT)].into_iter().enumerate() {
                let j = j as i32;
                l.r(x + 2 + j % 2 * 2, y + 3 + j * 3, w.min(n * 2 - j * 12).max(0), 1, c);
            }
        }
        "reading" => for (j, w) in [12, 10, 12, 7].into_iter().enumerate() {
            let j = j as i32; l.r(x + 3, y + 3 + j * 3, w, 1, if f / 3 % 4 == j { TEXT } else { GRAY });
        },
        "running" => {
            for k in 0..3 { l.r(x + 3 + k, y + 4 + k, 1, 1, GREEN); l.r(x + 3 + k, y + 8 - k, 1, 1, GREEN); }
            if f % 4 < 2 { l.r(x + 8, y + 8, 4, 1, GREEN); }
            l.r(x + 3, y + 11, 1 + f % 12, 1, GRAY);
        }
        "web" => {
            for (j, w) in [4, 8, 10, 10, 10, 10, 8, 4].into_iter().enumerate() { l.r(x + 9 - w / 2, y + 4 + j as i32, w, 1, BLUE); }
            l.r(x + 4, y + 7, 10, 1, WHITE); l.r(x + 5 + f % 8, y + 5, 1, 6, WHITE);
        }
        "agents" => for i in 0..2 {
            let (b, x) = ((f / 2 + i) % 2, x + i * 7);
            l.r(x + 3, y + 6 - b, 5, 4, ORANGE);
            l.r(x + 3, y + 10 - b, 1, 2, ORANGE); l.r(x + 7, y + 10 - b, 1, 2, ORANGE);
            l.r(x + 4, y + 7 - b, 1, 1, EYE); l.r(x + 6, y + 7 - b, 1, 1, EYE);
        },
        _ => for k in 0..3 { l.r(x + 4 + k * 4, y + 7, 2, 2, if f % 3 == k { ORANGE } else { GRAY }); },
    }
}

pub fn is_work(e: &str) -> bool { matches!(e, "writing" | "reading" | "running" | "web" | "agents" | "working") }

pub fn scene(state: &str, f: i32) -> Img {
    let mut l = Img::new(CW, CH, BACKGROUND);
    l.r(0, FLOOR, CW as i32, CH as i32 - FLOOR, GROUND); l.r(0, FLOOR, CW as i32, 1, BORDER);
    let blink = if f % 23 == 0 { Eyes::Closed } else { Eyes::Open };
    match state {
        "ready" | "asleep" => {
            if state == "ready" { claude(&mut l, 26, Pose { look: -1, eyes: blink, ..IDLE }); } else {
                claude(&mut l, 26, Pose { look: -1, eyes: Eyes::Closed, ..IDLE });
                for i in 0..2 {
                    let a = (f / 2 + i * 5) % 10; let (x, y) = (44 + a / 3, 21 - a - i);
                    l.r(x, y, 4, 1, GRAY); l.r(x + 2, y + 1, 1, 1, GRAY); l.r(x + 1, y + 2, 1, 1, GRAY); l.r(x, y + 3, 4, 1, GRAY);
                }
            }
            let height = SNOWMAN.lines().count() as i32;
            for (j, row) in SNOWMAN.lines().enumerate() { for (i, k) in row.bytes().enumerate() {
                let c = match k { b'W' => WHITE, b'B' => ICE, b'D' => GRAY, _ => continue };
                l.r(2 + i as i32, FLOOR - height + j as i32, 1, 1, c);
            } }
        }
        "thinking" | "compacting" => {
            claude(&mut l, 12, Pose { look: f / 8 % 3 - 1, eyes: blink, ..IDLE });
            l.r(31, 7, 21, 11, BORDER); l.r(32, 6, 19, 13, BORDER); l.r(33, 20, 3, 2, BORDER);
            for k in 0..3 { let up = (f % 4 == k) as i32; l.r(35 + k * 5, 11 - up, 3, 3, if up == 1 { ORANGE } else { GRAY }); }
        }
        "waiting" => {
            let (a, b) = if f % 2 == 1 { (5, 2) } else { (2, 5) };
            claude(&mut l, 16, Pose { y: [0, 2, 4, 2][f as usize % 4], left: a, right: b, ..IDLE });
            l.r(26, 3, 4, 10, YELLOW); l.r(26, 15, 4, 3, YELLOW);
        }
        "done" => {
            claude(&mut l, 16, Pose { y: [0, 3, 4, 2, 0, 0][f as usize % 6], eyes: Eyes::Happy, left: 6, right: 6, ..IDLE });
            for k in 0..3 { l.r(21 + k * 2, 10 + k * 2, 3, 2, GREEN); }
            for k in 0..5 { l.r(27 + k * 2, 12 - k * 2, 3, 2, GREEN); }
        }
        "error" => {
            claude(&mut l, 16, Pose { eyes: Eyes::Cross, left: -3, right: -3, ..IDLE });
            for k in 0..8 { l.r(24 + k, 7 + k, 2, 1, RED); l.r(31 - k, 7 + k, 2, 1, RED); }
        }
        _ => {
            let typing = if matches!(state, "writing" | "running" | "working") { f % 2 } else { f / 4 % 2 };
            claude(&mut l, 7, Pose { look: 1, eyes: blink, right: typing * 2, left: (1 - typing) * 2, ..IDLE });
            monitor(&mut l, state, f);
        }
    }
    l
}
