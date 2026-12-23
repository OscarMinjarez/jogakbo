//! What arrives, over SSH or from this computer: Claude activity (claude-in) and everything else (feed-in).
use crate::local::run_dir;
use serde_json::{json, Value};
use std::{fs, io::Read, path::Path, time::{Duration, Instant}};

/// claude-in <session> <state> <ms> [previous state]
/// Only accepts letters and digits, and drops notices that arrive late.
pub fn state(a: &[String]) -> Result<(), String> {
    let v = |i: usize| a.get(i).map(String::as_str).unwrap_or("");
    let (id, st, ms, prev) = (v(0), v(1), v(2), v(3));
    let simple = |t: &str| t.len() <= 64 && t.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    let Ok(t) = ms.parse::<u64>() else { return Err("claude-in: bad time".into()) };
    if id.is_empty() || st.is_empty() || ![id, st, prev].into_iter().all(simple) { return Err("claude-in: bad data".into()); }
    let e = |e: std::io::Error| format!("claude-in: {e}");
    let run = &run_dir();
    // reading is enough for the lock: it works even if another user created it
    let path = run.join(".lock");
    let lock = fs::File::open(&path).or_else(|_| fs::OpenOptions::new().create(true).append(true).open(&path)).map_err(e)?;
    let t0 = Instant::now();
    while lock.try_lock().is_err() {
        if t0.elapsed() > Duration::from_secs(2) { return Err("claude-in: busy".into()); }
        std::thread::sleep(Duration::from_millis(10));
    }
    let stamp = run.join(format!(".t-{id}"));
    if fs::read_to_string(&stamp).ok().and_then(|a| a.trim().parse::<u64>().ok()).is_some_and(|a| a > t) { return Ok(()); }
    store(run, &format!(".t-{id}"), ms).map_err(e)?;
    if st == "end" { let _ = fs::remove_file(run.join(id)); return Ok(()); }
    store(run, id, &format!("{st} {ms} {prev}\n")).map_err(e)
}

fn store(run: &Path, name: &str, t: &str) -> std::io::Result<()> {
    let p = run.join(format!(".n-{}-{}", name.trim_start_matches('.'), std::process::id()));
    fs::write(&p, t)?;
    let mut r = fs::rename(&p, run.join(name));
    for _ in 0..10 { // on Windows another program may be looking at the file
        if r.is_ok() || !cfg!(windows) { break; }
        std::thread::sleep(Duration::from_millis(10)); r = fs::rename(&p, run.join(name));
    }
    if r.is_err() { let _ = fs::remove_file(&p); }
    r
}

pub fn base64(t: &str) -> Option<Vec<u8>> {
    let mut r = Vec::with_capacity(t.len() / 4 * 3);
    let (mut n, mut bits) = (0u32, 0);
    for b in t.trim_end_matches('=').bytes() {
        let v = match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' => 62, b'/' => 63, _ => return None };
        n = n << 6 | v as u32; bits += 6;
        if bits >= 8 { bits -= 8; r.push((n >> bits) as u8); }
    }
    Some(r)
}

/// Validates a line and returns the file name and what to store in it.
fn check(l: &[u8]) -> Option<(&'static str, Value)> {
    let m: Value = serde_json::from_slice(l).ok()?;
    let text = |v: &Value, n: usize| v.as_str().unwrap_or("").chars().take(n).collect::<String>();
    if let Some(c) = m.get("weather") {
        let temp = c["temp"].as_i64().filter(|t| (-99..=199).contains(t))?;
        return Some((".weather", json!({"temp": temp, "text": text(&c["text"], 40), "day": c["day"].as_bool()?})));
    }
    if let Some(p) = m.get("pc") {
        let num = |k: &str, max: f64| p[k].as_f64().filter(|v| (0.0..=max).contains(v));
        let utc = p["utc"].as_i64().filter(|v| (-900..=900).contains(v))?;
        return Some((".pc", json!({"cpu": num("cpu", 100.0)?, "used": num("used", 1e5)?, "total": num("total", 1e5).filter(|&t| t > 0.0)?, "utc": utc})));
    }
    if let Some(a) = m.get("messages") {
        let app = |v: &Value| crate::tiles::APPS.iter().find(|x| v["app"] == x.0).map(|x| x.0);
        let apps: Vec<_> = a["apps"].as_array()?.iter().filter_map(|v| Some(json!({"app": app(v)?, "count": v["count"].as_u64()?.min(9999)}))).collect();
        let u = &a["last"];
        let last = app(u).and_then(|n| Some(json!({"app": n, "from": text(&u["from"], 80), "age": u["age"].as_f64()?.clamp(0.0, 1e8)})));
        return Some((".messages", json!({"apps": apps, "last": last})));
    }
    let st = m["state"].as_str()?;
    let num = |k: &str| match m.get(k) { None => Some(0.0), Some(v) => v.as_f64().map(|v| v.clamp(0.0, 1e7)) };
    let mut s = json!({"state": if matches!(st, "playing" | "paused") { st } else { "none" }, "app": text(&m["app"], 12),
        "title": text(&m["title"], 200), "artist": text(&m["artist"], 200), "pos": num("pos")?, "dur": num("dur")?});
    if let Some(i) = m.get("img").filter(|i| !i.is_null()) {
        let (w, h, px) = (i["w"].as_u64()?, i["h"].as_u64()?, i["px"].as_str()?);
        if (1..=58).contains(&w) && (1..=63).contains(&h) && base64(px)?.len() as u64 == w * h * 3 { s["img"] = json!({"w": w, "h": h, "px": px}); }
    }
    Some((".music", s))
}

/// feed-in: from the PC, over SSH.
pub fn feed() -> Result<(), String> {
    // if the PC goes away silently, close after 40 s
    #[cfg(unix)] let ready = || crate::sys::input_ready(40_000);
    #[cfg(windows)] let ready = || true;
    feed_from(std::io::stdin().lock(), &run_dir(), ready)
}
/// Stores each valid line until the source ends or is not ready.
pub fn feed_from(mut source: impl Read, run: &Path, ready: impl Fn() -> bool) -> Result<(), String> {
    let (mut buf, mut t) = (Vec::new(), vec![0; 65536]);
    loop {
        if !ready() { return Ok(()); }
        let n = source.read(&mut t).map_err(|e| e.to_string())?;
        if n == 0 { return Ok(()); }
        buf.extend_from_slice(&t[..n]);
        if buf.len() > 200_000 { return Err("feed-in: line too long".into()); }
        while let Some(i) = buf.iter().position(|&b| b == b'\n') {
            let l: Vec<u8> = buf.drain(..=i).collect();
            if let Some((name, v)) = check(&l) { store(run, name, &v.to_string()).map_err(|e| format!("feed-in: {e}"))?; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_input_is_dropped() {
        for l in ["", "{", "[]", "3", r#"{"state":5}"#, r#"{"weather":{"temp":"x"}}"#, r#"{"weather":{"temp":21,"text":"a"}}"#, r#"{"state":"playing","pos":"x"}"#, r#"{"messages":{}}"#, r#"{"pc":{"cpu":101,"used":1,"total":2,"utc":0}}"#, r#"{"pc":{"cpu":1,"used":1,"total":0,"utc":0}}"#, r#"{"messages":{"apps":3}}"#,
                  r#"{"state":"playing","img":{"w":58,"h":63,"px":"??"}}"#] { assert!(check(l.as_bytes()).is_none(), "{l}"); }
        let (n, v) = check(r#"{"state":"playing","title":"\u00e1","img":{"w":1,"h":1,"px":"AAEC"}}"#.as_bytes()).unwrap();
        assert_eq!((n, &v["title"], &v["img"]["w"]), (".music", &json!("á"), &json!(1)));
        assert!(check(br#"{"state":"playing","img":{"w":2,"h":1,"px":"AAEC"}}"#).unwrap().1.get("img").is_none());
        let (n, v) = check(br#"{"messages":{"apps":[{"app":"whatsapp","count":2},{"app":"other","count":1},{"app":"discord","count":-1}],"last":{"app":"whatsapp","from":"Ana","age":3,"text":"secret"}}}"#).unwrap();
        assert_eq!((n, v), (".messages", json!({"apps": [{"app": "whatsapp", "count": 2}], "last": {"app": "whatsapp", "from": "Ana", "age": 3.0}})));
        assert_eq!(base64("AAEC/w==").unwrap(), [0, 1, 2, 255]);
    }
}
