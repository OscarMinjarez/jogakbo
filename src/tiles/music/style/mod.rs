//! The style of the song, so that the cat knows how to dance it. The most famous artists are known
//! here. For the others, only if jogakbo.conf has "style_search = yes", the title and the artist of the
//! songs of Spotify are sent to the search of Apple Music.
mod apple;
mod artists;
mod genres;
pub mod tempo;

pub use artists::is_one_act;

use super::lyrics::Song;
use crate::lang::tr;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;

/// Songs that are skipped sooner than this are not searched.
const SETTLE_SECONDS: f64 = 2.0;
/// Without internet, it tries again after this long, or with the next song.
const RETRY_SECONDS: f64 = 60.0;
const MAX_REMEMBERED: usize = 100;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    Rock,
    Metal,
    Electronic,
    Pop,
    /// Of somebody alone, or of whom it is not known if they are a group of men or of women.
    Kpop,
    KpopBoys,
    KpopGirls,
    Jpop,
    HipHop,
    Reggaeton,
    Tropical,
    Banda,
    Mariachi,
    Corridos,
    /// Of great shows, as those of Juan Gabriel.
    Showman,
    Ballad,
    Soul,
    Disco,
    Jazz,
    Classical,
    Reggae,
    Country,
    Christmas,
    /// With an accordion.
    Norteno,
    Salsa,
    Bachata,
    Merengue,
    /// And the rest of the parties of Brazil.
    Samba,
    Tango,
    Flamenco,
    Punk,
    Blues,
    Funk,
    /// To study.
    Lofi,
    Bollywood,
    /// The oldest pop of Korea.
    Trot,
    Kids,
}

impl Style {
    pub const ALL: [Style; 37] = [
        Style::Rock,
        Style::Metal,
        Style::Electronic,
        Style::Pop,
        Style::Kpop,
        Style::KpopBoys,
        Style::KpopGirls,
        Style::Jpop,
        Style::HipHop,
        Style::Reggaeton,
        Style::Tropical,
        Style::Banda,
        Style::Mariachi,
        Style::Corridos,
        Style::Showman,
        Style::Ballad,
        Style::Soul,
        Style::Disco,
        Style::Jazz,
        Style::Classical,
        Style::Reggae,
        Style::Country,
        Style::Christmas,
        Style::Norteno,
        Style::Salsa,
        Style::Bachata,
        Style::Merengue,
        Style::Samba,
        Style::Tango,
        Style::Flamenco,
        Style::Punk,
        Style::Blues,
        Style::Funk,
        Style::Lofi,
        Style::Bollywood,
        Style::Trot,
        Style::Kids,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Style::Rock => tr("Rock"),
            Style::Metal => tr("Metal"),
            Style::Electronic => tr("Electronic"),
            Style::Pop => tr("Pop"),
            Style::Kpop | Style::KpopBoys | Style::KpopGirls => tr("K-pop"),
            Style::Jpop => tr("J-pop"),
            Style::HipHop => tr("Hip-hop"),
            Style::Reggaeton => tr("Reggaeton"),
            Style::Tropical => tr("Tropical"),
            Style::Banda => tr("Banda"),
            Style::Mariachi => tr("Mariachi"),
            Style::Corridos => tr("Corridos"),
            Style::Showman => tr("Showtime"),
            Style::Ballad => tr("Ballad"),
            Style::Soul => tr("Soul"),
            Style::Disco => tr("Disco"),
            Style::Jazz => tr("Jazz"),
            Style::Classical => tr("Classical"),
            Style::Reggae => tr("Reggae"),
            Style::Country => tr("Country"),
            Style::Christmas => tr("Christmas"),
            Style::Norteno => tr("Norteño"),
            Style::Salsa => tr("Salsa"),
            Style::Bachata => tr("Bachata"),
            Style::Merengue => tr("Merengue"),
            Style::Samba => tr("Samba"),
            Style::Tango => tr("Tango"),
            Style::Flamenco => tr("Flamenco"),
            Style::Punk => tr("Punk"),
            Style::Blues => tr("Blues"),
            Style::Funk => tr("Funk"),
            Style::Lofi => tr("Lo-fi"),
            Style::Bollywood => tr("Bollywood"),
            Style::Trot => tr("Trot"),
            Style::Kids => tr("For children"),
        }
    }
}

pub struct Unreachable;

type Answer = Result<Option<Style>, Unreachable>;

/// What is playing.
#[derive(Clone, PartialEq)]
pub struct Heard {
    pub title: String,
    pub artist: String,
    /// There, the artist can be whoever uploaded the video.
    pub is_in_browser: bool,
    /// To look for it. None if it cannot be sent anywhere.
    pub song: Option<Song>,
}

#[derive(Default)]
pub struct Styles {
    /// Whether Apple Music can be asked.
    pub can_ask: bool,
    heard: Option<Heard>,
    since: f64,
    /// That of a known artist.
    known: Option<Style>,
    search: Option<(Song, Receiver<Answer>)>,
    /// What was answered, the latest one at the end.
    remembered: Vec<(Song, Option<Style>)>,
    retry_at: f64,
}

impl Styles {
    /// Says what is playing; its style can arrive later.
    pub fn follow(&mut self, heard: Option<Heard>, now: f64) {
        if self.heard != heard {
            self.known = heard.as_ref().and_then(artists::style);
            self.heard = heard;
            self.since = now;
            self.retry_at = 0.0;
        }
        self.receive(now);
        let is_settled = now - self.since >= SETTLE_SECONDS && now >= self.retry_at;
        if self.can_ask && is_settled && self.known.is_none() && self.search.is_none() {
            let song = self.song().filter(|song| self.answer(song).is_none()).cloned();
            self.search = song.map(search);
        }
    }

    /// None if it is not known, or not yet.
    pub fn style(&self) -> Option<Style> {
        self.known.or_else(|| self.answer(self.song()?)?)
    }

    fn song(&self) -> Option<&Song> {
        self.heard.as_ref()?.song.as_ref()
    }

    fn answer(&self, song: &Song) -> Option<Option<Style>> {
        self.remembered.iter().find(|(other, _)| other == song).map(|(_, style)| *style)
    }

    fn receive(&mut self, now: f64) {
        let Some((song, answer)) = self.search.take() else { return };
        match answer.try_recv() {
            Ok(Ok(style)) => {
                if self.remembered.len() >= MAX_REMEMBERED {
                    self.remembered.remove(0);
                }
                self.remembered.push((song, style));
            }
            Err(TryRecvError::Empty) => self.search = Some((song, answer)),
            Ok(Err(_)) | Err(TryRecvError::Disconnected) => self.retry_at = now + RETRY_SECONDS,
        }
    }
}

fn search(song: Song) -> (Song, Receiver<Answer>) {
    let (sender, answer) = channel();
    let wanted = song.clone();
    thread::spawn(move || {
        let _ = sender.send(apple::find(&wanted)); // the dock may have been closed
    });
    (song, answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(artist: &str) -> Option<Heard> {
        let song = Song::new("Title", artist, 200.0);
        Some(Heard { title: "Title".into(), artist: artist.into(), is_in_browser: false, song })
    }

    #[test]
    fn known_or_answered() {
        let mut styles = Styles { can_ask: true, ..Styles::default() };
        styles.follow(heard("José José"), 0.0);
        assert_eq!(styles.style(), Some(Style::Ballad));

        styles.follow(heard("Nobody Knows"), 1.0);
        assert!(styles.style().is_none() && styles.search.is_none());
        let song = heard("Nobody Knows").unwrap().song.unwrap();
        let (sender, answer) = channel();
        styles.search = Some((song, answer));
        sender.send(Ok(Some(Style::Jazz))).unwrap();
        styles.follow(heard("Nobody Knows"), 4.0);
        assert!(styles.style() == Some(Style::Jazz) && styles.search.is_none());
        // it is not asked again
        styles.follow(heard("Nobody Knows"), 9.0);
        assert!(styles.search.is_none());
    }

    #[test]
    fn nothing_is_asked_without_permission() {
        let mut styles = Styles::default();
        styles.follow(heard("Nobody Knows"), 0.0);
        styles.follow(heard("Nobody Knows"), 60.0);
        assert!(styles.search.is_none() && styles.style().is_none());
    }
}
