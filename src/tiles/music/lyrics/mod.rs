//! The lyrics of the song, from lrclib.net. Only if jogakbo.conf has "lyrics = yes" or a place for
//! their tile, because the title, the artist and the length of each song are sent there.
mod approximate;
mod draw;
mod lines;
mod lrclib;
mod tile;

pub use draw::HEIGHT;
pub use tile::{draw_tile, main_color};

use crate::graphics::{Font, Image};
use approximate::Approximate;
use lines::Lines;
use lrclib::Found;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;

/// Songs that are skipped sooner than this are not searched.
const SETTLE_SECONDS: f64 = 2.0;
/// Without internet, it tries again after this long.
const RETRY_SECONDS: f64 = 60.0;
/// Songs whose lyrics are kept in memory.
const MAX_REMEMBERED: usize = 20;
/// Something longer is not a song.
const MAX_SONG_SECONDS: f64 = 1200.0;

#[derive(Clone, PartialEq, Debug)]
pub struct Song {
    title: String,
    artist: String,
    seconds: u32,
}

impl Song {
    pub fn new(title: &str, artist: &str, duration: f64) -> Option<Song> {
        let is_song = !title.is_empty() && !artist.is_empty() && (1.0..MAX_SONG_SECONDS).contains(&duration);
        is_song.then(|| Song { title: title.into(), artist: artist.into(), seconds: duration.round() as u32 })
    }
}

/// What a search ended in: the lyrics, that there are none, or that it was not possible.
type Answer = Result<Option<Found>, lrclib::Unreachable>;

pub enum Text {
    /// With the second of each line.
    Timed(Lines),
    Approximate(Approximate),
}

impl Text {
    fn new(found: &Found, song: &Song, font: &Font) -> Option<Text> {
        match found {
            Found::Timed(text) => Lines::parse(text, font).map(Text::Timed),
            Found::Plain(text) => {
                Approximate::new(text, f64::from(song.seconds), font).map(Text::Approximate)
            }
        }
    }

    /// fonts: from the largest to the smallest.
    pub fn draw(&self, tile: &mut Image, position: f64, fonts: [&Font; 3]) {
        match self {
            Text::Timed(lines) => draw::draw(tile, lines, position, fonts),
            Text::Approximate(lyrics) => lyrics.draw(tile, position, fonts[2]),
        }
    }
}

/// What there is to show.
pub enum Status<'a> {
    /// They are not searched.
    Off,
    NoSong,
    Searching,
    Offline,
    Missing,
    Found(&'a Text),
}

#[derive(Default)]
pub struct Lyrics {
    pub is_enabled: bool,
    song: Option<Song>,
    since: f64,
    search: Option<(Song, Receiver<Answer>)>,
    retry_at: f64,
    /// The songs already searched, the latest one at the end.
    remembered: Vec<(Song, Option<Text>)>,
}

impl Lyrics {
    /// Says which song is playing; its lyrics arrive later.
    pub fn follow(&mut self, song: Option<Song>, font: &Font, now: f64) {
        if !self.is_enabled {
            return;
        }
        if self.song != song {
            self.song = song;
            self.since = now;
        }
        self.receive(font, now);
        let is_settled = now - self.since >= SETTLE_SECONDS && now >= self.retry_at;
        if is_settled && self.search.is_none() && self.remembered().is_none() {
            self.search = self.song.clone().map(search);
        }
    }

    /// Those of the song that is playing, if they were found.
    pub fn text(&self) -> Option<&Text> {
        self.remembered()?.as_ref()
    }

    pub fn status(&self, now: f64) -> Status<'_> {
        match self.remembered() {
            _ if !self.is_enabled => Status::Off,
            _ if self.song.is_none() => Status::NoSong,
            Some(Some(text)) => Status::Found(text),
            Some(None) => Status::Missing,
            None if now < self.retry_at => Status::Offline,
            None => Status::Searching,
        }
    }

    fn remembered(&self) -> Option<&Option<Text>> {
        let song = self.song.as_ref()?;
        self.remembered.iter().find(|(other, _)| other == song).map(|(_, text)| text)
    }

    fn receive(&mut self, font: &Font, now: f64) {
        let Some((song, answers)) = &self.search else { return };
        match answers.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(Ok(found)) => {
                let text = found.and_then(|found| Text::new(&found, song, font));
                self.remember(song.clone(), text);
            }
            Ok(Err(_)) | Err(TryRecvError::Disconnected) => self.retry_at = now + RETRY_SECONDS,
        }
        self.search = None;
    }

    pub(super) fn remember(&mut self, song: Song, text: Option<Text>) {
        if self.remembered.len() >= MAX_REMEMBERED {
            self.remembered.remove(0);
        }
        self.remembered.push((song, text));
    }
}

fn search(song: Song) -> (Song, Receiver<Answer>) {
    let (sender, answers) = channel();
    let wanted = song.clone();
    thread::spawn(move || sender.send(lrclib::find(&wanted)));
    (song, answers)
}
