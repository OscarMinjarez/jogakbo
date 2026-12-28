//! Other places with lyrics, for the songs that lrclib.net does not have. Only if jogakbo.conf has
//! "lyrics_backup = yes", because the title and the artist are sent there too.
use super::matching::is_same;
use super::Song;
use crate::update::download::{self, encode};
use serde_json::Value;

/// From the one that knows more songs.
const SOURCES: [fn(&Song) -> Option<String>; 3] = [from_lrcmux, from_lrc_red, from_netease];

/// With the time of each line, as in lrclib.net. None if nobody has them or answers.
pub fn find(song: &Song) -> Option<String> {
    SOURCES.iter().find_map(|source| source(song))
}

/// Deezer, KuGou and YouTube Music.
fn from_lrcmux(song: &Song) -> Option<String> {
    let (title, artist) = (encode(&song.title), encode(&song.artist));
    let address = "https://api.lrcmux.dev/get";
    read_lrcmux(&get(&format!("{address}?title={title}&artist={artist}&duration={}", song.seconds))?, song)
}

/// It may answer with another song, or with lyrics without times.
fn read_lrcmux(answer: &Value, song: &Song) -> Option<String> {
    let track = &answer["track"];
    let is_timed = matches!(answer["meta"]["level"].as_str(), Some("line" | "word"));
    if !is_timed || !is_same(song, text(track, "title"), text(track, "artist"), track["duration"].as_f64()) {
        return None;
    }
    let lines = answer["lines"].as_array()?.iter();
    write(lines.filter_map(|line| Some((line["start"].as_f64()? / 1000.0, line["text"].as_str()?))))
}

fn from_lrc_red(song: &Song) -> Option<String> {
    let found = get(&format!("https://lrc.red/search.json?q={}", query(song)))?;
    let id = choose_lrc_red(&found, song)?;
    read_lrc_red(&get(&format!("https://lrc.red/s/{id}.song.json"))?)
}

fn choose_lrc_red<'a>(found: &'a Value, song: &Song) -> Option<&'a str> {
    let mut hits = found["hits"].as_array()?.iter();
    let hit =
        hits.find(|hit| is_same(song, text(hit, "title"), text(hit, "artist"), hit["duration"].as_f64()))?;
    // it becomes part of an address
    hit["isrc"].as_str().filter(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_alphanumeric()))
}

fn read_lrc_red(answer: &Value) -> Option<String> {
    let lines = answer["lyrics"]["lines"].as_array()?.iter().filter(|line| line["timed"] != false);
    write(lines.filter_map(|line| Some((line["begin"].as_f64()?, line["text"].as_str()?))))
}

/// NetEase Cloud Music.
fn from_netease(song: &Song) -> Option<String> {
    const SITE: &str = "https://music.163.com/api";
    let found = get(&format!("{SITE}/cloudsearch/pc?type=1&limit=10&s={}", query(song)))?;
    let id = choose_netease(&found, song)?;
    let answer = get(&format!("{SITE}/song/lyric/v1?id={id}&lv=-1&yv=-1"))?;
    let lyrics = answer["lrc"]["lyric"].as_str()?;
    lyrics.lines().any(|line| line.starts_with("[0")).then(|| lyrics.into())
}

fn choose_netease(found: &Value, song: &Song) -> Option<u64> {
    let is_wanted = |other: &&Value| {
        let artists = other["ar"].as_array().into_iter().flatten().map(|artist| text(artist, "name"));
        let artists = artists.collect::<Vec<_>>().join(", ");
        is_same(song, text(other, "name"), &artists, other["dt"].as_f64().map(|duration| duration / 1000.0))
    };
    found["result"]["songs"].as_array()?.iter().find(is_wanted)?["id"].as_u64()
}

fn get(url: &str) -> Option<Value> {
    serde_json::from_str(&download::text(url)?).ok()
}

fn query(song: &Song) -> String {
    encode(&format!("{} {}", song.title, song.artist))
}

fn text<'a>(data: &'a Value, name: &str) -> &'a str {
    data[name].as_str().unwrap_or("")
}

/// None if there is no line.
fn write<'a>(lines: impl Iterator<Item = (f64, &'a str)>) -> Option<String> {
    let mut lyrics = String::new();
    for (second, line) in lines.filter(|(second, _)| *second >= 0.0) {
        let minutes = (second / 60.0) as u32;
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        lyrics += &format!("[{minutes:02}:{:05.2}] {line}\n", (second % 60.0).min(59.99));
    }
    (!lyrics.is_empty()).then_some(lyrics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn song() -> Song {
        Song::new("A Song - Radio Edit", "Someone, Other", 200.0).unwrap()
    }

    #[test]
    fn lrcmux() {
        let mut answer = json!({
            "meta": {"level": "word"},
            "track": {"title": "A Song", "artist": "Someone", "duration": 201},
            "lines": [{"start": 1500, "text": "one"}, {"start": null, "text": "?"}, {"start": 61250, "text": "two"}],
        });
        assert_eq!(read_lrcmux(&answer, &song()).as_deref(), Some("[00:01.50] one\n[01:01.25] two\n"));
        answer["track"]["duration"] = json!(300);
        assert_eq!(read_lrcmux(&answer, &song()), None);
        answer["track"]["duration"] = json!(200);
        answer["meta"]["level"] = json!("none");
        assert_eq!(read_lrcmux(&answer, &song()), None);
    }

    #[test]
    fn lrc_red() {
        let hit =
            |title: &str, id: &str| json!({"title": title, "artist": "Other", "duration": 200.4, "isrc": id});
        let found = json!({"hits": [hit("Another", "AA1"), hit("A song", "BB2")]});
        assert_eq!(choose_lrc_red(&found, &song()), Some("BB2"));
        assert_eq!(choose_lrc_red(&json!({"hits": [hit("A song", "../x")]}), &song()), None);
        let answer = json!({"lyrics": {"lines": [
            {"begin": 1.0, "text": "guessed", "timed": false}, {"begin": 2.0, "text": "two\nlines", "timed": true},
        ]}});
        assert_eq!(read_lrc_red(&answer).as_deref(), Some("[00:02.00] two lines\n"));
        assert_eq!(read_lrc_red(&json!({"lyrics": null})), None);
    }

    #[test]
    fn netease() {
        let found = json!({"result": {"songs": [
            {"name": "A Song", "ar": [{"name": "A cover"}], "dt": 200_000, "id": 1},
            {"name": "A Song", "ar": [{"name": "X"}, {"name": "Someone"}], "dt": 199_000, "id": 2},
        ]}});
        assert_eq!(choose_netease(&found, &song()), Some(2));
        assert_eq!(choose_netease(&json!({"result": {}}), &song()), None);
    }
}
