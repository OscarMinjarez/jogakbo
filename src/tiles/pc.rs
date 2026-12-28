//! CPU and memory of the PC.
use super::{draw_footer, load_json, modified, new_tile, seconds, LINE_HEIGHT};
use crate::graphics::{font, theme, Font, Image, Pixel, Span, CLEAR};
use crate::lang::{fill, tr};
use std::path::Path;
use std::rc::Rc;
use std::time::{Instant, SystemTime};

const EXPIRE_SECONDS: f64 = 30.0;
/// The first day of 1970, from Sunday.
const THURSDAY: i64 = 4;
const MARGIN: usize = 9;
/// Of each segment of the bars, with the space after it.
const SEGMENT_WIDTH: usize = 6;
/// Enough for the widest tile.
const HISTORY_LENGTH: usize = 250;

struct Usage {
    cpu: f64,
    /// Memory, in GB.
    used: f64,
    total: f64,
}

pub struct Pc {
    font: Rc<Font>,
    stamp: Option<SystemTime>,
    received: f64,
    usage: Option<Usage>,
    /// Minutes of difference with UTC.
    utc_offset: Option<i64>,
    cpu_history: Vec<f64>,
    /// Minutes since somebody used the keyboard or the mouse.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    idle: f64,
    /// Before anything arrives, the time counts from here.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    opened: Instant,
}

impl Pc {
    pub fn new() -> Pc {
        Pc {
            font: font::small(),
            stamp: None,
            received: 0.0,
            usage: None,
            utc_offset: None,
            cpu_history: vec![],
            idle: 0.0,
            opened: Instant::now(),
        }
    }

    pub fn load(&mut self, run: &Path) {
        let path = run.join(".pc");
        let Some(stamp) = modified(&path) else {
            self.usage = None;
            self.stamp = None;
            return;
        };
        if self.stamp == Some(stamp) {
            return;
        }
        if seconds(stamp) - self.received > EXPIRE_SECONDS {
            self.cpu_history.clear();
        }
        self.stamp = Some(stamp);
        self.received = seconds(stamp);
        let data = load_json(&path).unwrap_or_default();
        self.utc_offset = data["utc"].as_i64().or(self.utc_offset);
        let number = |name: &str| data[name].as_f64();
        self.idle = number("idle").unwrap_or(0.0);
        self.usage =
            (|| Some(Usage { cpu: number("cpu")?, used: number("used")?, total: number("total")? }))();
        if let Some(usage) = &self.usage {
            self.cpu_history.push(usage.cpu);
            if self.cpu_history.len() > HISTORY_LENGTH {
                self.cpu_history.remove(0);
            }
        }
    }

    /// Since the PC sent something or, unless it is in use without touching it, since somebody
    /// touched it.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn minutes_alone(&self, now: f64, is_in_use: bool) -> f64 {
        let silence = silence(now - self.received, self.opened.elapsed().as_secs_f64()) / 60.0;
        if is_in_use {
            silence
        } else {
            silence + self.idle
        }
    }

    /// Hour of the day where the PC is; the local one if it never sent anything.
    pub fn hour(&self, now: f64) -> i64 {
        self.clock(now).1 / 60
    }

    /// The same as days since the first one of 1970.
    pub fn day(&self, now: f64) -> i64 {
        let minutes = (now as i64).div_euclid(60) + self.utc_offset.unwrap_or(0);
        let day = minutes.div_euclid(24 * 60);
        if self.utc_offset.is_some() {
            return day;
        }
        // that of this device can be the one before or after
        let weekday = self.clock(now).0;
        (day - 1..=day + 1).find(|day| (day + THURSDAY).rem_euclid(7) == weekday).unwrap_or(day)
    }

    /// The same as day of the week, from Sunday, and minutes of the day.
    pub fn clock(&self, now: f64) -> (i64, i64) {
        match self.utc_offset {
            Some(offset) => {
                let minutes = (now as i64).div_euclid(60) + offset;
                let day = minutes.div_euclid(24 * 60);
                ((day + THURSDAY).rem_euclid(7), minutes.rem_euclid(24 * 60))
            }
            None => crate::platform::local_clock(now),
        }
    }

    pub fn render(&self, span: Span, now: f64) -> Image {
        let mut tile = new_tile(span);
        let usage = self.usage.as_ref().filter(|_| now - self.received < EXPIRE_SECONDS);
        let memory_top = tile.height - 75;
        let graph_bottom = memory_top - 10;
        self.draw_meter(&mut tile, "CPU", usage.map(|usage| usage.cpu), 8);
        self.draw_meter(
            &mut tile,
            "RAM",
            usage.map(|usage| (usage.used / usage.total * 100.0).min(100.0)),
            memory_top,
        );

        let width = segments(&tile) * SEGMENT_WIDTH - 1;
        tile.rect(MARGIN as i32, graph_bottom as i32, width as i32, 1, theme().border);
        match usage {
            Some(usage) => {
                self.draw_history(&mut tile, graph_bottom as i32);
                let values = [format!("{:.1}", usage.used), format!("{:.0}", usage.total)];
                draw_footer(
                    &mut tile,
                    &self.font,
                    &fill("{} of {} GB", &[&values[0], &values[1]]),
                    theme().text,
                );
            }
            None => draw_footer(&mut tile, &self.font, tr("PC offline"), theme().gray),
        }
        tile
    }

    /// Name, percentage and a bar with segments.
    fn draw_meter(&self, tile: &mut Image, name: &str, percent: Option<f64>, y: usize) {
        let count = segments(tile);
        let text = percent.map_or("--".to_string(), |percent| format!("{percent:.0}%"));
        let text = self.font.line(&text, LINE_HEIGHT, theme().bright, CLEAR);
        tile.paste(&self.font.line(name, LINE_HEIGHT, theme().text, CLEAR), MARGIN, y);
        tile.paste(&text, MARGIN + count * SEGMENT_WIDTH - text.width, y);
        draw_bar(tile, percent, y + 26, load_color);
    }

    /// The latest CPU usage, with the newest on the right.
    fn draw_history(&self, tile: &mut Image, bottom: i32) {
        const STEP: i32 = 3;
        let count = segments(tile);
        let max_height = (bottom - 58).max(40) as f64;
        for (i, &cpu) in self.cpu_history.iter().rev().take(count).enumerate() {
            let height = 2 + (cpu * (max_height / 100.0)) as i32 / STEP * STEP;
            let x = (MARGIN + (count - 1 - i) * SEGMENT_WIDTH) as i32;
            tile.pill(x, bottom - height, SEGMENT_WIDTH as i32 - 1, height, load_color(cpu));
        }
    }
}

/// Seconds without news. Some devices start with a clock that is days late: it cannot be more than
/// the time since the dock was opened.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn silence(since_news: f64, since_opened: f64) -> f64 {
    since_news.clamp(0.0, since_opened)
}

/// A bar from side to side: with segments or, if the theme is smooth, in one piece.
pub fn draw_bar(tile: &mut Image, percent: Option<f64>, y: usize, color: impl Fn(f64) -> Pixel) {
    let count = segments(tile);
    if theme().is_smooth {
        let (x, width) = (MARGIN as i32, (count * SEGMENT_WIDTH - 1) as i32);
        tile.pill(x, y as i32, width, 12, theme().ground);
        if let Some(percent) = percent.filter(|percent| *percent >= 1.0) {
            let lit = ((width as f64 * percent / 100.0) as i32).max(12);
            tile.pill(x, y as i32, lit, 12, color(percent));
        }
        return;
    }
    for i in 0..count {
        let lit = percent.filter(|percent| *percent >= (i as f64 + 0.5) * 100.0 / count as f64);
        let x = (MARGIN + i * SEGMENT_WIDTH) as i32;
        tile.rect(x, y as i32, SEGMENT_WIDTH as i32 - 1, 12, lit.map_or(theme().ground, &color));
    }
}

fn segments(tile: &Image) -> usize {
    (tile.width - 2 * MARGIN) / SEGMENT_WIDTH
}

fn load_color(percent: f64) -> Pixel {
    match percent {
        p if p < 60.0 => theme().green,
        p if p < 85.0 => theme().yellow,
        _ => theme().red,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_there() {
        let pc = Pc { received: 1000.0, idle: 9.0, ..Pc::new() };
        assert_eq!(pc.minutes_alone(1000.0, false), 9.0);
        assert_eq!(pc.minutes_alone(1000.0, true), 0.0);
        assert_eq!([silence(30.0, 600.0), silence(1e9, 600.0), silence(-5.0, 600.0)], [30.0, 600.0, 0.0]);
    }

    #[test]
    fn hour_of_the_pc() {
        let mut pc = Pc::new();
        pc.utc_offset = Some(-420);
        assert_eq!(pc.hour(1_700_000_000.0), 15);
        assert_eq!(pc.hour(3600.0), 18);
        assert_eq!(pc.clock(3600.0), (3, 18 * 60)); // still Wednesday there
        assert_eq!((pc.day(3600.0), pc.day(9.0 * 3600.0)), (-1, 0));
        assert_eq!(pc.clock(1_700_000_000.0), (2, 15 * 60 + 13));
    }
}
