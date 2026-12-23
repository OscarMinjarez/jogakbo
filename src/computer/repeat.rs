//! A line that is sent when it changes and, in any case, every so often: without news, the dock
//! takes it as lost.
use std::time::{Duration, Instant};

const REPEAT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Repeat(Option<(String, Instant)>);

impl Repeat {
    pub fn send(&mut self, line: String, output: &mut impl FnMut(&str)) {
        let is_known = self.0.as_ref().is_some_and(|(sent, at)| *sent == line && at.elapsed() < REPEAT);
        if !is_known {
            output(&line);
            self.0 = Some((line, Instant::now()));
        }
    }
}
