//! The timers: a tap starts one, stops it for a while or, once it ends, leaves it ready again.
use crate::graphics::theme;
use crate::lang::{fill, tr};
use crate::tiles::custom::kit::{Args, Moment, Source};
use crate::tiles::custom::reading::Reading;
use crate::tiles::custom::setting::Setting;
use std::cell::RefCell;
use std::collections::HashMap;

const MINUTES: [u32; 12] = [1, 3, 5, 10, 15, 20, 25, 30, 45, 60, 90, 120];
const USUAL_MINUTES: u32 = 25;
const MOST_MINUTES: u32 = 999;

enum Timer {
    Running { end: f64 },
    Stopped { left: f64 },
}

/// By the name of their tile; the ones that have not started are not here.
#[derive(Default)]
pub struct Timers(RefCell<HashMap<String, Timer>>);

fn minutes(values: &Args) -> u32 {
    let minutes = values.get("minutes").parse().ok();
    minutes.filter(|minutes| (1..=MOST_MINUTES).contains(minutes)).unwrap_or(USUAL_MINUTES)
}

impl Source for Timers {
    fn id(&self) -> &str {
        "timer"
    }

    fn title(&self) -> String {
        tr("Timer").into()
    }

    fn settings(&self) -> Vec<Setting> {
        let values = MINUTES.map(|minutes| (minutes.to_string(), fill("{} min", &[&minutes])));
        vec![Setting::steps("minutes", tr("Time"), &USUAL_MINUTES.to_string(), values.into())]
    }

    fn read(&self, tile: &str, values: &Args, moment: &Moment) -> Reading {
        let (minutes, now) = (minutes(values), moment.now);
        let total = minutes as f64 * 60.0;
        let (left, detail) = match self.0.borrow().get(tile) {
            None => (total, tr("Tap to start").to_string()),
            Some(Timer::Stopped { left }) => (*left, tr("Paused").to_string()),
            Some(Timer::Running { end }) if *end > now => (end - now, fill("{} min", &[&minutes])),
            Some(_) => (0.0, tr("Time is up").to_string()),
        };
        // once it ends, it blinks
        let blink = if moment.step / 2 % 2 == 0 { theme().red } else { theme().gray };
        Reading {
            percent: Some((left / total * 100.0).min(100.0)),
            color: (left == 0.0).then_some(blink),
            ..Reading::new(to_text(left.ceil() as u64), detail)
        }
    }

    fn tap(&self, tile: &str, values: &Args, now: f64) {
        let mut timers = self.0.borrow_mut();
        let next = match timers.remove(tile) {
            None => Timer::Running { end: now + minutes(values) as f64 * 60.0 },
            Some(Timer::Stopped { left }) => Timer::Running { end: now + left },
            Some(Timer::Running { end }) if end > now => Timer::Stopped { left: end - now },
            Some(_) => return,
        };
        timers.insert(tile.into(), next);
    }

    fn reacts(&self) -> bool {
        true
    }

    fn forget(&self, tile: &str) {
        self.0.borrow_mut().remove(tile);
    }

    fn has_bar(&self) -> bool {
        true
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
    use crate::tiles::Pc;
    use crate::values::Values;

    #[test]
    fn taps() {
        let timers = Timers::default();
        let (values, pc) = (Values::parse("source.minutes = 25"), Pc::new());
        let args = Args::new(&values, "source");
        let value = |now| timers.read("a", &args, &Moment { step: 0, now, pc: &pc, result: None }).value;
        let tap = |now| timers.tap("a", &args, now);
        assert_eq!(value(0.0), "25:00");
        tap(0.0);
        assert_eq!(value(60.0), "24:00");
        tap(60.0);
        assert_eq!(value(900.0), "24:00");
        tap(1000.0);
        assert_eq!(value(1010.0), "23:50");
        assert_eq!(value(9999.0), "0:00");
        tap(9999.0);
        assert_eq!(value(9999.0), "25:00");
        assert_eq!(to_text(3725), "1:02:05");
    }
}
