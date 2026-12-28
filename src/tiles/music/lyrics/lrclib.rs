//! Asks lrclib.net for the lyrics of a song.
use super::lines::times;
use super::Song;
use crate::update::download::{self, encode};
use serde_json::Value;

const SITE: &str = "https://lrclib.net/api";
/// Another recording of the song would not go at the same pace.
const MAX_DIFFERENCE: f64 = 3.0;
/// The same if only the silence at the end changes.
const MAX_END_DIFFERENCE: f64 = 20.0;

pub struct Unreachable;

/// The lyrics with the time of each line, or None if they do not have them.
pub fn find(song: &Song) -> Result<Option<String>, Unreachable> {
    let query = format!("track_name={}&artist_name={}", encode(&song.title), encode(&song.artist));
    let exact = get(&format!("{SITE}/get?{query}&duration={}", song.seconds));
    if let Some(lyrics) = exact.as_ref().and_then(timed_lyrics) {
        return Ok(Some(lyrics));
    }
    // for an unknown song, the first one fails in the same way as without internet; this one does not
    let similar = get(&format!("{SITE}/search?{query}")).ok_or(Unreachable)?;
    Ok(choose(&similar, song.seconds))
}

fn get(url: &str) -> Option<Value> {
    serde_json::from_str(&download::text(url)?).ok()
}

/// The one that has times and lasts the same or, if there is none, one where only the end is longer.
fn choose(songs: &Value, seconds: u32) -> Option<String> {
    let seconds = f64::from(seconds);
    let versions: Vec<Version> = songs.as_array()?.iter().filter_map(Version::new).collect();
    let mut near = versions.iter().filter(|version| version.difference(seconds) <= MAX_DIFFERENCE);
    let chosen = near.next().or_else(|| with_another_end(&versions, seconds));
    chosen.map(|version| version.lyrics.clone())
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
    let closer = |a: &&Version, b: &&Version| a.difference(seconds).total_cmp(&b.difference(seconds));
    versions.iter().filter(fits).min_by(closer)
}

/// One of the recordings of a song.
struct Version {
    duration: f64,
    lyrics: String,
    /// The second of each line.
    times: Vec<f64>,
}

impl Version {
    /// None if its lyrics have no times.
    fn new(song: &Value) -> Option<Version> {
        let lyrics = timed_lyrics(song)?;
        Some(Version { duration: song["duration"].as_f64()?, times: times(&lyrics), lyrics })
    }

    fn difference(&self, seconds: f64) -> f64 {
        (self.duration - seconds).abs()
    }
}

fn timed_lyrics(song: &Value) -> Option<String> {
    song["syncedLyrics"].as_str().filter(|lyrics| !lyrics.is_empty()).map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_recording_that_lasts_the_same() {
        let songs = json!([
            {"duration": 250.0, "syncedLyrics": "[00:01.00] live"},
            {"duration": 201.0, "syncedLyrics": null},
            {"duration": 202.0, "syncedLyrics": "[00:01.00] this one"},
        ]);
        assert_eq!(choose(&songs, 200).as_deref(), Some("[00:01.00] this one"));
        assert_eq!(choose(&songs, 300), None);
        assert_eq!(choose(&json!({"error": 1}), 200), None);
    }

    #[test]
    fn versions_where_only_the_end_changes() {
        let song = |duration: f64, lyrics: &str| json!({"duration": duration, "syncedLyrics": lyrics});
        let (one, other) = ("[00:16.89] a\n[03:24.89] b", "[00:11.66] a\n[02:45.45] b");
        let songs = json!([song(243.0, one), song(172.0, other), song(231.0, one), song(233.0, other)]);
        assert_eq!(choose(&songs, 225).as_deref(), Some(one));
        // it would end before the last line, or it is too different
        assert_eq!(choose(&songs, 204), None);
        assert_eq!(choose(&songs, 270), None);
        // nobody else says that those times are right
        assert_eq!(choose(&json!([song(231.0, one), song(233.0, one)]), 225), None);
    }
}
