//! Only what is known and makes sense gets in; the rest is dropped.
use super::base64;
use crate::tiles::messages::find_app;
use crate::tiles::music::{COVER_HEIGHT, COVER_WIDTH, PHOTO_HEIGHT, PHOTO_WIDTH};
use serde_json::{json, Value};

const MAX_PROGRAMS: usize = 32;

/// Returns the name of the file and what to store in it.
pub fn check(line: &[u8]) -> Option<(&'static str, Value)> {
    let data: Value = serde_json::from_slice(line).ok()?;
    if let Some(weather) = data.get("weather") {
        return Some((".weather", check_weather(weather)?));
    }
    if let Some(pc) = data.get("pc") {
        return Some((".pc", check_pc(pc)?));
    }
    if let Some(apps) = data.get("apps") {
        return Some((".apps", check_apps(apps)?));
    }
    if let Some(messages) = data.get("messages") {
        return Some((".messages", check_messages(messages)?));
    }
    if let Some(volumes) = data.get("volumes") {
        return Some((".volumes", check_volumes(volumes)?));
    }
    if let Some(mic) = data.get("mic") {
        return Some((".mic", check_mic(mic)?));
    }
    if let Some(beat) = data.get("beat") {
        return Some((".beat", check_beat(beat)?));
    }
    if let Some(photo) = data.get("photo") {
        let mut checked = check_image(photo, PHOTO_WIDTH, PHOTO_HEIGHT)?;
        checked["id"] = photo["id"].as_u64()?.into();
        return Some((".photo", checked));
    }
    Some((".music", check_music(&data)?))
}

/// The text, shortened; empty if it is something else.
fn text(value: &Value, max_length: usize) -> String {
    value.as_str().unwrap_or("").chars().take(max_length).collect()
}

fn number(value: &Value, min: f64, max: f64) -> Option<f64> {
    value.as_f64().filter(|number| (min..=max).contains(number))
}

fn check_weather(weather: &Value) -> Option<Value> {
    let temperature = weather["temp"].as_i64().filter(|degrees| (-99..=199).contains(degrees))?;
    Some(json!({"temp": temperature, "text": text(&weather["text"], 40), "day": weather["day"].as_bool()?}))
}

fn check_pc(pc: &Value) -> Option<Value> {
    Some(json!({
        "cpu": number(&pc["cpu"], 0.0, 100.0)?,
        "used": number(&pc["used"], 0.0, 1e5)?,
        "total": number(&pc["total"], 0.0, 1e5).filter(|&total| total > 0.0)?,
        // not every PC says it
        "utc": pc["utc"].as_i64().filter(|minutes| (-900..=900).contains(minutes))?,
    }))
}

fn check_apps(apps: &Value) -> Option<Value> {
    let check_app = |app: &Value| {
        app["name"].as_str().filter(|name| !name.is_empty())?;
        Some(json!({
            "name": text(&app["name"], 60),
            "count": app["count"].as_u64()?.min(9999),
            "mb": number(&app["mb"], 0.0, 1e8)?,
            "cpu": number(&app["cpu"], 0.0, 100.0)?,
        }))
    };
    let apps: Vec<_> = apps.as_array()?.iter().take(MAX_PROGRAMS).filter_map(check_app).collect();
    Some(json!({"apps": apps}))
}

/// Never the text of a message, even if it came.
fn check_messages(messages: &Value) -> Option<Value> {
    let check_count = |notices: &Value| {
        let app = find_app(&notices["app"])?;
        Some(json!({"app": app.key, "count": notices["count"].as_u64()?.min(9999)}))
    };
    let check_last = |last: &Value| {
        let app = find_app(&last["app"])?;
        let age = last["age"].as_f64()?.clamp(0.0, 1e8);
        Some(json!({"app": app.key, "from": text(&last["from"], 80), "age": age}))
    };
    let apps: Vec<_> = messages["apps"].as_array()?.iter().filter_map(check_count).collect();
    Some(json!({"apps": apps, "last": check_last(&messages["last"])}))
}

fn check_volumes(volumes: &Value) -> Option<Value> {
    let check_volume = |volume: &Value| {
        volume["name"].as_str()?;
        Some(json!({
            "name": text(&volume["name"], 40),
            "level": number(&volume["level"], 0.0, 100.0)?,
            "mute": volume["mute"].as_bool()?,
        }))
    };
    let volumes: Vec<_> = volumes.as_array()?.iter().take(MAX_PROGRAMS).filter_map(check_volume).collect();
    Some(json!({"volumes": volumes}))
}

fn check_mic(mic: &Value) -> Option<Value> {
    // not every PC says how loud it is
    let level = mic["level"].as_u64().map(|level| level.min(10));
    Some(json!({"muted": mic["muted"].as_bool()?, "in_use": mic["in_use"].as_bool()?, "level": level}))
}

fn check_beat(beat: &Value) -> Option<Value> {
    let mut checked = json!({
        "level": number(&beat["level"], 0.0, 100.0)?,
        "energy": number(&beat["energy"], 0.0, 100.0)?,
    });
    // only when the rhythm is clear
    if let Some((bpm, next)) = number(&beat["bpm"], 30.0, 300.0).zip(number(&beat["next"], 0.0, 2000.0)) {
        (checked["bpm"], checked["next"]) = (bpm.into(), next.into());
    }
    Some(checked)
}

fn check_music(music: &Value) -> Option<Value> {
    let state = match music["state"].as_str()? {
        state @ ("playing" | "paused") => state,
        _ => "none",
    };
    let seconds = |name: &str| match music.get(name) {
        None => Some(0.0),
        Some(value) => value.as_f64().map(|seconds| seconds.clamp(0.0, 1e7)),
    };
    let mut checked = json!({
        "state": state,
        "app": text(&music["app"], 12),
        "title": text(&music["title"], 200),
        "artist": text(&music["artist"], 200),
        "pos": seconds("pos")?,
        "dur": seconds("dur")?,
    });
    if let Some(cover) = music.get("img").filter(|cover| !cover.is_null()) {
        base64::decode(cover["px"].as_str()?)?;
        if let Some(mut image) = check_image(cover, COVER_WIDTH, COVER_HEIGHT) {
            image["photo"] = cover["photo"].as_u64().into();
            checked["img"] = image;
        }
    }
    Some(checked)
}

/// Up to this size.
fn check_image(image: &Value, max_width: usize, max_height: usize) -> Option<Value> {
    let (width, height) = (image["w"].as_u64()? as usize, image["h"].as_u64()? as usize);
    let pixels = image["px"].as_str()?;
    let is_small = (1..=max_width).contains(&width) && (1..=max_height).contains(&height);
    let is_whole = is_small && base64::decode(pixels)?.len() == width * height * 3;
    is_whole.then(|| json!({"w": width, "h": height, "px": pixels}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_lines_are_dropped() {
        for line in [
            "",
            "{",
            "[]",
            "3",
            r#"{"state":5}"#,
            r#"{"weather":{"temp":"x"}}"#,
            r#"{"weather":{"temp":21,"text":"a"}}"#,
            r#"{"state":"playing","pos":"x"}"#,
            r#"{"messages":{}}"#,
            r#"{"mic":{"muted":true}}"#,
            r#"{"apps":3}"#,
            r#"{"messages":{"apps":3}}"#,
            r#"{"pc":{"cpu":101,"used":1,"total":2,"utc":0}}"#,
            r#"{"pc":{"cpu":1,"used":1,"total":0,"utc":0}}"#,
            r#"{"state":"playing","img":{"w":58,"h":63,"px":"??"}}"#,
        ] {
            assert!(check(line.as_bytes()).is_none(), "{line}");
        }
    }

    #[test]
    fn music() {
        let line = r#"{"state":"playing","title":"\u00e1","img":{"w":1,"h":1,"px":"AAEC"}}"#;
        let (name, music) = check(line.as_bytes()).unwrap();
        assert_eq!((name, &music["title"], &music["img"]["w"]), (".music", &json!("á"), &json!(1)));
        let wrong_size = br#"{"state":"playing","img":{"w":2,"h":1,"px":"AAEC"}}"#;
        assert!(check(wrong_size).unwrap().1.get("img").is_none());
        let photo = check(br#"{"photo":{"id":7,"w":1,"h":1,"px":"AAEC","x":1}}"#).unwrap();
        assert_eq!(photo, (".photo", json!({"id": 7, "w": 1, "h": 1, "px": "AAEC"})));
        assert!(check(br#"{"photo":{"id":7,"w":999,"h":1,"px":"AAEC"}}"#).is_none());
    }

    #[test]
    fn messages_without_their_text() {
        let line = br#"{"messages":{"apps":[{"app":"whatsapp","count":2},{"app":"other","count":1},{"app":"discord","count":-1}],"last":{"app":"whatsapp","from":"Ana","age":3,"text":"secret"}}}"#;
        let expected = json!({
            "apps": [{"app": "whatsapp", "count": 2}],
            "last": {"app": "whatsapp", "from": "Ana", "age": 3.0},
        });
        assert_eq!(check(line), Some((".messages", expected)));
    }

    #[test]
    fn microphone() {
        for (line, level) in [
            (r#"{"mic":{"muted":false,"in_use":true,"level":4}}"#, json!(4)),
            (r#"{"mic":{"muted":false,"in_use":true,"level":99}}"#, json!(10)),
            (r#"{"mic":{"muted":false,"in_use":true}}"#, Value::Null),
        ] {
            let expected = json!({"muted": false, "in_use": true, "level": level});
            assert_eq!(check(line.as_bytes()), Some((".mic", expected)));
        }
    }

    #[test]
    fn beats() {
        let known = br#"{"beat":{"level":50,"energy":70,"bpm":126,"next":210,"x":1}}"#;
        let expected = json!({"level": 50.0, "energy": 70.0, "bpm": 126.0, "next": 210.0});
        assert_eq!(check(known), Some((".beat", expected)));
        let wrong = br#"{"beat":{"level":50,"energy":70,"bpm":9999,"next":210}}"#;
        assert_eq!(check(wrong), Some((".beat", json!({"level": 50.0, "energy": 70.0}))));
        assert!(check(br#"{"beat":{"level":101,"energy":70}}"#).is_none());
    }

    #[test]
    fn apps() {
        let line = br#"{"apps":[{"name":"A","count":2,"mb":512,"cpu":1.5,"path":"x"},{"name":"B","count":1,"mb":-1,"cpu":0},{"name":"","count":1,"mb":1,"cpu":0}]}"#;
        let expected = json!({"apps": [{"name": "A", "count": 2, "mb": 512.0, "cpu": 1.5}]});
        assert_eq!(check(line), Some((".apps", expected)));
    }

    #[test]
    fn volumes() {
        let line =
            br#"{"volumes":[{"name":"PC","level":50,"mute":false},{"name":"X","level":101,"mute":false}]}"#;
        let expected = json!({"volumes": [{"name": "PC", "level": 50.0, "mute": false}]});
        assert_eq!(check(line), Some((".volumes", expected)));
    }
}
