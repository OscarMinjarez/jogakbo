//! The microphone of the PC: whether it is being used and whether it is muted.
//! It shows up when the PC sends it (computer/microphone.rs).
use super::{draw_footer, load_json, modified, new_tile, seconds};
use crate::graphics::{font, Font, Image, Pixel, Span, CLEAR, GRAY, GREEN, RED, TEXT, WHITE};
use crate::input::Command;
use crate::lang::tr;
use std::{path::Path, time::SystemTime};

/// Without news for this long nothing is shown: it could be wrong.
const EXPIRE_SECONDS: f64 = 30.0;
const ICON_WIDTH: usize = 16;
const ICON_SCALE: usize = 6;

/// M: the microphone, S: its shine.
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
}

pub struct Mic {
    font: Font,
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
            Some(State { muted: data["muted"].as_bool()?, in_use: data["in_use"].as_bool()? })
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
    pub fn render(&self, span: Span, step: i32) -> Option<Image> {
        let state = self.state?;
        let (text, color) = match state {
            State { muted: true, .. } => (tr("Mic muted"), RED),
            State { in_use: true, .. } => (tr("Mic in use"), GREEN),
            _ => (tr("Mic not in use"), GRAY),
        };
        let mut tile = new_tile(span);
        let scale = ICON_SCALE * span.columns.min(span.rows);
        let icon = draw_icon(state, color, step).upscale(scale);
        let (x, y) = ((tile.width - icon.width) / 2, (span.footer_top().saturating_sub(icon.height)) / 2);
        tile.paste(&icon, x, y);
        draw_footer(&mut tile, &self.font, text, if state.muted || state.in_use { color } else { TEXT });
        Some(tile)
    }
}

/// Muted it is crossed out; in use, waves come out of it.
fn draw_icon(state: State, color: Pixel, step: i32) -> Image {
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
    } else if state.in_use {
        for wave in 0..=(step / 2 % 3) - 1 {
            let (distance, length) = (wave * 2, 4 + wave * 2);
            let top = 4 - length / 2;
            icon.rect(SIDE + 1 - distance, top, 1, length, color);
            icon.rect(SIDE + ICON_WIDTH as i32 - 2 + distance, top, 1, length, color);
        }
    }
    icon
}
