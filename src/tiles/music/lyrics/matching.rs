//! Whether two songs are the same one: each place writes the titles and the artists in its own way.
use super::lrclib::MAX_DIFFERENCE;
use super::Song;
use unicode_normalization::UnicodeNormalization;

/// The same title, at least one artist in common and about the same length.
pub fn is_same(song: &Song, title: &str, artist: &str, seconds: Option<f64>) -> bool {
    let lasts_the_same =
        seconds.is_some_and(|seconds| (seconds - f64::from(song.seconds)).abs() <= MAX_DIFFERENCE);
    let wanted = artists(&song.artist);
    lasts_the_same
        && letters(without_notes(title).as_str()) == letters(without_notes(&song.title).as_str())
        && artists(artist).iter().any(|artist| wanted.contains(artist))
}

/// Without what only some places add: "(feat. Somebody)", " - Remastered 2011", " - Radio Edit".
fn without_notes(title: &str) -> String {
    let mut plain = String::new();
    let mut rest = title;
    while let Some(start) = rest.find(['(', '[']) {
        let Some(length) = rest[start..].find([')', ']']) else { break };
        let end = start + length + 1;
        let is_kept = !is_note(&rest[start..end]);
        plain += if is_kept { &rest[..end] } else { rest[..start].trim_end() };
        rest = &rest[end..];
    }
    plain += rest;
    let main = plain.split_once(" - ").filter(|(_, note)| is_note(note)).map(|(main, _)| main.to_string());
    main.unwrap_or(plain).trim().to_string()
}

/// To search it: also without what may say that it is another recording, such as " - Live". Who uses
/// it has to check that it lasts the same.
pub fn main_title(title: &str) -> String {
    let plain = without_notes(title);
    let main = plain.split_once(" - ").map_or(plain.as_str(), |(main, _)| main).trim();
    if main.is_empty() { title } else { main }.to_string()
}

fn is_note(text: &str) -> bool {
    const FIRST: [&str; 6] = ["feat", "ft", "featuring", "with", "con", "from"];
    const ANY: [&str; 5] = [" mono ", " stereo ", " radio edit ", " single version ", " album version "];
    let words = text.to_lowercase();
    let words: Vec<&str> =
        words.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).collect();
    // "remastered", "remasterizado", "remasterisé"
    let is_remaster = words.iter().any(|word| word.starts_with("remaster"));
    let all = format!(" {} ", words.join(" "));
    is_remaster
        || words.first().is_some_and(|first| FIRST.contains(first))
        || ANY.iter().any(|note| all.contains(note))
}

/// Each one of them, written always in the same way.
pub fn artists(text: &str) -> Vec<String> {
    const JOINTS: [&str; 7] = ["feat", "feat.", "ft", "ft.", "featuring", "with", "x"];
    let mut found = vec![];
    for part in text.split([',', ';', '&', '/']) {
        let words: Vec<&str> = part.split_whitespace().collect();
        let names = words.split(|word| JOINTS.contains(&word.to_lowercase().as_str()));
        found.extend(names.map(|name| letters(&name.concat())).filter(|name| !name.is_empty()));
    }
    found
}

/// Without accents, spaces nor punctuation.
fn letters(text: &str) -> String {
    text.nfkd().filter(|character| character.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles() {
        for (title, plain) in [
            ("Get Lucky (feat. Somebody & Other) - Radio Edit", "Get Lucky"),
            ("Here Comes The Sun - Remastered 2009", "Here Comes The Sun"),
            ("A Song (2011 Remaster) [Live]", "A Song [Live]"),
            ("El Rey - Remasterizado", "El Rey"),
            ("El Rey (Versión Remasterizada 2010)", "El Rey"),
            ("A Song - Live", "A Song - Live"),
            ("(I Can't Get No) Satisfaction", "(I Can't Get No) Satisfaction"),
            ("Open (never closed", "Open (never closed"),
        ] {
            assert_eq!(without_notes(title), plain);
        }
    }

    #[test]
    fn titles_to_search() {
        for (title, main) in [
            ("El Rey - Remasterizado", "El Rey"),
            ("Song (feat. Someone) - Remix", "Song"),
            ("Amor Eterno - En Vivo", "Amor Eterno"),
            ("(I Can't Get No) Satisfaction", "(I Can't Get No) Satisfaction"),
            ("(feat. Someone)", "(feat. Someone)"),
        ] {
            assert_eq!(main_title(title), main);
        }
    }

    #[test]
    fn the_same_song() {
        let song = Song::new("Volveré a Amar", "Valentín Elizalde, Otro", 233.0).unwrap();
        assert!(is_same(&song, "VOLVERE A AMAR", "Valentin Elizalde", Some(234.5)));
        assert!(is_same(&song, "Volveré a amar (Remastered)", "Alguien feat. Otro", Some(233.0)));
        assert!(!is_same(&song, "Volveré a amar", "Alguien", Some(233.0)));
        assert!(!is_same(&song, "Volveré a amar (En vivo)", "Otro", Some(233.0)));
        assert!(!is_same(&song, "Volveré a amar", "Otro", Some(260.0)));
        assert!(!is_same(&song, "Volveré a amar", "Otro", None));
    }
}
