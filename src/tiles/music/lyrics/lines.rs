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
    fn nothing_to_show() {
        for text in ["", "without times", "[00:01.00]", "[00:01.00] 日本語", "[x:01] a", "[00:99] a"] {
            assert_eq!(Lines::parse(text, &font::small()), None, "{text}");
        }
    }
}
