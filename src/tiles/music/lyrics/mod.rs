//! The lyrics of the song, from lrclib.net. Only if jogakbo.conf has "lyrics = yes" or a place for
//! their tile, because the title, the artist and the length of each song are sent there.
mod approximate;
mod backup;
mod draw;
mod lines;
mod lrclib;
mod matching;
mod tile;
mod timing;
mod voice;

pub use draw::HEIGHT;
pub use matching::{artists as artist_names, main_title};
pub use tile::{draw_tile, main_color};
pub use timing::Timing;
pub use voice::{Mouth, Voice};

use crate::graphics::{Font, Image};
use approximate::Approximate;
pub use lines::Lines;
use lrclib::Found;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;

/// Songs that are skipped sooner than this are not searched.
const SETTLE_SECONDS: f64 = 2.0;
/// Without internet, it tries again after this long, or with the next song.
const RETRY_SECONDS: f64 = 60.0;
/// Songs whose lyrics are kept in memory.
const MAX_REMEMBERED: usize = 20;
/// Something longer is not a song.
const MAX_SONG_SECONDS: f64 = 1200.0;

#[derive(Clone, PartialEq, Debug)]
pub struct Song {
    pub title: String,
    pub artist: String,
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

    /// None if it is not known when each line is sung.
    pub fn lines(&self) -> Option<&Lines> {
        match self {
            Text::Timed(lines) => Some(lines),
            Text::Approximate(_) => None,
        }
    }

    /// Which line it is, for those that take turns.
    pub fn line(&self, position: f64) -> usize {
        match self {
            Text::Timed(lines) => lines.started(position),
            Text::Approximate(_) => 0,
        }
    }

    pub fn voice(&self, position: f64) -> Voice {
        match self {
            Text::Timed(lines) => lines.voice(position),
            Text::Approximate(_) => Voice::Unknown,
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
    /// Whether to look in other places for what lrclib.net does not have.
    pub has_backup: bool,
    song: Option<Song>,
    since: f64,
    /// Each one can answer twice. Those of the songs from before may still be going.
    searches: Vec<(Song, Receiver<Answer>)>,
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
            self.retry_at = 0.0;
        }
        self.receive(font, now);
        let is_settled = now - self.since >= SETTLE_SECONDS && now >= self.retry_at;
        if is_settled && self.remembered().is_none() {
            let song = self.song.clone();
            let song = song.filter(|song| self.searches.iter().all(|(other, _)| other != song));
            self.searches.extend(song.map(|song| search(song, self.has_backup)));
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
        for (song, answers) in std::mem::take(&mut self.searches) {
            let is_over = loop {
                match answers.try_recv() {
                    Ok(Ok(found)) => {
                        let text = found.and_then(|found| Text::new(&found, &song, font));
                        self.remember(song.clone(), text);
                    }
                    Err(TryRecvError::Empty) => break false,
                    Ok(Err(_)) | Err(TryRecvError::Disconnected) => break true,
                }
            };
            if !is_over {
                self.searches.push((song, answers));
            } else if self.song.as_ref() == Some(&song) && self.remembered().is_none() {
                self.retry_at = now + RETRY_SECONDS;
            }
        }
    }

    pub(super) fn remember(&mut self, song: Song, text: Option<Text>) {
        self.remembered.retain(|(other, _)| *other != song);
        if self.remembered.len() >= MAX_REMEMBERED {
            self.remembered.remove(0);
        }
        self.remembered.push((song, text));
    }
}

fn search(song: Song, has_backup: bool) -> (Song, Receiver<Answer>) {
    let (sender, answers) = channel();
    let wanted = song.clone();
    thread::spawn(move || {
        find(&wanted, has_backup, |answer| {
            let _ = sender.send(answer); // the dock may have been closed
        });
    });
    (song, answers)
}

/// Those with times first, wherever they are. The other places can take long: meanwhile, the
/// approximate ones are already seen.
fn find(song: &Song, has_backup: bool, answer: impl Fn(Answer)) {
    let found = lrclib::find(song);
    if !has_backup || matches!(found, Ok(Some(Found::Timed(_)))) {
        return answer(found);
    }
    if matches!(found, Ok(Some(Found::Plain(_)))) {
        answer(found);
        if let Some(lyrics) = backup::find(song) {
            answer(Ok(Some(Found::Timed(lyrics))));
        }
    } else {
        answer(backup::find(song).map_or(found, |lyrics| Ok(Some(Found::Timed(lyrics)))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::font;

    #[test]
    fn a_failure_does_not_stop_the_next_song() {
        let font = font::small();
        let song = |title: &str| Song::new(title, "Someone", 200.0);
        let mut lyrics = Lyrics { is_enabled: true, ..Lyrics::default() };
        lyrics.follow(song("one"), &font, 0.0);
        let (fails, answers) = channel();
        lyrics.searches.push((song("one").unwrap(), answers));
        fails.send(Err(lrclib::Unreachable)).unwrap();
        lyrics.follow(song("one"), &font, 1.0);
        assert!(matches!(lyrics.status(1.0), Status::Offline));

        // one that is slow is still useful if the song is heard again
        let (slow, answers) = channel();
        lyrics.searches.push((song("one").unwrap(), answers));
        lyrics.follow(song("two"), &font, 2.0);
        assert!(matches!(lyrics.status(2.0), Status::Searching));
        slow.send(Ok(Some(Found::Timed("[00:01.00] text".into())))).unwrap();
        drop(slow);
        lyrics.follow(song("two"), &font, 3.0);
        assert!(lyrics.searches.is_empty() && matches!(lyrics.status(3.0), Status::Searching));
        lyrics.follow(song("one"), &font, 3.5);
        assert!(lyrics.text().is_some());
    }

    #[test]
    fn approximate_until_the_times_arrive() {
        let font = font::small();
        let song = || Song::new("one", "Someone", 200.0);
        let mut lyrics = Lyrics { is_enabled: true, ..Lyrics::default() };
        let (sender, answers) = channel();
        lyrics.searches.push((song().unwrap(), answers));
        sender.send(Ok(Some(Found::Plain("text".into())))).unwrap();
        lyrics.follow(song(), &font, 0.0);
        assert!(matches!(lyrics.text(), Some(Text::Approximate(_))) && lyrics.searches.len() == 1);
        sender.send(Ok(Some(Found::Timed("[00:01.00] text".into())))).unwrap();
        drop(sender);
        lyrics.follow(song(), &font, 1.0);
        assert!(matches!(lyrics.text(), Some(Text::Timed(_))) && lyrics.searches.is_empty());
        assert_eq!((lyrics.remembered.len(), lyrics.retry_at), (1, 0.0));

        // one that ends without an answer is not repeated all the time
        let other = || Song::new("two", "Someone", 200.0);
        lyrics.follow(other(), &font, 2.0);
        lyrics.searches.push((other().unwrap(), channel().1));
        lyrics.follow(other(), &font, 3.0);
        assert!(matches!(lyrics.status(3.0), Status::Offline));
    }
}
