//! Lyrics where each line has the second in which it is sung: "[01:23.45] text".
use crate::graphics::Font;

const MAX_LINES: usize = 1000;
const MAX_LENGTH: usize = 200;

/// In the order in which they are sung. An empty one is a pause.
#[derive(Debug, PartialEq)]
pub struct Lines(Vec<(f64, String)>);

impl Lines {
    /// None if there is nothing that the font can write.
    pub fn parse(text: &str, font: &Font) -> Option<Lines> {
        let mut lines: Vec<_> =
            text.lines().take(MAX_LINES).flat_map(|line| parse_line(line, font)).collect();
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        lines.iter().any(|(_, text)| !text.is_empty()).then_some(Lines(lines))
    }

    /// Those already sung, from the last one; the one that is being sung, which is empty in a
    /// pause, or None before the first one; and those that follow.
    pub fn around(
        &self,
        position: f64,
    ) -> (impl Iterator<Item = &str>, Option<&str>, impl Iterator<Item = &str>) {
        let (sung, next) = self.0.split_at(self.0.partition_point(|(second, _)| *second <= position));
        let text = |(_, text): &'_ (f64, String)| !text.is_empty();
        let before = sung.iter().rev().skip(1).filter(move |line| text(line)).map(|(_, text)| text.as_str());
        let after = next.iter().filter(move |line| text(line)).map(|(_, text)| text.as_str());
        (before, sung.last().map(|(_, text)| text.as_str()), after)
    }

    /// The one that is being sung, when it started, and when the next one does.
    pub fn current(&self, position: f64) -> Option<(f64, &str, f64)> {
        let started = self.0.partition_point(|(second, _)| *second <= position);
        let (start, text) = &self.0[started.checked_sub(1)?];
        Some((*start, text, self.0.get(started).map_or(f64::INFINITY, |(second, _)| *second)))
    }

    /// How many have started.
    pub fn started(&self, position: f64) -> usize {
        self.0.partition_point(|(second, _)| *second <= position)
    }

    /// Seconds since the last one like this started.
    pub fn since(&self, position: f64, is_wanted: impl Fn(&str) -> bool) -> Option<f64> {
        let started = self.0[..self.started(position)].iter().rev();
        started
            .map(|(second, text)| (position - second, text))
            .find(|(_, text)| is_wanted(text))
            .map(|(since, _)| since)
    }

    pub fn has(&self, is_wanted: impl Fn(&str) -> bool) -> bool {
        self.0.iter().any(|(_, text)| is_wanted(text))
    }

    /// Whether it is one of those that are repeated, or it is between two of them. None if none is.
    pub fn is_chorus(&self, position: f64) -> Option<bool> {
        let is_repeated = |i: usize| {
            let text = self.0.get(i).map_or("", |(_, text)| text);
            !text.is_empty() && self.0.iter().filter(|(_, other)| other == text).count() > 1
        };
        if !(0..self.0.len()).any(is_repeated) {
            return None;
        }
        let Some(current) = self.started(position).checked_sub(1) else { return Some(false) };
        let is_between = current > 0 && is_repeated(current - 1) && is_repeated(current + 1);
        Some(is_repeated(current) || is_between)
    }

    /// When the first one like this starts.
    pub fn first(&self, is_wanted: impl Fn(&str) -> bool) -> Option<f64> {
        self.0.iter().find(|(_, text)| is_wanted(text)).map(|(start, _)| *start)
    }

    /// When the next one with words starts.
    pub fn next_sung(&self, position: f64) -> Option<f64> {
        let is_next = |(second, text): &&(f64, String)| *second > position && !text.is_empty();
        self.0.iter().find(is_next).map(|(second, _)| *second)
    }

    /// The line that is being sung and the one that follows.
    pub fn at(&self, position: f64) -> (&str, &str) {
        let started = self.0.partition_point(|(second, _)| *second <= position);
        let current = started.checked_sub(1).map_or("", |i| &self.0[i].1);
        let next = self.0[started..].iter().find(|(_, text)| !text.is_empty());
        (current, next.map_or("", |(_, text)| text))
    }
}

/// A line that is repeated has several times: "[00:10.00][00:50.00] text".
fn parse_line(line: &str, font: &Font) -> Vec<(f64, String)> {
    let mut seconds = vec![];
    let mut rest = line.trim();
    while let Some((time, after)) = rest.strip_prefix('[').and_then(|rest| rest.split_once(']')) {
        let Some(second) = parse_time(time) else { break };
        seconds.push(second);
        rest = after.trim_start();
    }
    // half a sentence would not be understood
    let text: String = rest.chars().take(MAX_LENGTH).collect();
    let text = if font.can_write(&text) { font.clean(&text) } else { String::new() };
    seconds.into_iter().map(|second| (second, text.clone())).collect()
}

/// The second in which each line starts, in the order in which they are written.
pub fn times(text: &str) -> Vec<f64> {
    let lines = text.lines().take(MAX_LINES);
    lines.filter_map(|line| parse_time(line.trim().strip_prefix('[')?.split_once(']')?.0)).collect()
}

fn parse_time(text: &str) -> Option<f64> {
    let (minutes, seconds) = text.split_once(':')?;
    let seconds: f64 = seconds.parse().ok().filter(|seconds| (0.0..60.0).contains(seconds))?;
    Some(f64::from(minutes.parse::<u16>().ok()?) * 60.0 + seconds)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::font;

    #[test]
    fn the_line_of_each_second() {
        let text = "[ar:Someone]\n[00:10.50] one\n[00:12.00]\n[00:14.00][01:02.00] 둘\n[00:20.00] 日本語";
        let lines = Lines::parse(text, &font::small()).unwrap();
        assert_eq!(lines.at(0.0), ("", "one"));
        assert_eq!(lines.at(10.5), ("one", "둘"));
        assert_eq!(lines.at(13.0), ("", "둘"));
        assert_eq!(lines.at(20.0), ("", "둘")); // the font does not have these letters
        assert_eq!(lines.at(99.0), ("둘", ""));
    }

    #[test]
    fn the_lines_around() {
        let text = "[00:01.00] one\n[00:02.00] two\n[00:03.00]\n[00:04.00] three\n[00:05.00] four";
        let lines = Lines::parse(text, &font::small()).unwrap();
        let around = |second: f64| {
            let (before, current, after) = lines.around(second);
            (before.collect::<Vec<_>>().join(" "), current, after.collect::<Vec<_>>().join(" "))
        };
        assert_eq!(around(0.0), (String::new(), None, "one two three four".into()));
        assert_eq!(around(3.5), ("two one".into(), Some(""), "three four".into()));
        assert_eq!(around(9.0), ("three two one".into(), Some("four"), String::new()));
    }

    #[test]
    fn nothing_to_show() {
        for text in ["", "without times", "[00:01.00]", "[00:01.00] 日本語", "[x:01] a", "[00:99] a"] {
            assert_eq!(Lines::parse(text, &font::small()), None, "{text}");
        }
    }
}
