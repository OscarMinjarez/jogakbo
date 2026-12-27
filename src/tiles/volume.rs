//! Two sliders: the volume of the PC and that of the program that plays.
//! It shows up when the PC sends the levels (computer/mixer.rs).
use super::{draw_footer, load_json, modified, new_tile, seconds, LINE_HEIGHT};
use crate::graphics::{font, theme, Font, Image, Span, CLEAR, FOOTER_HEIGHT};
use crate::input::{Command, Key};
use crate::lang::tr;
use crate::tiles::custom::Change;
use serde_json::Value;
use std::rc::Rc;
use std::{path::Path, time::SystemTime};

const EXPIRE_SECONDS: f64 = 30.0;
/// After changing something here, what arrives for this long is from before.
const SETTLE_SECONDS: f64 = 1.0;
const MAX_LEVELS: usize = 2;

/// One segment for each 5 %.
const SEGMENTS: i32 = 20;
const STEP_PERCENT: u8 = 5;
const BAR_X: i32 = 14;
const BAR_TOP: i32 = 34; // inside its row
const BAR_SPACE: i32 = 46; // what the row has besides the bar
const PERCENT_WIDTH: i32 = 108; // touching it mutes

struct Level {
    name: String,
    percent: u8,
    muted: bool,
}

impl Level {
    fn from_json(data: &Value) -> Option<Level> {
        Some(Level {
            name: data["name"].as_str()?.into(),
            percent: data["level"].as_f64()?.clamp(0.0, 100.0) as u8,
            muted: data["mute"] == true,
        })
    }
}

pub struct Volume {
    font: Rc<Font>,
    span: Span,
    stamp: Option<SystemTime>,
    levels: Vec<Level>,
    chosen: usize,
    ignore_until: f64,
}

impl Volume {
    pub fn new() -> Volume {
        Volume {
            font: font::small(),
            span: Span::new(2, 1),
            stamp: None,
            levels: vec![],
            chosen: 0,
            ignore_until: 0.0,
        }
    }

    pub fn load(&mut self, run: &Path, now: f64) {
        if now < self.ignore_until {
            return;
        }
        let path = run.join(".volumes");
        let stamp = modified(&path).filter(|&stamp| now - seconds(stamp) <= EXPIRE_SECONDS);
        if self.stamp == stamp {
            return;
        }
        if stamp.is_none() {
            self.levels.clear();
        } else {
            let Some(data) = load_json(&path) else { return };
            let levels = data["volumes"].as_array().into_iter().flatten();
            self.levels = levels.filter_map(Level::from_json).take(MAX_LEVELS).collect();
        }
        self.stamp = stamp;
        self.chosen = self.chosen.min(self.levels.len().saturating_sub(1));
    }

    pub fn is_visible(&self) -> bool {
        !self.levels.is_empty()
    }

    pub fn press_key(&mut self, key: Key, now: f64) -> Option<Command> {
        let percent = self.levels.get(self.chosen)?.percent;
        match key {
            Key::Up => self.chosen = 0,
            Key::Down => self.chosen = self.levels.len() - 1,
            Key::More => {
                return self.set((percent / STEP_PERCENT * STEP_PERCENT + STEP_PERCENT).min(100), now)
            }
            Key::Less => {
                return self.set((percent.div_ceil(STEP_PERCENT) * STEP_PERCENT).saturating_sub(5), now)
            }
            Key::Mute => return self.toggle_mute(now),
            _ => {}
        }
        None
    }

    /// The volume of the PC, whichever slider is chosen.
    pub fn change(&mut self, change: Change, now: f64) -> Option<Command> {
        let chosen = std::mem::replace(&mut self.chosen, 0);
        let key = match change {
            Change::Up => Key::More,
            Change::Down => Key::Less,
            Change::Mute => Key::Mute,
        };
        let command = self.press_key(key, now);
        self.chosen = chosen;
        command
    }

    /// Takes the slider under a point, if there is one.
    pub fn grab(&mut self, y: i32) -> bool {
        let Some(row) = self.row_at(y) else { return false };
        if y % self.row_height() < BAR_TOP - 6 {
            return false;
        }
        self.chosen = row;
        true
    }

    /// Moves the slider that was taken to this point.
    pub fn slide(&mut self, x: i32, now: f64) -> Option<Command> {
        let width = self.segment_width();
        let segments = (x - BAR_X + width / 2).div_euclid(width).clamp(0, SEGMENTS);
        self.set(segments as u8 * STEP_PERCENT, now)
    }

    /// A touch outside the sliders chooses a row or, on the percentage, mutes it.
    pub fn tap(&mut self, x: i32, y: i32, now: f64) -> Option<Command> {
        self.chosen = self.row_at(y)?;
        let on_percent = x >= self.span.width() as i32 - PERCENT_WIDTH.min(self.span.width() as i32 / 2);
        if on_percent {
            self.toggle_mute(now)
        } else {
            None
        }
    }

    fn set(&mut self, percent: u8, now: f64) -> Option<Command> {
        let level = self.levels.get_mut(self.chosen)?;
        self.ignore_until = now + SETTLE_SECONDS;
        if level.percent == percent && !level.muted {
            return None;
        }
        level.percent = percent;
        level.muted &= percent == 0;
        Some(Command::Level(level.name.clone(), percent))
    }

    fn toggle_mute(&mut self, now: f64) -> Option<Command> {
        let level = self.levels.get_mut(self.chosen)?;
        self.ignore_until = now + SETTLE_SECONDS;
        level.muted = !level.muted;
        Some(Command::Mute(level.name.clone(), level.muted))
    }

    fn row_at(&self, y: i32) -> Option<usize> {
        let row = usize::try_from(y.div_euclid(self.row_height())).ok()?;
        (row < self.levels.len()).then_some(row)
    }

    fn row_height(&self) -> i32 {
        ((self.span.height() - FOOTER_HEIGHT) / MAX_LEVELS) as i32 - 3
    }

    fn segment_width(&self) -> i32 {
        (self.span.width() as i32 - 2 * BAR_X) / SEGMENTS
    }

    /// None if the PC does not send the levels.
    pub fn render(&mut self, span: Span) -> Option<Image> {
        self.span = span;
        let chosen = self.levels.get(self.chosen)?;
        let mut tile = new_tile(span);
        for (row, level) in self.levels.iter().enumerate() {
            self.draw_level(&mut tile, level, row as i32 * self.row_height(), row == self.chosen);
        }
        draw_footer(&mut tile, &self.font, tr(if chosen.muted { "Muted" } else { "Volume" }), theme().text);
        Some(tile)
    }

    fn draw_level(&self, tile: &mut Image, level: &Level, top: i32, chosen: bool) {
        let color = if chosen { theme().bright } else { theme().text };
        let (left, text_top) = (BAR_X as usize, top as usize + 8);
        let percent = if level.muted { "--".to_string() } else { format!("{}%", level.percent) };
        let percent = self.font.line(&percent, LINE_HEIGHT, color, CLEAR);
        let name = self.font.cut(&self.font.clean(&level.name), tile.width - 3 * left - percent.width);
        tile.paste(&self.font.line(&name, LINE_HEIGHT, color, CLEAR), left, text_top);
        tile.paste(&percent, tile.width - left - percent.width, text_top);

        let lit = match (level.muted, chosen) {
            (true, _) => theme().gray,
            (_, true) => theme().accent,
            _ => theme().green,
        };
        let (width, height) = (self.segment_width(), self.row_height() - BAR_SPACE);
        if theme().is_smooth {
            let (x, y, whole) = (BAR_X, top + BAR_TOP, SEGMENTS * width);
            tile.pill(x, y, whole, height, theme().border);
            if level.percent > 0 {
                tile.pill(x, y, (whole * i32::from(level.percent) / 100).max(height), height, lit);
            }
            return;
        }
        for segment in 0..SEGMENTS {
            let is_lit = i32::from(level.percent) >= segment * i32::from(STEP_PERCENT) + 3;
            let gap = if width > 8 { 3 } else { 1 };
            let color = if is_lit { lit } else { theme().border };
            tile.rect(BAR_X + segment * width, top + BAR_TOP, width - gap, height, color);
        }
    }
}
