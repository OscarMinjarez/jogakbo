//! The latest message: app, sender and how many notices that app has. Never the text.
mod apps;

pub use apps::{App, APPS};

use super::{draw_footer, load_json, modified, new_tile, seconds, LINE_HEIGHT};
use crate::graphics::{font, icon, theme, Font, Image, Span, CLEAR, FOOTER_HEIGHT, WHITE};
use crate::lang::{fill, tr};
use apps::ICON_SIZE;
use serde_json::Value;
use std::rc::Rc;
use std::{path::Path, time::SystemTime};

/// How long a message is announced.
const ALERT_SECONDS: f64 = 12.0;
/// The PC repeats the notices every minute: without news for this long, there is no data.
const EXPIRE_SECONDS: f64 = 180.0;
const ICON_SCALE: usize = 5;

/// The notifications held by Windows.
pub struct Messages {
    font: Rc<Font>,
    stamp: Option<SystemTime>,
    received: f64,
    data: Option<Data>,
}

struct Data {
    last: Option<Message>,
}

struct Message {
    app: &'static App,
    sender: String,
    /// Seconds since it arrived, when the data was sent.
    age: f64,
    /// Notices of the same app.
    count: u64,
}

pub fn find_app(key: &Value) -> Option<&'static App> {
    static KNOWN: [App; APPS.len()] = APPS;
    KNOWN.iter().find(|app| key == app.key)
}

impl Data {
    fn from_json(json: &Value, font: &Font) -> Option<Data> {
        let apps = json["apps"].as_array()?;
        let read_last = |last: &Value| {
            let app = find_app(&last["app"])?;
            let notices = apps.iter().find(|other| other["app"] == app.key);
            Some(Message {
                app,
                sender: font.clean(last["from"].as_str()?),
                age: last["age"].as_f64()?,
                count: notices.and_then(|notices| notices["count"].as_u64()).unwrap_or(0),
            })
        };
        Some(Data { last: read_last(&json["last"]) })
    }
}

impl Messages {
    pub fn new() -> Messages {
        Messages { font: font::small(), stamp: None, received: 0.0, data: None }
    }

    pub fn load(&mut self, run: &Path) {
        let path = run.join(".messages");
        let stamp = modified(&path);
        if self.stamp == stamp {
            return;
        }
        self.stamp = stamp;
        self.received = stamp.map_or(0.0, seconds);
        self.data = load_json(&path).and_then(|json| Data::from_json(&json, &self.font));
    }

    /// The one of the latest message.
    pub fn app(&self) -> Option<&'static App> {
        Some(self.data.as_ref()?.last.as_ref()?.app)
    }

    /// Its app, who sent it and how many notices that app has.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn latest(&self) -> Option<(&'static str, String, u64)> {
        let message = self.data.as_ref()?.last.as_ref()?;
        Some((message.app.key, message.sender.clone(), message.count))
    }

    pub fn render(&self, span: Span, step: i32, now: f64) -> Image {
        let elapsed = (now - self.received).max(0.0);
        match self.data.as_ref().filter(|_| elapsed < EXPIRE_SECONDS) {
            Some(Data { last: Some(message) }) => {
                self.render_message(span, message, message.age + elapsed, step)
            }
            Some(_) => self.render_empty(span, tr("No messages")),
            None => self.render_empty(span, tr("No data")),
        }
    }

    fn render_message(&self, span: Span, message: &Message, age: f64, step: i32) -> Image {
        let mut tile = new_tile(span);
        let is_new = age < ALERT_SECONDS;
        if is_new {
            draw_alert(&mut tile, message.app, step);
        }
        let jump = if is_new { [0, 6, 12, 6, 0, 0][step as usize % 6] } else { 0 };
        let scale = icon_scale(span);
        let (x, y) = icon_position(span, 26);
        tile.paste(&message.app.icon(scale), x, y - jump);
        if message.count > 1 {
            self.draw_count(&mut tile, message.count, x + 68 * scale / ICON_SCALE, y - jump - 8);
        }

        let name = if message.sender.is_empty() { message.app.name } else { &message.sender };
        let width = tile.width - 16;
        let name = self.font.centered(
            &self.font.cut(name, width),
            width,
            LINE_HEIGHT,
            if is_new { WHITE } else { theme().bright },
            CLEAR,
        );
        tile.paste(&name, 8, y + ICON_SIZE * scale + 14);
        if is_new {
            draw_footer(&mut tile, &self.font, tr("New message"), theme().yellow);
        } else {
            draw_footer(&mut tile, &self.font, &age_text(age), theme().text);
        }
        tile
    }

    /// How many, on the corner of the icon.
    fn draw_count(&self, tile: &mut Image, count: u64, x: usize, y: usize) {
        let text = if count > 99 { "99+".to_string() } else { count.to_string() };
        let text = self.font.line(&text, LINE_HEIGHT, WHITE, CLEAR);
        tile.pill(x as i32, y as i32, text.width as i32 + 12, LINE_HEIGHT as i32, theme().red);
        tile.paste(&text, x + 6, y);
    }

    fn render_empty(&self, span: Span, text: &str) -> Image {
        let mut tile = new_tile(span);
        let (x, y) = icon_position(span, 40);
        let scale = icon_scale(span);
        // the smooth one has some space around
        match icon("envelope", 20 * scale, theme().gray) {
            Some(icon) => tile.paste(&icon, x - 2 * scale, y - 2 * scale),
            None => tile.paste(&envelope().upscale(scale), x, y),
        }
        draw_footer(&mut tile, &self.font, text, theme().gray);
        tile
    }
}

/// The icon grows with the tile.
fn icon_scale(span: Span) -> usize {
    ICON_SCALE * span.columns.min(span.rows)
}

/// In the middle; margin is the space above it in a tile of one row.
fn icon_position(span: Span, margin: usize) -> (usize, usize) {
    let size = ICON_SIZE * icon_scale(span);
    let one_row = Span::new(1, 1).height();
    let x = (span.width() - size) / 2;
    let extra = span.height() + ICON_SIZE * ICON_SCALE - one_row - size;
    (x, margin + extra / 2)
}

/// The background and a border that blinks.
fn draw_alert(tile: &mut Image, app: &App, step: i32) {
    let (width, height) = (tile.width as i32, (tile.height - FOOTER_HEIGHT) as i32);
    tile.rect(0, 0, width, height, app.alert);
    if step % 4 < 2 {
        tile.frame(0, 0, width, height, 6, app.color);
    }
}

fn envelope() -> Image {
    let mut image = Image::new(ICON_SIZE, ICON_SIZE, CLEAR);
    image.rect(0, 2, 16, 12, theme().border);
    for i in 0..7 {
        image.rect(1 + i, 3 + i, 2, 1, theme().gray);
        image.rect(13 - i, 3 + i, 2, 1, theme().gray);
    }
    image
}

fn age_text(seconds: f64) -> String {
    let minutes = seconds.max(0.0) as i64 / 60;
    match minutes {
        0 => tr("now").into(),
        1..=59 => fill("{} min", &[&minutes]),
        60..=1439 => fill("{} h", &[&(minutes / 60)]),
        _ => fill("{} d", &[&(minutes / 1440)]),
    }
}
