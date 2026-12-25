//! The weather. Linux desktops do not share theirs, so it comes from open-meteo.com. Only if
//! jogakbo.conf has "city = ...", because the name of the city is sent there.
use super::feeder::Output;
use crate::config::Config;
use crate::update::download::{self, encode};
use serde_json::{json, Value};
use std::thread;
use std::time::Duration;

const PERIOD: Duration = Duration::from_secs(15 * 60);
const RETRY: Duration = Duration::from_secs(60);
/// The data is repeated this often: the dock says how old it is.
const REPEAT: Duration = Duration::from_secs(60);
const SEARCH: &str = "https://geocoding-api.open-meteo.com/v1/search?count=1&name=";
const FORECAST: &str = "https://api.open-meteo.com/v1/forecast?current=temperature_2m,weather_code,is_day";

/// Latitude and longitude.
type Place = (f64, f64);

pub fn work(output: Output) {
    let config = Config::load();
    let Some(city) = config.get("city").filter(|&city| city != "no" && city != "auto") else { return };
    let fahrenheit = config.get("fahrenheit") == Some("yes");
    let mut place = parse_place(city);
    loop {
        place = place.or_else(|| find_place(&get(&format!("{SEARCH}{}", encode(city)))?));
        let report = place.and_then(|place| read(&get(&address(place, fahrenheit))?));
        let Some(report) = report else {
            thread::sleep(RETRY);
            continue;
        };
        for _ in 0..PERIOD.as_secs() / REPEAT.as_secs() {
            if !output.send(&report) {
                return;
            }
            thread::sleep(REPEAT);
        }
    }
}

fn get(url: &str) -> Option<Value> {
    serde_json::from_str(&download::text(url)?).ok()
}

/// "19.43, -99.13"
fn parse_place(text: &str) -> Option<Place> {
    let (latitude, longitude) = text.split_once(',')?;
    let number = |text: &str, max: f64| text.trim().parse().ok().filter(|number: &f64| number.abs() <= max);
    Some((number(latitude, 90.0)?, number(longitude, 180.0)?))
}

fn find_place(answer: &Value) -> Option<Place> {
    let city = &answer["results"][0];
    Some((city["latitude"].as_f64()?, city["longitude"].as_f64()?))
}

fn address((latitude, longitude): Place, fahrenheit: bool) -> String {
    let unit = if fahrenheit { "&temperature_unit=fahrenheit" } else { "" };
    format!("{FORECAST}&latitude={latitude:.2}&longitude={longitude:.2}{unit}")
}

fn read(answer: &Value) -> Option<Value> {
    let now = &answer["current"];
    let is_day = now["is_day"].as_u64()? == 1;
    let temperature = now["temperature_2m"].as_f64()?.round() as i64;
    let text = describe(now["weather_code"].as_u64()?, is_day);
    Some(json!({"weather": {"temp": temperature, "text": text, "day": is_day}}))
}

/// The codes of the World Meteorological Organization, in words that the tile understands.
fn describe(code: u64, is_day: bool) -> &'static str {
    match code {
        0 if is_day => "Sunny",
        0 => "Clear",
        1 if is_day => "Mostly sunny",
        1 => "Mostly clear",
        2 => "Partly cloudy",
        45 | 48 => "Fog",
        51..=57 => "Drizzle",
        61..=67 => "Rain",
        80..=82 => "Showers",
        71..=77 | 85 | 86 => "Snow",
        95..=99 => "Thunderstorm",
        _ => "Cloudy",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places() {
        assert_eq!(parse_place("19.43, -99.13"), Some((19.43, -99.13)));
        assert_eq!(parse_place("paris, france"), None);
        assert_eq!(parse_place("91,0"), None);
        let answer = json!({"results": [{"latitude": 1.5, "longitude": -2.25}]});
        assert_eq!(find_place(&answer), Some((1.5, -2.25)));
        assert_eq!(find_place(&json!({})), None);
    }

    #[test]
    fn answers() {
        let answer = json!({"current": {"temperature_2m": -0.6, "weather_code": 63, "is_day": 0}});
        let expected = json!({"weather": {"temp": -1, "text": "Rain", "day": false}});
        assert_eq!(read(&answer), Some(expected));
        assert_eq!(read(&json!({"error": true})), None);
    }
}
