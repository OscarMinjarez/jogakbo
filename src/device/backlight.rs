//! The light of the screen, which is what uses the most battery: less at night, and none while
//! nobody is there.
use crate::config::Config;
use crate::dock::Presence;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const FOLDER: &str = "/sys/class/backlight";
/// After a touch it stays on this long, whatever happens.
const AWAKE: Duration = Duration::from_secs(60);

/// What jogakbo.conf asks for. None: as it was.
struct Rules {
    /// From 1 to 100.
    usual: Option<usize>,
    at_night: Option<usize>,
    /// Minutes without anybody.
    off_after: Option<usize>,
}

pub struct Backlight {
    file: PathBuf,
    max: usize,
    /// When the dock was opened.
    original: usize,
    /// What it has now.
    level: usize,
    rules: Rules,
    awake_until: Instant,
}

impl Backlight {
    /// None if this screen has no light that can be changed.
    pub fn open(config: &Config) -> Option<Backlight> {
        let folder = fs::read_dir(FOLDER).ok()?.flatten().next()?.path();
        let read = |name: &str| fs::read_to_string(folder.join(name)).ok()?.trim().parse::<usize>().ok();
        let max = read("max_brightness").filter(|&max| max > 0)?;
        // nobody leaves it off on purpose
        let original = read("brightness").filter(|&level| level > 0).unwrap_or(max);
        Some(Backlight {
            file: folder.join("brightness"),
            max,
            original,
            level: original,
            rules: Rules::from_config(config),
            awake_until: Instant::now() + AWAKE,
        })
    }

    pub fn is_off(&self) -> bool {
        self.level == 0
    }

    pub fn wake(&mut self) {
        self.awake_until = Instant::now() + AWAKE;
    }

    pub fn update(&mut self, presence: &Presence) {
        let is_awake = Instant::now() < self.awake_until;
        let level = match self.rules.percent(presence, is_awake) {
            Some(0) => 0,
            Some(percent) => (self.max * percent / 100).max(1),
            None => self.original,
        };
        self.set(level);
    }

    fn set(&mut self, level: usize) {
        if level != self.level && fs::write(&self.file, level.to_string()).is_ok() {
            self.level = level;
        }
    }
}

/// Whatever comes after the dock has to be seen.
impl Drop for Backlight {
    fn drop(&mut self) {
        self.set(self.original);
    }
}

impl Rules {
    fn from_config(config: &Config) -> Rules {
        Rules {
            usual: config.number("brightness", 1, 100),
            at_night: config.number("night_brightness", 1, 100),
            off_after: config.number("screen_off", 1, 24 * 60),
        }
    }

    fn percent(&self, presence: &Presence, is_awake: bool) -> Option<usize> {
        let is_alone = self.off_after.is_some_and(|minutes| presence.minutes_alone >= minutes as f64);
        if is_alone && !is_awake {
            Some(0)
        } else if presence.is_night {
            self.at_night.or(self.usual)
        } else {
            self.usual
        }
    }
}

#[test]
fn light() {
    let rules = Rules::from_config(&Config::from_text("brightness=30\nnight_brightness=8\nscreen_off=5"));
    let percent = |minutes_alone, is_night, is_awake| {
        rules.percent(&Presence { minutes_alone, is_night }, is_awake).unwrap()
    };
    assert_eq!([percent(0.0, false, false), percent(4.9, true, false)], [30, 8]);
    assert_eq!([percent(5.0, false, false), percent(500.0, true, true)], [0, 8]);

    let untouched = Rules::from_config(&Config::from_text("brightness = auto\nscreen_off = 0"));
    assert_eq!(untouched.percent(&Presence { minutes_alone: 1e6, is_night: true }, false), None);
}
