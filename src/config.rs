//! jogakbo.conf: "name = value" lines; # starts a comment.
use crate::lang::fill;
use std::collections::HashMap;
use std::path::Path;
use std::{fs, io};

#[derive(Default)]
pub struct Config(HashMap<String, String>);

impl Config {
    pub fn load() -> Config {
        Config::from_text(&crate::computer::config_text())
    }

    pub fn from_text(text: &str) -> Config {
        let pairs = text.lines().filter_map(split_line);
        Config(pairs.map(|(name, value)| (name.to_lowercase(), value.to_lowercase())).collect())
    }

    /// None if it is missing or empty.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str).filter(|value| !value.is_empty())
    }

    pub fn set(&mut self, name: &str, value: &str) {
        self.0.insert(name.into(), value.into());
    }

    /// The columns and rows of tiles that were chosen. None if they are as many as fit.
    pub fn grid(&self) -> Option<(usize, usize)> {
        let value = self.get("grid").filter(|&value| value != "auto")?;
        let count = crate::graphics::Grid::parse_count(value);
        if count.is_none() {
            eprintln!("{}", fill("jogakbo.conf: {} = {} is not valid; using auto", &[&"grid", &value]));
        }
        count
    }

    /// None if it is missing, "auto" or out of range.
    pub fn number(&self, name: &str, min: usize, max: usize) -> Option<usize> {
        let value = self.get(name).filter(|&value| value != "auto")?;
        let number = value.parse().ok().filter(|number| (min..=max).contains(number));
        if number.is_none() {
            eprintln!("{}", fill("jogakbo.conf: {} = {} is not valid; using auto", &[&name, &value]));
        }
        number
    }
}

/// Saves values in this file, leaving the rest of the configuration in use as it was.
pub fn save(path: &Path, values: &[(String, String)]) -> io::Result<()> {
    let new = path.with_extension("new");
    fs::write(&new, with_values(&crate::computer::config_text(), values))?;
    fs::rename(new, path)
}

/// The same text with these values changed or added.
fn with_values(text: &str, values: &[(String, String)]) -> String {
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    for (name, value) in values {
        let line = format!("{name} = {value}");
        let is_this =
            |line: &String| split_line(line).is_some_and(|(other, _)| other.eq_ignore_ascii_case(name));
        match lines.iter().rposition(is_this) {
            Some(i) => lines[i] = line,
            None => lines.push(line),
        }
    }
    lines.join("\n") + "\n"
}

fn split_line(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line.split('#').next()?.split_once('=')?;
    Some((name.trim(), value.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_values() {
        let text = "# music = 1,1\nmusic = auto # here\ntty=7";
        let values = [("music", "3,2"), ("pet", "1,1")].map(|(name, value)| (name.into(), value.into()));
        assert_eq!(with_values(text, &values), "# music = 1,1\nmusic = 3,2\ntty=7\npet = 1,1\n");
    }
}
