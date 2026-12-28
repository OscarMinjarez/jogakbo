//! When the screen is seen, is dimmed or is off, as in a phone: it goes to sleep if nobody touches
//! it, and wakes up for a moment when there is something new.
use super::backlight::Backlight;
use super::battery::Battery;
use crate::config::Config;
use crate::dock::{News, Presence};
use std::time::{Duration, Instant};

/// With nobody at the PC, a touch keeps it on this long. In seconds, as the next ones.
const AWAKE: f64 = 60.0;
/// How long something new is seen.
const GLANCE: f64 = 12.0;
const DIM_AFTER: usize = 30;
const SLEEP_AFTER: usize = 120;
/// Dimmed, it has this part of the light.
const DIM_PART: usize = 3;

const STEP: Duration = Duration::from_millis(200);
/// Nobody is looking at the animations closely.
const STEP_WHEN_DIMMED: Duration = Duration::from_millis(400);
/// Only whoever watches from a terminal sees it.
const STEP_WHEN_OFF: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Light {
    Usual,
    Dimmed,
    Off,
}

/// power_saving of jogakbo.conf.
#[derive(Clone, Copy, PartialEq)]
enum Saving {
    Never,
    Always,
    WithLowBattery,
}

/// What jogakbo.conf asks for.
struct Rules {
    /// From 1 to 100. None: as it was.
    usual: Option<usize>,
    at_night: Option<usize>,
    /// Minutes without anybody at the PC.
    off_after: Option<usize>,
    saving: Saving,
    /// Seconds without a touch, while saving.
    dim_after: usize,
    sleep_after: usize,
}

/// Seconds since each thing happened.
struct Moment {
    minutes_alone: f64,
    touched: f64,
    news: f64,
    is_saving: bool,
}

pub struct Power {
    backlight: Backlight,
    battery: Option<Battery>,
    rules: Rules,
    light: Light,
    is_fading: bool,
    touched_at: Instant,
    news: Option<News>,
    news_at: Option<Instant>,
}

impl Power {
    /// None if this screen has no light that can be changed.
    pub fn open(config: &Config) -> Option<Power> {
        Some(Power {
            backlight: Backlight::open()?,
            battery: Battery::open(),
            rules: Rules::from_config(config),
            light: Light::Usual,
            is_fading: false,
            touched_at: Instant::now(),
            news: None,
            news_at: None,
        })
    }

    pub fn configure(&mut self, config: &Config) {
        self.rules = Rules::from_config(config);
    }

    /// Whether it saves, always or when the battery is low.
    pub fn can_save(&self) -> bool {
        self.rules.saving != Saving::Never
    }

    pub fn is_off(&self) -> bool {
        self.backlight.is_off()
    }

    pub fn wake(&mut self) {
        self.touched_at = Instant::now();
    }

    pub fn update(&mut self, presence: &Presence, news: News) {
        if self.news.as_ref().is_some_and(|before| news.is_worth_seeing(before)) {
            self.news_at = Some(Instant::now());
        }
        self.news = Some(news);
        let is_saving = self.is_saving();
        self.light = self.rules.light(&Moment {
            minutes_alone: presence.minutes_alone,
            touched: self.touched_at.elapsed().as_secs_f64(),
            news: self.news_at.map_or(f64::INFINITY, |at| at.elapsed().as_secs_f64()),
            is_saving,
        });
        let usual = self.rules.percent(presence.is_night);
        let usual = usual.map_or(self.backlight.original, |percent| self.backlight.level_of(percent));
        self.is_fading = self.backlight.go_to(match self.light {
            Light::Usual => usual,
            Light::Dimmed => (usual / DIM_PART).max(1),
            Light::Off => 0,
        });
    }

    fn is_saving(&mut self) -> bool {
        match self.rules.saving {
            Saving::Never => false,
            Saving::Always => true,
            Saving::WithLowBattery => self.battery.as_mut().is_some_and(Battery::is_low),
        }
    }

    /// Until the next image.
    pub fn step(&self) -> Duration {
        match self.light {
            _ if self.is_fading => STEP,
            Light::Usual => STEP,
            Light::Dimmed => STEP_WHEN_DIMMED,
            Light::Off => STEP_WHEN_OFF,
        }
    }
}

impl Rules {
    fn from_config(config: &Config) -> Rules {
        const DAY: usize = 24 * 60 * 60;
        Rules {
            usual: config.number("brightness", 1, 100),
            at_night: config.number("night_brightness", 1, 100),
            off_after: config.number("screen_off", 1, 24 * 60),
            saving: match config.get("power_saving") {
                Some("yes") => Saving::Always,
                Some("auto") => Saving::WithLowBattery,
                _ => Saving::Never,
            },
            dim_after: config.number("dim_after", 1, DAY).unwrap_or(DIM_AFTER),
            sleep_after: config.number("sleep_after", 1, DAY).unwrap_or(SLEEP_AFTER),
        }
    }

    fn percent(&self, is_night: bool) -> Option<usize> {
        self.at_night.filter(|_| is_night).or(self.usual)
    }

    fn light(&self, moment: &Moment) -> Light {
        let is_alone = self.off_after.is_some_and(|minutes| moment.minutes_alone >= minutes as f64);
        if is_alone && moment.touched >= AWAKE {
            Light::Off
        } else if !moment.is_saving || moment.touched < self.dim_after as f64 || moment.news < GLANCE {
            Light::Usual
        } else if moment.touched < self.sleep_after as f64 {
            Light::Dimmed
        } else {
            Light::Off
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEVER: f64 = f64::INFINITY;

    fn rules(config: &str) -> Rules {
        Rules::from_config(&Config::from_text(config))
    }

    fn light(rules: &Rules, minutes_alone: f64, touched: f64, news: f64, is_saving: bool) -> Light {
        rules.light(&Moment { minutes_alone, touched, news, is_saving })
    }

    #[test]
    fn brightness() {
        let both = rules("brightness=30\nnight_brightness=8");
        assert_eq!([both.percent(false), both.percent(true)], [Some(30), Some(8)]);
        assert_eq!(rules("brightness=30").percent(true), Some(30));
        assert_eq!(rules("brightness = auto").percent(true), None);
    }

    #[test]
    fn nobody_at_the_pc() {
        let rules = rules("screen_off=5");
        assert_eq!(light(&rules, 4.9, NEVER, NEVER, false), Light::Usual);
        assert_eq!(light(&rules, 5.0, 60.0, 0.0, false), Light::Off); // nobody would see the news
        assert_eq!(light(&rules, 500.0, 59.0, NEVER, false), Light::Usual);
        assert_eq!(light(&self::rules("screen_off = 0"), 1e6, NEVER, NEVER, false), Light::Usual);
    }

    #[test]
    fn saving() {
        let usual = rules("power_saving = yes");
        let after = |seconds| light(&usual, 0.0, seconds, NEVER, true);
        assert_eq!([after(29.0), after(30.0), after(119.0)], [Light::Usual, Light::Dimmed, Light::Dimmed]);
        assert_eq!(after(120.0), Light::Off);
        assert_eq!(light(&usual, 0.0, 500.0, 11.0, true), Light::Usual);
        assert_eq!(light(&usual, 0.0, 500.0, 12.0, true), Light::Off);

        let quick = rules("power_saving = yes\ndim_after = 5\nsleep_after = 10");
        assert_eq!(light(&quick, 0.0, 6.0, NEVER, true), Light::Dimmed);
        assert_eq!(light(&quick, 0.0, 10.0, NEVER, true), Light::Off);
    }

    #[test]
    fn when_it_saves() {
        assert!(rules("").saving == Saving::Never && rules("power_saving = no").saving == Saving::Never);
        assert!(rules("power_saving = auto").saving == Saving::WithLowBattery);
    }
}
