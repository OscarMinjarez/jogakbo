//! Asks the search of Apple Music, that needs no account, for the genre of a song.
use super::super::lyrics::{artist_names, main_title, Song};
use super::{genres, Style, Unreachable};
use crate::update::download::{self, encode};
use serde_json::Value;

/// With the names of the genres of that country.
const SITE: &str = "https://itunes.apple.com/search?media=music&entity=song&limit=10&country=US";

/// None if they do not have it, or its genre says nothing.
pub fn find(song: &Song) -> Result<Option<Style>, Unreachable> {
    let artist = song.artist.split(", ").next().unwrap_or_default();
    let of_the_song = search(&format!("{} {artist}", main_title(&song.title)))?;
    if let Some(style) = choose(&of_the_song, &song.artist) {
        return Ok(Some(style));
    }
    // the rest of what they sing is usually similar
    Ok(choose(&search(artist)?, &song.artist))
}

fn search(words: &str) -> Result<Value, Unreachable> {
    let text = download::text(&format!("{SITE}&term={}", encode(words))).ok_or(Unreachable)?;
    serde_json::from_str(&text).map_err(|_| Unreachable)
}

/// Only of the same artist: there are many versions of others, for children or karaoke.
fn choose(answer: &Value, artist: &str) -> Option<Style> {
    let wanted = artist_names(artist);
    let songs = answer["results"].as_array()?;
    let mut own = songs.iter().filter(|song| {
        let names = artist_names(song["artistName"].as_str().unwrap_or_default());
        names.iter().any(|name| wanted.contains(name))
    });
    own.find_map(|song| genres::style(song["primaryGenreName"].as_str()?))
}

#[test]
fn versions_of_others_do_not_count() {
    let song = |artist, genre| serde_json::json!({"artistName": artist, "primaryGenreName": genre});
    let answer = serde_json::json!({"results": [
        song("Rockabye Baby!", "Children's Music"),
        song("Eslabon Armado & Peso Pluma", "Soundtrack"),
        song("Eslabon Armado & Peso Pluma", "Música Mexicana"),
    ]});
    assert_eq!(choose(&answer, "Eslabón Armado, Otro"), Some(Style::Banda));
    assert_eq!(choose(&answer, "Bad Bunny"), None);
}
