//! The notifications of WhatsApp and Discord. Programs ask the desktop for them through D-Bus;
//! here those requests are watched. Only the app and who it is from are kept: never the text.
use super::dbus::{Bus, Kind, Message};
use super::feeder::Output;
use serde_json::{json, Value};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

const PERIOD: Duration = Duration::from_secs(2);
const REPEAT: Duration = Duration::from_secs(60);
const RETRY: Duration = Duration::from_secs(15);
const RULES: [&str; 3] = [
    "type='method_call',interface='org.freedesktop.Notifications',member='Notify'",
    "type='method_return',sender='org.freedesktop.Notifications'",
    "type='signal',interface='org.freedesktop.Notifications'",
];
/// Why a notification was closed: it was on the screen long enough. It is still unread.
const EXPIRED: u64 = 1;
const MAX_NOTICES: usize = 1000;

/// Each app, how the programs that show it are called and its page in a browser.
const APPS: [(&str, &[&str], &str); 2] = [
    ("whatsapp", &["whatsapp", "zapzap", "wasistlos", "whatsie"], "web.whatsapp.com"),
    ("discord", &["discord", "vesktop", "legcord", "webcord"], "discord.com"),
];

static NOTICES: Mutex<Vec<Notice>> = Mutex::new(vec![]);

struct Notice {
    app: &'static str,
    from: String,
    at: SystemTime,
    /// Who asked for it and the number of the request, until the desktop gives it a number.
    request: Option<(String, u32)>,
    id: Option<u64>,
}

/// They were seen: the app has just been opened from the dock.
pub fn forget(app: &str) {
    NOTICES.lock().unwrap().retain(|notice| notice.app != app);
}

pub fn work(output: Output) {
    loop {
        if let Ok(mut bus) = Bus::connect() {
            if bus.monitor(&RULES).is_ok() && !watch(&mut bus, &output) {
                return;
            }
        }
        thread::sleep(RETRY);
    }
}

/// False if nobody reads what is sent; true if the bus is gone.
fn watch(bus: &mut Bus, output: &Output) -> bool {
    let mut sent: Option<(Instant, Value)> = None;
    loop {
        let end = Instant::now() + PERIOD;
        loop {
            match bus.next(end.saturating_duration_since(Instant::now())) {
                Ok(Some(message)) => update(&mut NOTICES.lock().unwrap(), &message),
                Ok(None) => break,
                Err(_) => return true,
            }
            if Instant::now() >= end {
                break;
            }
        }
        let (line, key) = describe(&NOTICES.lock().unwrap());
        if sent.as_ref().is_none_or(|(at, before)| *before != key || at.elapsed() >= REPEAT) {
            if !output.send(&line) {
                return false;
            }
            sent = Some((Instant::now(), key));
        }
    }
}

fn update(notices: &mut Vec<Notice>, message: &Message) {
    let number = |i: usize| message.body.get(i).and_then(Value::as_u64);
    match (message.kind, message.member.as_str()) {
        (Kind::Call, "Notify") => {
            // one can take the place of another, such as when more messages arrive
            let replaced = number(1).filter(|&id| id != 0);
            notices.retain(|notice| replaced.is_none() || notice.id != replaced);
            if let Some((app, from)) = read(&message.body) {
                let request = Some((message.sender.clone(), message.serial));
                notices.push(Notice { app, from, at: SystemTime::now(), request, id: replaced });
            }
            if notices.len() > MAX_NOTICES {
                notices.remove(0);
            }
        }
        (Kind::Reply, _) => {
            let request = message.reply_to.map(|serial| (message.destination.clone(), serial));
            if let Some(notice) = notices.iter_mut().find(|notice| notice.request == request) {
                (notice.id, notice.request) = (number(0), None);
            }
        }
        (Kind::Signal, "NotificationClosed") if number(1) != Some(EXPIRED) => {
            notices.retain(|notice| notice.id.is_none() || notice.id != number(0));
        }
        // it was opened, and with it the app
        (Kind::Signal, "ActionInvoked") => {
            let opened = notices.iter().find(|notice| notice.id.is_some() && notice.id == number(0));
            if let Some(app) = opened.map(|notice| notice.app) {
                notices.retain(|notice| notice.app != app);
            }
        }
        _ => {}
    }
}

/// App and sender. None if it is not about a message.
/// The request has: program, number to replace, icon, title, text, actions, hints and duration.
fn read(request: &[Value]) -> Option<(&'static str, String)> {
    let text = |i: usize| request.get(i).and_then(Value::as_str).unwrap_or("");
    let entry = request.get(6).and_then(|hints| hints["desktop-entry"].as_str()).unwrap_or("");
    let programs = [text(0), entry].map(str::to_lowercase);
    // browsers write the page in the first line, alone or as a link
    let page = text(4).lines().next().unwrap_or("").trim();
    let page = page.strip_suffix("</a>").and_then(|link| link.rsplit_once('>')).map_or(page, |link| link.1);
    let (app, ..) = APPS.iter().find(|(_, names, site)| {
        page == *site || names.iter().any(|name| programs.iter().any(|program| program.contains(name)))
    })?;
    let from = if *app == "discord" { without_channel(text(3)) } else { text(3) };
    Some((app, from.trim().into()))
}

/// "Ana (#general, Server)" is only "Ana".
fn without_channel(title: &str) -> &str {
    match title.rsplit_once('(') {
        Some((name, place)) if place.ends_with(')') && place.contains('#') => name,
        _ => title,
    }
}

/// The line to send, and what has to change for it to be sent before its time.
fn describe(notices: &[Notice]) -> (Value, Value) {
    let count = |app: &str| notices.iter().filter(|notice| notice.app == app).count();
    let apps: Value = APPS.iter().map(|(app, ..)| json!({"app": app, "count": count(app)})).collect();
    let last = notices.last();
    let age = last.map_or(0.0, |notice| notice.at.elapsed().unwrap_or_default().as_secs_f64());
    let last = last.map(|notice| (notice, json!({"app": notice.app, "from": notice.from, "age": age})));
    let key = json!([apps, last.as_ref().map(|(notice, _)| format!("{:?}", notice.at))]);
    (json!({"messages": {"apps": apps, "last": last.map(|(_, line)| line)}}), key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(kind: Kind, member: &str, serial: u32, body: Value) -> Message {
        Message {
            kind,
            serial,
            reply_to: (kind == Kind::Reply).then_some(serial),
            member: member.into(),
            sender: ":1.5".into(),
            destination: ":1.5".into(),
            body: body.as_array().unwrap().clone(),
        }
    }

    fn notify(program: &str, replaces: u32, title: &str, text: &str) -> Value {
        json!([program, replaces, "", title, text, [], {}, -1])
    }

    #[test]
    fn apps_and_senders() {
        let link = r#"<a href="https://web.whatsapp.com/">web.whatsapp.com</a>"#;
        for (program, title, text, expected) in [
            ("discord", "Ana (#general, Friends)", "hi", Some(("discord", "Ana"))),
            ("ZapZap", "Leo (work)", "hi", Some(("whatsapp", "Leo (work)"))),
            ("Brave", "Leo", &format!("{link}\n\nhi"), Some(("whatsapp", "Leo"))),
            ("Google Chrome", "Leo", "discord.com\nhi", Some(("discord", "Leo"))),
            ("Brave", "Leo", "mail.example.com\nlook at web.whatsapp.com", None),
            ("KDE Connect", "Leo", "hi", None),
        ] {
            let found = read(notify(program, 0, title, text).as_array().unwrap());
            assert_eq!(found, expected.map(|(app, from)| (app, from.to_string())), "{program} {text}");
        }
        let by_entry =
            json!(["App", 0, "", "Ana", "hi", [], {"desktop-entry": "com.discordapp.Discord"}, -1]);
        assert!(read(by_entry.as_array().unwrap()).is_some());
    }

    #[test]
    fn from_arriving_to_being_read() {
        let mut notices = vec![];
        let mut arrive = |kind, member, serial, body| {
            update(&mut notices, &message(kind, member, serial, body));
            let line = describe(&notices).0;
            assert!(!line.to_string().contains("secret"));
            line["messages"]["apps"][1]["count"].as_u64().unwrap()
        };
        assert_eq!(arrive(Kind::Call, "Notify", 7, notify("discord", 0, "Ana", "secret")), 1);
        assert_eq!(arrive(Kind::Reply, "", 7, json!([40])), 1);
        assert_eq!(arrive(Kind::Call, "Notify", 8, notify("discord", 40, "Ana", "secret")), 1);
        assert_eq!(arrive(Kind::Reply, "", 8, json!([40])), 1);
        assert_eq!(arrive(Kind::Call, "Notify", 9, notify("discord", 0, "Leo", "secret")), 2);
        assert_eq!(arrive(Kind::Reply, "", 9, json!([41])), 2);
        assert_eq!(arrive(Kind::Signal, "NotificationClosed", 1, json!([41, 1])), 2);
        assert_eq!(arrive(Kind::Signal, "NotificationClosed", 1, json!([41, 2])), 1);
        assert_eq!(arrive(Kind::Signal, "ActionInvoked", 1, json!([99, "default"])), 1);
        assert_eq!(arrive(Kind::Signal, "ActionInvoked", 1, json!([40, "default"])), 0);
    }
}
