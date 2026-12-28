//! How much battery is left.
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const FOLDER: &str = "/sys/class/power_supply";
const READ_AGAIN: Duration = Duration::from_secs(60);
/// It is low from the first percent until it goes over the second one, so that it does not change
/// all the time.
const LOW: usize = 40;
const RECOVERED: usize = 50;

pub struct Battery {
    file: PathBuf,
    is_low: bool,
    read_at: Instant,
}

impl Battery {
    /// None if this device has none.
    pub fn open() -> Option<Battery> {
        let is_battery = |folder: &PathBuf| {
            let kind = fs::read_to_string(folder.join("type")).unwrap_or_default();
            kind.trim() == "Battery" && folder.join("capacity").is_file()
        };
        let folder = fs::read_dir(FOLDER).ok()?.flatten().map(|entry| entry.path()).find(is_battery)?;
        Some(Battery { file: folder.join("capacity"), is_low: false, read_at: Instant::now() })
    }

    pub fn is_low(&mut self) -> bool {
        if Instant::now() >= self.read_at {
            self.read_at = Instant::now() + READ_AGAIN;
            let percent = fs::read_to_string(&self.file).ok().and_then(|text| text.trim().parse().ok());
            self.is_low = percent.is_some_and(|percent| is_low(percent, self.is_low));
        }
        self.is_low
    }
}

fn is_low(percent: usize, was_low: bool) -> bool {
    percent <= if was_low { RECOVERED } else { LOW }
}

#[test]
fn it_does_not_change_all_the_time() {
    assert_eq!(
        [is_low(41, false), is_low(40, false), is_low(50, true), is_low(51, true)],
        [false, true, true, false]
    );
}
