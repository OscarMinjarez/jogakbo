//! What is playing: every player of the desktop says it through D-Bus (MPRIS), browsers included.
use super::cover::{Cover, Images};
use super::dbus::{Bus, Target};
use super::feeder::Output;
use serde_json::{json, Value};
use std::io;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const PERIOD: Duration = Duration::from_secs(1);
const REPEAT: Duration = Duration::from_secs(10);
/// A difference larger than this, in seconds, is that someone moved to another part of the song.
const JUMP: f64 = 2.0;

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const OBJECT: &str = "/org/mpris/MediaPlayer2";
const ABOUT: &str = "org.mpris.MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
/// It repeats what others say.
const REPEATER: &str = "playerctld";
/// How the names of the browsers in the bus start.
const BROWSERS: [&str; 15] = [
    "brave",
    "chrome",
    "chromium",
    "edge",
    "epiphany",
    "falkon",
    "firefox",
    "google-chrome",
    "librewolf",
    "microsoft-edge",
    "msedge",
    "opera",
    "plasma-browser-integration",
    "vivaldi",
    "zen",
];

/// The name in the bus of the one that is shown, which is the one that the buttons control.
static SHOWN: Mutex<Option<String>> = Mutex::new(None);

#[derive(Clone, PartialEq, Debug)]
struct Track {
    /// Name of its player in the bus.
    player: String,
    playing: bool,
    title: String,
    artist: String,
    /// Address of the cover; empty if there is none.
    art: String,
    /// In seconds, as the next one; 0 if it is not known.
    position: f64,
    duration: f64,
}

pub fn work(output: Output) {
    let mut bus = None;
    let mut shown: Option<Track> = None;
    let mut cover = Cover::default();
    let mut app = String::new();
    let mut sent = Sent::default();
    loop {
        if bus.is_none() {
            bus = Bus::connect().ok();
        }
        let tracks = bus.as_mut().map_or(Ok(vec![]), tracks).unwrap_or_else(|_| {
            bus = None; // the session may have ended
            vec![]
        });
        let track = choose(tracks, shown.as_ref().map(|track| track.player.as_str()));
        if let (Some(track), Some(bus)) = (&track, &mut bus) {
            if shown.as_ref().is_none_or(|shown| shown.player != track.player) {
                app = app_name(bus, &track.player);
            }
        }
        *SHOWN.lock().unwrap() = track.as_ref().map(|track| track.player.clone());
        let image = cover.follow(track.as_ref().map_or("", |track| &track.art));
        if sent.is_old(track.as_ref(), &image) {
            // only once for each song: it is much bigger
            let is_new = image != sent.image;
            if let Some(images) = image.as_ref().filter(|_| is_new) {
                if !output.send(&images.photo) {
                    return;
                }
            }
            if !output.send(&describe(track.as_ref(), &app, &image)) {
                return;
            }
            sent = Sent { at: Some(Instant::now()), track: track.clone(), image };
        }
        shown = track;
        thread::sleep(PERIOD);
    }
}

/// "play" (or pause), "next" or "previous", for the player that is shown.
pub fn ask(action: &'static str) {
    thread::spawn(move || {
        let player = SHOWN.lock().unwrap().clone();
        let method = match action {
            "next" => "Next",
            "previous" => "Previous",
            _ => "PlayPause",
        };
        if let (Some(player), Ok(mut bus)) = (player, Bus::connect()) {
            let _ = bus.call([&player, OBJECT, PLAYER, method], &[]);
        }
    });
}

/// What was sent the last time.
#[derive(Default)]
struct Sent {
    at: Option<Instant>,
    track: Option<Track>,
    image: Option<Arc<Images>>,
}

impl Sent {
    fn is_old(&self, track: Option<&Track>, image: &Option<Arc<Images>>) -> bool {
        let Some(elapsed) = self.at.map(|at| at.elapsed()) else { return true };
        elapsed >= REPEAT || self.image != *image || has_changed(self.track.as_ref(), track, elapsed)
    }
}

fn has_changed(before: Option<&Track>, now: Option<&Track>, elapsed: Duration) -> bool {
    let (Some(before), Some(now)) = (before, now) else { return before != now };
    let expected = before.position + if before.playing { elapsed.as_secs_f64() } else { 0.0 };
    let same_song = Track { position: 0.0, ..before.clone() } == Track { position: 0.0, ..now.clone() };
    !same_song || (now.position - expected).abs() > JUMP
}

fn tracks(bus: &mut Bus) -> io::Result<Vec<Track>> {
    const LIST: Target =
        ["org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "ListNames"];
    let names = bus.call(LIST, &[])?;
    let names = names.first().and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
    let players = names.filter(|name| name.strip_prefix(PREFIX).is_some_and(|name| name != REPEATER));
    // one that does not answer does not hide the others
    Ok(players.filter_map(|name| read(name, &bus.properties(name, OBJECT, PLAYER).ok()?)).collect())
}

/// None if it is stopped or does not say what it plays.
fn read(player: &str, properties: &Value) -> Option<Track> {
    const MICROSECONDS: f64 = 1e6;
    let playing = match properties["PlaybackStatus"].as_str()? {
        "Playing" => true,
        "Paused" => false,
        _ => return None,
    };
    let song = &properties["Metadata"];
    let title = song["xesam:title"].as_str().filter(|title| !title.is_empty())?;
    let artists = song["xesam:artist"].as_array().into_iter().flatten().filter_map(Value::as_str);
    // it should be a list, but not everyone knows
    let artist = song["xesam:artist"].as_str().map(String::from);
    let seconds = |value: &Value| value.as_f64().map_or(0.0, |number| number / MICROSECONDS).max(0.0);
    let duration = seconds(&song["mpris:length"]);
    let position = seconds(&properties["Position"]);
    Some(Track {
        player: player.into(),
        playing,
        title: title.into(),
        artist: artist.unwrap_or_else(|| artists.collect::<Vec<_>>().join(", ")),
        art: song["mpris:artUrl"].as_str().unwrap_or("").into(),
        position: if duration > 0.0 { position.min(duration) } else { position },
        duration,
    })
}

/// The one that plays or, in silence, the last one that did.
fn choose(mut tracks: Vec<Track>, last: Option<&str>) -> Option<Track> {
    tracks.sort_by_key(|track| (!track.playing, Some(track.player.as_str()) != last));
    tracks.into_iter().next()
}

/// "Spotify", "Browser" or how the player calls itself.
fn app_name(bus: &mut Bus, player: &str) -> String {
    if let Some(known) = known_app(player) {
        return known.into();
    }
    let about = bus.properties(player, OBJECT, ABOUT).unwrap_or_default();
    about["Identity"].as_str().unwrap_or("").into()
}

fn known_app(player: &str) -> Option<&'static str> {
    let name = player.strip_prefix(PREFIX)?.to_lowercase();
    if name == "spotify" || name.starts_with("spotify.") {
        return Some("Spotify");
    }
    BROWSERS.iter().any(|browser| name.starts_with(browser)).then_some("Browser")
}

fn describe(track: Option<&Track>, app: &str, image: &Option<Arc<Images>>) -> Value {
    let Some(track) = track else { return json!({"state": "none"}) };
    json!({
        "state": if track.playing { "playing" } else { "paused" },
        "app": app,
        "title": track.title,
        "artist": track.artist,
        "pos": track.position,
        "dur": track.duration,
        "img": image.as_ref().map(|images| &images.cover),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(player: &str, playing: bool) -> Track {
        let properties = json!({
            "PlaybackStatus": if playing { "Playing" } else { "Paused" },
            "Position": 12_500_000,
            "Metadata": {"xesam:title": "Song", "xesam:artist": ["Ana", "Leo"], "mpris:length": 200_000_000u64},
        });
        read(player, &properties).unwrap()
    }

    #[test]
    fn reading() {
        let track = track("a", true);
        assert_eq!((track.position, track.duration, track.artist.as_str()), (12.5, 200.0, "Ana, Leo"));
        assert_eq!(read("a", &json!({"PlaybackStatus": "Stopped"})), None);
        assert_eq!(read("a", &json!({"PlaybackStatus": "Playing", "Metadata": {}})), None);
    }

    #[test]
    fn the_one_that_plays_goes_first() {
        let chosen = |tracks: &[(&str, bool)], last| {
            let tracks = tracks.iter().map(|(player, playing)| track(player, *playing)).collect();
            choose(tracks, last).map(|track| track.player)
        };
        assert_eq!(chosen(&[("a", false), ("b", true)], Some("a")).as_deref(), Some("b"));
        assert_eq!(chosen(&[("a", true), ("b", true)], Some("b")).as_deref(), Some("b"));
        assert_eq!(chosen(&[("a", false), ("b", false)], Some("b")).as_deref(), Some("b"));
        assert_eq!(chosen(&[], Some("b")), None);
    }

    #[test]
    fn only_changes_are_sent() {
        let before = track("a", true);
        let after = Track { position: before.position + 3.0, ..before.clone() };
        let second = Duration::from_secs(1);
        assert!(!has_changed(Some(&before), Some(&after), 3 * second));
        assert!(has_changed(Some(&before), Some(&after), second / 2));
        assert!(has_changed(Some(&before), Some(&track("a", false)), second));
        assert!(has_changed(Some(&before), None, second));
        assert!(!has_changed(None, None, second));
    }

    #[test]
    fn names() {
        for (name, expected) in [
            ("spotify", Some("Spotify")),
            ("brave.instance123", Some("Browser")),
            ("firefox.instance_1_42", Some("Browser")),
            ("vlc", None),
        ] {
            assert_eq!(known_app(&format!("{PREFIX}{name}")), expected, "{name}");
        }
    }
}
