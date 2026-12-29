//! The microphone of the PC: whether it is being used, how loud, and whether it is muted.
//! It shows up when the PC sends it (computer/microphone.rs).
use super::{draw_footer, load_json, modified, new_tile, seconds};
use crate::graphics::{font, icon, mix, theme, Font, Image, Pixel, Span, CLEAR, WHITE};
use crate::input::Command;
use crate::lang::tr;
use std::rc::Rc;
use std::{path::Path, time::SystemTime};

/// Without news for this long nothing is shown: it could be wrong.
const EXPIRE_SECONDS: f64 = 30.0;
const ICON_WIDTH: usize = 16;
const ICON_SCALE: usize = 6;

/// M: the microphone, S: its shine. The first rows are the part that is filled with sound.
const CAPSULE_ROWS: i32 = 9;
const MAX_LEVEL: i32 = 10;
const CAPSULE_X: i32 = 5;
const CAPSULE_WIDTH: i32 = 6;
const MICROPHONE: &str = "\
......MMMM......
.....MMMMMM.....
.....MSMMMM.....
.....MSMMMM.....
.....MSMMMM.....
...M.MMMMMM.M...
...M.MMMMMM.M...
...M.MMMMMM.M...
...M..MMMM..M...
....M......M....
.....MMMMMM.....
.......MM.......
.......MM.......
.....MMMMMM.....";

#[derive(Clone, Copy, PartialEq, Debug)]
struct State {
    muted: bool,
    /// Some program is listening.
    in_use: bool,
    /// How loud it is, from 0 to 10, if the PC says it.
    level: Option<i32>,
}

pub struct Mic {
    font: Rc<Font>,
    stamp: Option<SystemTime>,
    state: Option<State>,
}

impl Mic {
    pub fn new() -> Mic {
        Mic { font: font::small(), stamp: None, state: None }
    }

    pub fn load(&mut self, run: &Path, now: f64) {
        let path = run.join(".mic");
        let stamp = modified(&path).filter(|&stamp| now - seconds(stamp) <= EXPIRE_SECONDS);
        if self.stamp == stamp {
            return;
        }
        self.stamp = stamp;
        self.state = stamp.and_then(|_| load_json(&path)).and_then(|data| {
            let level = data["level"].as_i64().map(|level| level as i32);
            Some(State { muted: data["muted"].as_bool()?, in_use: data["in_use"].as_bool()?, level })
        });
    }

    pub fn is_visible(&self) -> bool {
        self.state.is_some()
    }

    /// The change is seen when the PC confirms it.
    pub fn tap(&self) -> Option<Command> {
        Some(Command::Microphone { muted: !self.state?.muted })
    }

    /// None if the PC does not send it.
    pub fn render(&self, span: Span) -> Option<Image> {
        let state = self.state?;
        let (text, color) = match state {
            State { muted: true, .. } => (tr("Mic muted"), theme().red),
            State { in_use: true, .. } => (tr("Mic in use"), theme().green),
            _ => (tr("Mic not in use"), theme().gray),
        };
        let mut tile = new_tile(span);
        let scale = ICON_SCALE * span.columns.min(span.rows);
        let smooth = draw_smooth_icon(state, color, scale);
        let icon = smooth.unwrap_or_else(|| draw_icon(state, color).upscale(scale));
        let (x, y) = ((tile.width - icon.width) / 2, (span.footer_top().saturating_sub(icon.height)) / 2);
        tile.paste(&icon, x, y);
        draw_footer(
            &mut tile,
            &self.font,
            text,
            if state.muted || state.in_use { color } else { theme().text },
        );
        Some(tile)
    }
}

/// Muted it is crossed out; in use, waves come out of it: as many as the voice is loud.
fn draw_icon(state: State, color: Pixel) -> Image {
    const SIDE: i32 = 4; // room for the waves
    let height = MICROPHONE.lines().count();
    let mut icon = Image::new(ICON_WIDTH + 2 * SIDE as usize, height, CLEAR);
    icon.letters(SIDE, 0, MICROPHONE, |letter| match letter {
        b'M' => Some(color),
        b'S' => Some(WHITE),
        _ => None,
    });
    if state.muted {
        for i in 0..height as i32 {
            icon.rect(SIDE + i, i, 3, 1, WHITE);
        }
        return icon;
    }
    if !state.in_use {
        return icon;
    }
    if let Some(level) = state.level {
        // it fills up from the bottom; its outline keeps the shape
        let empty = CAPSULE_ROWS - (level.clamp(0, MAX_LEVEL) * CAPSULE_ROWS + MAX_LEVEL / 2) / MAX_LEVEL;
        for y in 0..empty {
            for x in 0..CAPSULE_WIDTH {
                let at = (y as usize) * icon.width + (SIDE + CAPSULE_X + x) as usize;
                if icon.pixels[at] != CLEAR {
                    icon.pixels[at] = silent(color);
                }
            }
        }
    }
    for wave in 0..waves(state) {
        let (distance, length) = (wave * 2, 4 + wave * 2);
        let top = 4 - length / 2;
        icon.rect(SIDE + 1 - distance, top, 1, length, color);
        icon.rect(SIDE + ICON_WIDTH as i32 - 2 + distance, top, 1, length, color);
    }
    icon
}

/// The part of the microphone that the voice does not reach.
fn silent(color: Pixel) -> Pixel {
    mix(color, theme().ground, 45)
}

/// None in silence, nor if the PC does not say how loud it is.
fn waves(state: State) -> i32 {
    match state.level {
        _ if state.muted || !state.in_use => 0,
        Some(level) => (level + 2) / 4,
        None => 0,
    }
}

/// The same with the icon of the smooth themes, if this is one.
fn draw_smooth_icon(state: State, color: Pixel, scale: usize) -> Option<Image> {
    // where its capsule is, in the units of the icon
    const UNITS: usize = 256;
    const CAPSULE: (std::ops::Range<usize>, std::ops::Range<usize>) = (80..176, 16..176);
    let side = 18 * scale;
    let name = if state.muted { "muted" } else { "mic" };
    let mut microphone = icon(name, side, color)?;
    if let Some(level) = state.level.filter(|_| state.in_use && !state.muted) {
        // it fills up from the bottom
        let empty = CAPSULE.1.len() * (MAX_LEVEL - level.clamp(0, MAX_LEVEL)) as usize / MAX_LEVEL as usize;
        let silent = silent(color) & 0xff_ffff;
        for y in CAPSULE.1.start * side / UNITS..(CAPSULE.1.start + empty) * side / UNITS {
            for x in CAPSULE.0.start * side / UNITS..CAPSULE.0.end * side / UNITS {
                let pixel = &mut microphone.pixels[y * side + x];
                if *pixel != CLEAR {
                    *pixel = *pixel & 0xff << 24 | silent;
                }
            }
        }
    }
    let mut image = Image::new((ICON_WIDTH + 8) * scale, side, CLEAR);
    image.paste(&microphone, (image.width - side) / 2, 0);
    for wave in 0..waves(state) {
        let unit = scale as i32;
        let (distance, length) = ((wave * 9 + 2) * unit / 6, (4 + wave * 2) * unit);
        let (x, y) =
            (image.width as i32 / 2 - 8 * unit + unit / 2 - distance, side as i32 * 3 / 8 - length / 2);
        for x in [x, image.width as i32 - x - unit * 2 / 3] {
            image.pill(x, y, unit * 2 / 3, length, color);
        }
    }
    Some(image)
}

#[test]
fn a_louder_voice_lights_more() {
    let lit = |level| {
        let icon = draw_icon(State { muted: false, in_use: true, level: Some(level) }, theme().green);
        icon.pixels.iter().filter(|&&pixel| pixel == theme().green).count()
    };
    assert!((0..MAX_LEVEL).all(|level| lit(level) <= lit(level + 1)));
    assert_eq!(
        [None, Some(0), Some(1), Some(2)].map(|level| waves(State { muted: false, in_use: true, level })),
        [0, 0, 0, 1]
    );
    assert!(lit(0) < lit(3) && lit(3) < lit(6) && lit(6) < lit(MAX_LEVEL));
}
