//! The light of the screen, which is what uses the most battery.
use std::fs;
use std::path::PathBuf;

const FOLDER: &str = "/sys/class/backlight";

pub struct Backlight {
    file: PathBuf,
    max: usize,
    /// When the dock was opened.
    pub original: usize,
    /// What it has now.
    level: usize,
}

impl Backlight {
    /// None if this screen has no light that can be changed.
    pub fn open() -> Option<Backlight> {
        let folder = fs::read_dir(FOLDER).ok()?.flatten().next()?.path();
        let read = |name: &str| fs::read_to_string(folder.join(name)).ok()?.trim().parse::<usize>().ok();
        let max = read("max_brightness").filter(|&max| max > 0)?;
        // nobody leaves it off on purpose
        let original = read("brightness").filter(|&level| level > 0).unwrap_or(max);
        Some(Backlight { file: folder.join("brightness"), max, original, level: original })
    }

    pub fn is_off(&self) -> bool {
        self.level == 0
    }

    /// percent: from 1 to 100.
    pub fn level_of(&self, percent: usize) -> usize {
        (self.max * percent / 100).max(1)
    }

    /// One step towards this level. It goes up at once, but down little by little, so that there is
    /// time to touch it. True if there are steps left.
    pub fn go_to(&mut self, level: usize) -> bool {
        self.set(next_level(self.level, level));
        self.level > level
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

fn next_level(current: usize, wanted: usize) -> usize {
    match current.checked_sub(wanted) {
        Some(excess) => current - excess.div_ceil(2),
        None => wanted,
    }
}

#[test]
fn little_by_little() {
    let mut levels = vec![600];
    while levels[levels.len() - 1] > 0 {
        levels.push(next_level(levels[levels.len() - 1], 0));
    }
    assert!(levels[1] == 300 && (8..14).contains(&levels.len()));
    assert_eq!([next_level(0, 600), next_level(600, 600), next_level(201, 200)], [600, 600, 200]);
}
