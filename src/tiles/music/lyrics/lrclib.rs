//! Asks lrclib.net for the lyrics of a song.
use super::Song;
use crate::update::download::{self, encode};
use serde_json::Value;

const SITE: &str = "https://lrclib.net/api";
/// Another recording of the song would not go at the same pace.
const MAX_DIFFERENCE: f64 = 3.0;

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

/// The first one that has times and lasts the same.
fn choose(songs: &Value, seconds: u32) -> Option<String> {
    let lasts_the_same = |song: &&Value| {
        song["duration"]
            .as_f64()
            .is_some_and(|duration| (duration - f64::from(seconds)).abs() <= MAX_DIFFERENCE)
    };
    songs.as_array()?.iter().filter(lasts_the_same).find_map(timed_lyrics)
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
}
