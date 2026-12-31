//! The songs that are heard the most, for the cat to welcome them. They are only kept in this device.
use crate::tiles::load_json;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::{collections::HashMap, fs};

const FILE: &str = "songs.json";
/// A song that is skipped sooner than this was not heard.
const HEARD_SECONDS: f64 = 30.0;
/// Between two looks at what is playing. If it is longer, the dock was off.
const LONGEST_GAP: f64 = 2.0;
/// A favorite was heard this many times, and is among the first ones.
const LEAST_TIMES: u64 = 5;
const MAX_FAVORITES: usize = 20;
const MAX_REMEMBERED: usize = 400;

#[derive(Default)]
pub struct Favorites {
    /// None if nothing is remembered.
    file: Option<PathBuf>,
    times: HashMap<String, u64>,
    song: String,
    /// For how long this song has been heard, and until when.
    heard: f64,
    last: f64,
    /// It already was when it started.
    is_favorite: bool,
}

impl Favorites {
    /// home: folder where they are kept.
    pub fn open(home: &Path) -> Favorites {
        let file = home.join(FILE);
        let saved = load_json(&file).unwrap_or_default();
        let songs = saved.as_object().into_iter().flatten();
        let times = songs.filter_map(|(song, times)| Some((song.clone(), times.as_u64()?))).collect();
        Favorites { file: Some(file), times, ..Favorites::default() }
    }

    /// What is playing now.
    pub fn follow(&mut self, title: &str, artist: &str, now: f64) {
        if self.file.is_none() {
            return;
        }
        let song = format!("{title} - {artist}");
        if self.song != song {
            self.is_favorite = self.is_among_the_first(&song);
            (self.song, self.heard, self.last) = (song, 0.0, now);
        }
        let before = self.heard;
        self.heard += Some(now - self.last).filter(|gap| (0.0..LONGEST_GAP).contains(gap)).unwrap_or(0.0);
        self.last = now;
        if before < HEARD_SECONDS && self.heard >= HEARD_SECONDS {
            *self.times.entry(self.song.clone()).or_default() += 1;
            self.save();
        }
    }

    pub fn is_favorite(&self) -> bool {
        self.is_favorite
    }

    fn is_among_the_first(&self, song: &str) -> bool {
        let Some(&times) = self.times.get(song) else { return false };
        times >= LEAST_TIMES && self.times.values().filter(|&&other| other > times).count() < MAX_FAVORITES
    }

    /// If it cannot be written, they are only remembered while the dock is open.
    fn save(&mut self) {
        while self.times.len() > MAX_REMEMBERED {
            let others = self.times.iter().filter(|(song, _)| **song != self.song);
            let Some(least) = others.min_by_key(|(_, times)| **times).map(|(song, _)| song.clone()) else {
                break;
            };
            self.times.remove(&least);
        }
        let Some(file) = &self.file else { return };
        let temporary = file.with_extension("new");
        if fs::write(&temporary, json!(self.times).to_string()).is_ok() {
            let _ = fs::rename(&temporary, file);
        }
    }
}

#[test]
fn a_song_becomes_a_favorite() {
    let home = std::env::temp_dir().join(format!("jogakbo-favorites-{}", std::process::id()));
    fs::create_dir_all(&home).unwrap();
    let mut now = 0.0;
    let mut hear = |favorites: &mut Favorites, title: &str, seconds: usize| {
        for _ in 0..seconds {
            now += 1.0;
            favorites.follow(title, "Someone", now);
        }
        favorites.is_favorite()
    };
    let mut favorites = Favorites::open(&home);
    for _ in 0..LEAST_TIMES {
        assert!(!hear(&mut favorites, "one", 40));
        assert!(!hear(&mut favorites, "skipped", 10));
    }
    // also after closing the dock
    let mut favorites = Favorites::open(&home);
    assert!(hear(&mut favorites, "one", 1));
    assert!(!hear(&mut favorites, "skipped", 1));
    assert!(!hear(&mut Favorites::default(), "one", 100));
    fs::remove_dir_all(&home).unwrap();
}
