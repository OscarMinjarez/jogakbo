//! What a tile shows, whoever says it.
use crate::graphics::theme;
use crate::graphics::{Font, Pixel};
use crate::lang::tr;
use serde_json::Value;

/// In place of a value that is not known.
pub const UNKNOWN: &str = "--";

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Reading {
    pub title: Option<String>,
    pub value: String,
    /// From 0 to 100.
    pub percent: Option<f64>,
    pub color: Option<Pixel>,
    /// Below, in small.
    pub detail: String,
    pub is_error: bool,
    /// Instead of the image of the tile, and which of its frames.
    pub image: Option<String>,
    pub frame: Option<usize>,
}

impl Reading {
    pub fn new(value: impl Into<String>, detail: impl Into<String>) -> Reading {
        Reading { value: value.into(), detail: detail.into(), ..Reading::default() }
    }

    pub fn missing() -> Reading {
        Reading::new(UNKNOWN, tr("No data"))
    }

    /// What a script wrote: a value as it is, or JSON with more.
    pub fn parse(output: &str, font: &Font) -> Reading {
        let clean = |text: &str| font.clean(text);
        let data = match serde_json::from_str::<Value>(output) {
            Ok(data) if data.is_object() => data,
            _ => {
                let mut lines = output.lines().map(clean).filter(|line| !line.is_empty());
                let Some(value) = lines.next() else { return Reading::missing() };
                return Reading::new(value, lines.next().unwrap_or_default());
            }
        };
        let text = |name: &str| match &data[name] {
            Value::String(text) => Some(clean(text)),
            Value::Number(number) => Some(number.to_string()),
            _ => None,
        };
        let error = text("error");
        Reading {
            title: text("title"),
            value: text("value").filter(|value| !value.is_empty()).unwrap_or(UNKNOWN.into()),
            percent: data["bar"].as_f64().map(|percent| percent.clamp(0.0, 100.0)),
            color: text("color").and_then(|name| theme().color(&name)),
            is_error: error.is_some(),
            detail: error.or(text("detail")).unwrap_or_default(),
            image: data["image"].as_str().map(String::from),
            frame: data["frame"].as_u64().map(|frame| frame as usize),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{font, GREEN};

    #[test]
    fn outputs() {
        let read = |output: &str| Reading::parse(output, &font::small());
        let one = read("42\n\n  of 50 \nmore");
        assert_eq!((one.value.as_str(), one.detail.as_str(), one.percent), ("42", "of 50", None));
        let one = read(r#"{"title":"CI","value":3,"bar":250,"color":"green","detail":"ok"}"#);
        assert_eq!((one.title.as_deref(), one.value.as_str()), (Some("CI"), "3"));
        assert_eq!((one.percent, one.color, one.is_error), (Some(100.0), Some(GREEN), false));
        let one = read(r#"{"value":"on","error":"no internet"}"#);
        assert!(one.is_error && one.detail == "no internet");
        assert_eq!(read(""), Reading::missing());
        assert_eq!(read("[1,2]").value, "[1,2]");
    }
}
