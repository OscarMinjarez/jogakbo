//! The timers: a tap starts one, stops it for a while or, once it ends, leaves it ready again.
use super::Reading;
use crate::graphics::{GRAY, RED};
use crate::lang::{fill, tr};
use std::collections::HashMap;

enum Timer {
    Running { end: f64 },
    Stopped { left: f64 },
}

/// By the name of their tile; the ones that have not started are not here.
#[derive(Default)]
pub struct Timers(HashMap<String, Timer>);

impl Timers {
    pub fn tap(&mut self, name: &str, minutes: u32, now: f64) {
        let next = match self.0.get(name) {
            None => Timer::Running { end: now + minutes as f64 * 60.0 },
            Some(Timer::Stopped { left }) => Timer::Running { end: now + left },
            Some(Timer::Running { end }) if *end > now => Timer::Stopped { left: end - now },
            Some(_) => return self.reset(name),
        };
        self.0.insert(name.into(), next);
    }

    pub fn reset(&mut self, name: &str) {
        self.0.remove(name);
    }

    pub(super) fn read(&self, name: &str, minutes: u32, step: i32, now: f64) -> Reading {
        let total = minutes as f64 * 60.0;
        let (left, detail) = match self.0.get(name) {
            None => (total, tr("Tap to start").to_string()),
            Some(Timer::Stopped { left }) => (*left, tr("Paused").to_string()),
            Some(Timer::Running { end }) if *end > now => (end - now, fill("{} min", &[&minutes])),
            Some(_) => (0.0, tr("Time is up").to_string()),
        };
        // once it ends, it blinks
        let color = (left == 0.0).then_some(if step / 2 % 2 == 0 { RED } else { GRAY });
        let percent = Some((left / total * 100.0).min(100.0));
        Reading { value: to_text(left.ceil() as u64), percent, color, detail, ..Reading::default() }
    }
}

fn to_text(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taps() {
        let mut timers = Timers::default();
        let value = |timers: &Timers, now| timers.read("a", 25, 0, now).value;
        assert_eq!(value(&timers, 0.0), "25:00");
        timers.tap("a", 25, 0.0);
        assert_eq!(value(&timers, 60.0), "24:00");
        timers.tap("a", 25, 60.0);
        assert_eq!(value(&timers, 900.0), "24:00");
        timers.tap("a", 25, 1000.0);
        assert_eq!(value(&timers, 1010.0), "23:50");
        assert_eq!(value(&timers, 9999.0), "0:00");
        timers.tap("a", 25, 9999.0);
        assert_eq!(value(&timers, 9999.0), "25:00");
        assert_eq!(to_text(3725), "1:02:05");
    }
}
