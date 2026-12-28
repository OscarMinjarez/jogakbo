//! Asks lrclib.net for the lyrics of a song.
use super::lines::times;
use super::Song;
use crate::update::download::{self, encode};
use serde_json::Value;
use std::cmp::Ordering;

const SITE: &str = "https://lrclib.net/api";
/// Another recording of the song would not go at the same pace.
pub const MAX_DIFFERENCE: f64 = 3.0;
/// The same if only the silence at the end changes.
const MAX_END_DIFFERENCE: f64 = 20.0;
/// Something else would say other things, such as a mix of several songs.
const MAX_PLAIN_DIFFERENCE: f64 = 90.0;

pub struct Unreachable;

pub enum Found {
    /// With the time of each line.
    Timed(String),
    Plain(String),
}

/// The lyrics, with times if there are any, or None if they do not have them.
pub fn find(song: &Song) -> Result<Option<Found>, Unreachable> {
    let seconds = f64::from(song.seconds);
    let query = query(&song.title, &song.artist);
    let exact = get(&format!("{SITE}/get?{query}&duration={}", song.seconds));
    let mut known: Vec<Version> = exact.as_ref().and_then(Version::new).into_iter().collect();
    if let Some(version) = that_lasts(&known, seconds) {
        return Ok(version.timed());
    }
    known.extend(search(&query)?);
    if let Some(version) = that_lasts(&known, seconds).or_else(|| with_another_end(&known, seconds)) {
        return Ok(version.timed());
    }
    let (title, artist) = (plain_title(&song.title), first_artist(&song.artist));
    if (title, artist) != (&song.title, &song.artist) {
        // what was removed may say that it is another recording: only if it lasts the same
        known.extend(search(&self::query(title, artist))?);
        if let Some(version) = that_lasts(&known, seconds) {
            return Ok(version.timed());
        }
    }
    Ok(plain(&known, seconds))
}

/// The text of the most similar one: other recordings usually say the same.
fn plain(versions: &[Version], seconds: f64) -> Option<Found> {
    let has_text =
        |version: &&Version| version.plain.is_some() && version.difference(seconds) <= MAX_PLAIN_DIFFERENCE;
    let closest = versions.iter().filter(has_text).min_by(|a, b| closer(a, b, seconds))?;
    closest.plain.clone().map(Found::Plain)
}

fn query(title: &str, artist: &str) -> String {
    format!("track_name={}&artist_name={}", encode(title), encode(artist))
}

/// For an unknown song it answers with an empty list, so an error is that there is no internet.
fn search(query: &str) -> Result<Vec<Version>, Unreachable> {
    get(&format!("{SITE}/search?{query}")).as_ref().map(versions).ok_or(Unreachable)
}

/// Without what Spotify adds: "Song (feat. Someone) - 2011 Remaster".
fn plain_title(title: &str) -> &str {
    let guest = ["(feat", "[feat", "(ft.", "[ft.", "(with ", "[with ", "(con "];
    let ends = guest.into_iter().chain([" - "]).filter_map(|mark| title.find(mark));
    let plain = title[..ends.min().unwrap_or(title.len())].trim();
    if plain.is_empty() {
        title
    } else {
        plain
    }
}

fn first_artist(artists: &str) -> &str {
    artists.split_once(", ").map_or(artists, |(first, _)| first)
}

fn get(url: &str) -> Option<Value> {
    serde_json::from_str(&download::text(url)?).ok()
}

fn versions(songs: &Value) -> Vec<Version> {
    songs.as_array().into_iter().flatten().filter_map(Version::new).collect()
}

/// One with times that lasts the same.
fn that_lasts(versions: &[Version], seconds: f64) -> Option<&Version> {
    let mut near = versions.iter().filter(|version| version.difference(seconds) <= MAX_DIFFERENCE);
    near.find(|version| version.timed.is_some())
}

fn closer(a: &Version, b: &Version, seconds: f64) -> Ordering {
    a.difference(seconds).total_cmp(&b.difference(seconds))
}

/// When versions that do not last the same are sung at the same times, only their silence at the
/// end changes: they are also right for this song.
fn with_another_end(versions: &[Version], seconds: f64) -> Option<&Version> {
    let is_shared = |version: &Version| {
        let mut others = versions.iter().filter(|other| other.times == version.times);
        others.any(|other| other.difference(version.duration) > MAX_DIFFERENCE)
    };
    let fits = |version: &&Version| {
        version.difference(seconds) <= MAX_END_DIFFERENCE
            && version.times.last().is_some_and(|last| *last < seconds)
            && is_shared(version)
    };
    versions.iter().filter(fits).min_by(|a, b| closer(a, b, seconds))
}

/// One of the recordings of a song.
struct Version {
    duration: f64,
    timed: Option<String>,
    plain: Option<String>,
    /// The second of each line.
    times: Vec<f64>,
}

impl Version {
    fn new(song: &Value) -> Option<Version> {
        let text = |name: &str| song[name].as_str().filter(|text| !text.is_empty()).map(String::from);
        let timed = text("syncedLyrics");
        let times = timed.as_deref().map(times).unwrap_or_default();
        Some(Version { duration: song["duration"].as_f64()?, plain: text("plainLyrics"), timed, times })
    }

    fn timed(&self) -> Option<Found> {
        self.timed.clone().map(Found::Timed)
    }

    fn difference(&self, seconds: f64) -> f64 {
        (self.duration - seconds).abs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn choose(songs: &Value, seconds: f64) -> Option<String> {
        let versions = versions(songs);
        let version = that_lasts(&versions, seconds).or_else(|| with_another_end(&versions, seconds));
        version.and_then(|version| version.timed.clone())
    }

    #[test]
    fn what_spotify_adds() {
        for (title, plain) in [
            ("El Rey - Remasterizado", "El Rey"),
            ("Song (feat. Someone) - Remix", "Song"),
            ("I Will Survive", "I Will Survive"),
            ("(I Can't Get No) Satisfaction", "(I Can't Get No) Satisfaction"),
            (" - ", " - "),
        ] {
            assert_eq!(plain_title(title), plain);
        }
        assert_eq!((first_artist("Queen, David Bowie"), first_artist("Queen")), ("Queen", "Queen"));
    }

    #[test]
    fn only_a_recording_that_lasts_the_same() {
        let songs = json!([
            {"duration": 250.0, "syncedLyrics": "[00:01.00] live"},
            {"duration": 201.0, "syncedLyrics": null},
            {"duration": 202.0, "syncedLyrics": "[00:01.00] this one"},
        ]);
        assert_eq!(choose(&songs, 200.0).as_deref(), Some("[00:01.00] this one"));
        assert_eq!(choose(&songs, 300.0), None);
        assert_eq!(choose(&json!({"error": 1}), 200.0), None);
    }

    #[test]
    fn versions_where_only_the_end_changes() {
        let song = |duration: f64, lyrics: &str| json!({"duration": duration, "syncedLyrics": lyrics});
        let (one, other) = ("[00:16.89] a\n[03:24.89] b", "[00:11.66] a\n[02:45.45] b");
        let songs = json!([song(243.0, one), song(172.0, other), song(231.0, one), song(233.0, other)]);
        assert_eq!(choose(&songs, 225.0).as_deref(), Some(one));
        // it would end before the last line, or it is too different
        assert_eq!(choose(&songs, 204.0), None);
        assert_eq!(choose(&songs, 270.0), None);
        // nobody else says that those times are right
        assert_eq!(choose(&json!([song(231.0, one), song(233.0, one)]), 225.0), None);
    }

    #[test]
    fn the_text_of_the_most_similar_one() {
        let song = |duration: f64, text: &str| json!({"duration": duration, "plainLyrics": text});
        let versions = versions(&json!([song(217.0, "short"), song(275.0, "near"), song(276.0, "")]));
        assert!(matches!(plain(&versions, 276.0), Some(Found::Plain(text)) if text == "near"));
        assert!(plain(&versions, 500.0).is_none());
        assert!(that_lasts(&versions, 276.0).is_none());
    }
}
