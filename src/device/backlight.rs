//! The brightness of the screen, by day and at night. Turning it off is up to the system: the dock neither
//! does it nor turns it on again.
use crate::config::Config;
use std::fs;
use std::path::PathBuf;

const FOLDER: &str = "/sys/class/backlight";

pub struct Backlight {
    file: PathBuf,
    max: usize,
    /// When the dock was opened.
    original: usize,
    /// The last one that the dock wanted.
    wanted: usize,
    levels: Levels,
}

/// What jogakbo.conf asks for, from 1 to 100. None: as it was.
struct Levels {
    usual: Option<usize>,
    at_night: Option<usize>,
}

impl Backlight {
    /// None if this screen has no light that can be changed.
    pub fn open(config: &Config) -> Option<Backlight> {
        let folder = fs::read_dir(FOLDER).ok()?.flatten().next()?.path();
        let max = read(&folder.join("max_brightness")).filter(|&max| max > 0)?;
        let file = folder.join("brightness");
        let original = read(&file).filter(|&level| level > 0).unwrap_or(max);
        Some(Backlight { file, max, original, wanted: original, levels: Levels::from_config(config) })
    }

    pub fn configure(&mut self, config: &Config) {
        self.levels = Levels::from_config(config);
    }

    /// The system turned it off.
    pub fn is_off(&self) -> bool {
        read(&self.file) == Some(0)
    }

    pub fn update(&mut self, is_night: bool) {
        let percent = self.levels.percent(is_night);
        self.set(percent.map_or(self.original, |percent| (self.max * percent / 100).max(1)));
    }

    /// Only when it changes, so that the system or the person can choose another one.
    fn set(&mut self, level: usize) {
        if level != self.wanted && !self.is_off() && fs::write(&self.file, level.to_string()).is_ok() {
            self.wanted = level;
        }
    }
}

/// Whatever comes after the dock has the light that there was.
impl Drop for Backlight {
    fn drop(&mut self) {
        self.set(self.original);
    }
}

impl Levels {
    fn from_config(config: &Config) -> Levels {
        Levels {
            usual: config.number("brightness", 1, 100),
            at_night: config.number("night_brightness", 1, 100),
        }
    }

    fn percent(&self, is_night: bool) -> Option<usize> {
        self.at_night.filter(|_| is_night).or(self.usual)
    }
}

fn read(file: &std::path::Path) -> Option<usize> {
    fs::read_to_string(file).ok()?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn levels(config: &str) -> Levels {
        Levels::from_config(&Config::from_text(config))
    }

    #[test]
    fn by_day_and_at_night() {
        let both = levels("brightness=30\nnight_brightness=8");
        assert_eq!([both.percent(false), both.percent(true)], [Some(30), Some(8)]);
        assert_eq!(levels("brightness=30").percent(true), Some(30));
        assert_eq!(levels("brightness = auto").percent(true), None);
    }

    #[test]
    fn turning_it_off_is_up_to_the_system() {
        let file = std::env::temp_dir().join(format!("jogakbo-light-{}", std::process::id()));
        let light = || read(&file);
        fs::write(&file, "100").unwrap();
        let levels = levels("brightness = 30\nnight_brightness = 8");
        let mut backlight = Backlight { file: file.clone(), max: 200, original: 100, wanted: 100, levels };
        backlight.update(false);
        assert_eq!(light(), Some(60));

        fs::write(&file, "0").unwrap();
        backlight.update(true);
        assert!(backlight.is_off() && light() == Some(0));

        fs::write(&file, "60").unwrap();
        backlight.update(true);
        assert_eq!(light(), Some(16));
        drop(backlight);
        assert_eq!(light(), Some(100));
        fs::remove_file(&file).unwrap();
    }
}
