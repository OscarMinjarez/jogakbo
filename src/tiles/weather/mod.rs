//! The weather: the one shown by the Windows taskbar or, on Linux, that of the chosen city.
pub mod sky;
mod smooth;
mod words;

use super::{draw_footer, load_json, modified, new_tile, seconds, LINE_HEIGHT};
use crate::graphics::{font, theme, Font, Image, Span};
use crate::lang::{fill, tr};
use sky::SKY_HEIGHT;
use std::rc::Rc;
use std::{path::Path, time::SystemTime};

const EXPIRE_SECONDS: f64 = 6.0 * 3600.0;
/// From this age, the tile says how old the data is.
const OLD_SECONDS: f64 = 600.0;
/// Below the sky: temperature, a line of text and the footer.
const TEXT_AREA: usize = 84;

/// What the sky looks like.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Clear,
    Partly,
    Cloudy,
    Fog,
    Drizzle,
    Rain,
    Storm,
    Snow,
}

impl Kind {
    pub fn is_wet(self) -> bool {
        matches!(self, Kind::Drizzle | Kind::Rain | Kind::Storm)
    }

    pub fn shows_sun(self) -> bool {
        matches!(self, Kind::Clear | Kind::Partly)
    }
}

struct Report {
    temperature: i64,
    text: String,
    is_day: bool,
}

pub struct Weather {
    small: Rc<Font>,
    large: Rc<Font>,
    stamp: Option<SystemTime>,
    received: f64,
    report: Option<Report>,
}

impl Weather {
    pub fn new() -> Weather {
        Weather { small: font::small(), large: font::large(), stamp: None, received: 0.0, report: None }
    }

    pub fn load(&mut self, run: &Path) {
        let path = run.join(".weather");
        let stamp = modified(&path);
        if self.stamp == stamp {
            return;
        }
        self.stamp = stamp;
        self.received = stamp.map_or(0.0, seconds);
        self.report = load_json(&path).and_then(|data| {
            Some(Report {
                temperature: data["temp"].as_i64()?,
                text: data["text"].as_str()?.to_string(),
                is_day: data["day"].as_bool()?,
            })
        });
    }

    fn report(&self, now: f64) -> Option<&Report> {
        self.report.as_ref().filter(|_| now - self.received < EXPIRE_SECONDS)
    }

    /// Kind of sky and whether it is day, if it is known.
    pub fn current(&self, now: f64) -> Option<(Kind, bool)> {
        self.report(now).map(|report| (words::kind(&report.text).0, report.is_day))
    }

    /// poked: steps since it was touched.
    pub fn render(&self, span: Span, step: i32, now: f64, poked: Option<i32>) -> Image {
        let mut tile = new_tile(span);
        let (kind, is_day) = self.current(now).unwrap_or((Kind::Cloudy, false));
        let report = self.report(now);
        let step = if report.is_some() { step } else { 0 };

        let mut size = span.art(1);
        size.height = (span.height() - TEXT_AREA) / size.scale;
        let top = size.height * size.scale;
        let sky = if theme().is_smooth {
            smooth::draw(kind, is_day, step, poked, (tile.width, top), size.scale)
        } else {
            sky::draw(kind, is_day, step, poked, size.width, size.height.max(SKY_HEIGHT)).upscale(size.scale)
        };
        tile.paste(&sky, 0, 0);

        let temperature = report.map_or("--°".to_string(), |report| format!("{}°", report.temperature));
        tile.paste(
            &self.large.centered(&temperature, tile.width, 34, theme().bright, theme().background),
            0,
            top + 4,
        );
        let (info, text) = self.texts(report, tile.width, now);
        tile.paste(
            &self.small.centered(&info, tile.width, LINE_HEIGHT, theme().text, theme().background),
            0,
            top + 38,
        );
        draw_footer(&mut tile, &self.small, &text, theme().text);
        tile
    }

    /// The line under the temperature, and the footer.
    fn texts(&self, report: Option<&Report>, width: usize, now: f64) -> (String, String) {
        let Some(report) = report else { return (String::new(), tr("No data").into()) };
        let text = self.small.clean(&words::translate(&report.text, report.is_day));
        let age = now - self.received;
        let (start, end) = match text.rsplit_once(' ') {
            Some((start, end)) if self.small.text_width(&text) > width => {
                (start.to_string(), end.to_string())
            }
            _ => (String::new(), text),
        };
        if age < OLD_SECONDS {
            return (start, end);
        }
        let info = if age < 3600.0 {
            fill("{} min ago", &[&format!("{:.0}", age / 60.0)])
        } else {
            fill("{} h ago", &[&format!("{:.0}", age / 3600.0)])
        };
        (info, end)
    }
}
