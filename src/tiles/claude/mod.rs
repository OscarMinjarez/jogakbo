//! What Claude Code, or another AI, is doing, acted out by its mascot.
mod ai;
mod scene;
mod snowman;

pub use ai::Ai;
use scene::{happy_scene, on_wide_floor, scene};

use super::{draw_footer, modified, new_tile, seconds};
use crate::graphics::{theme, Font, Image, Pixel, Span};
use crate::lang::tr;
use std::{fs, path::Path};

const FORGET_SECONDS: f64 = 12.0 * 3600.0;
/// The last action stays this long: many of them last milliseconds.
const ACTION_SECONDS: f64 = 3.0;
const RESULT_SECONDS: f64 = 60.0;
/// Without news for this long, a session is no longer working.
const STUCK_SECONDS: f64 = 1800.0;
const SLEEP_SECONDS: f64 = 300.0;

/// From highest to lowest priority: name in the files, and text.
pub const STATES: [(&str, &str); 13] = [
    ("waiting", "Needs you"),
    ("agents", "With helpers"),
    ("running", "Running"),
    ("writing", "Coding"),
    ("reading", "Reading"),
    ("working", "Working"),
    ("web", "On the web"),
    ("thinking", "Thinking"),
    ("compacting", "Summarizing"),
    ("error", "Error"),
    ("done", "Done"),
    ("ready", "Ready"),
    ("asleep", "Sleeping"),
];

/// Position in STATES.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct State(usize);

impl Default for State {
    fn default() -> State {
        State::ASLEEP
    }
}

impl State {
    const ASLEEP: State = State(STATES.len() - 1);

    pub fn all() -> impl Iterator<Item = State> {
        (0..STATES.len()).map(State)
    }

    fn from_name(name: &str) -> Option<State> {
        STATES.iter().position(|state| state.0 == name).map(State)
    }

    pub fn name(self) -> &'static str {
        STATES[self.0].0
    }

    pub fn is_asleep(self) -> bool {
        self == State::ASLEEP
    }

    fn is_active(self) -> bool {
        !matches!(self.name(), "ready" | "asleep" | "done" | "error")
    }
}

fn is_action(name: &str) -> bool {
    matches!(name, "writing" | "reading" | "running" | "web" | "agents" | "working")
}

/// What is shown of all the open sessions.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Activity {
    pub state: State,
    /// How many are active.
    pub sessions: usize,
    /// Whose session it is.
    pub ai: Ai,
}

/// One session: its state, and seconds since it changed.
struct Session {
    state: State,
    age: f64,
    ai: Ai,
}

/// The most important state and, of several that are the same, the latest one.
pub fn current(run: &Path, now: f64) -> Activity {
    let mut sessions = vec![];
    for entry in fs::read_dir(run).into_iter().flatten().flatten() {
        if !entry.file_name().as_encoded_bytes().starts_with(b".") {
            sessions.extend(read_session(&entry.path(), now));
        }
    }
    let active = sessions.iter().filter(|session| session.state.is_active()).count();
    let order = |a: &Session, b: &Session| a.state.cmp(&b.state).then(a.age.total_cmp(&b.age));
    let shown = sessions.into_iter().min_by(order);
    shown.map_or(Activity::default(), |shown| Activity { state: shown.state, sessions: active, ai: shown.ai })
}

/// Each session has a file.
fn read_session(path: &Path, now: f64) -> Option<Session> {
    let text = fs::read_to_string(path).ok()?;
    let age = now - seconds(modified(path)?);
    if age > FORGET_SECONDS {
        let _ = fs::remove_file(path);
        return None;
    }
    parse_session(&text, age)
}

/// State, time, the action before it and whose it is.
fn parse_session(text: &str, mut age: f64) -> Option<Session> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut name = *words.first()?;
    State::from_name(name)?;
    if name == "thinking" && age < ACTION_SECONDS {
        name = words.get(2).copied().filter(|previous| is_action(previous)).unwrap_or(name);
    }
    if matches!(name, "done" | "error") && age > RESULT_SECONDS {
        name = "ready";
        age -= RESULT_SECONDS;
    } else if (is_action(name) || matches!(name, "thinking" | "compacting")) && age > STUCK_SECONDS {
        name = "ready";
    }
    if name == "ready" && age > SLEEP_SECONDS {
        name = "asleep";
    }
    Some(Session {
        state: State::from_name(name)?,
        age,
        ai: words.get(3).map_or(Ai::default(), |ai| Ai::new(ai)),
    })
}

impl Activity {
    /// Whether the animation goes on from the previous one.
    pub fn continues(&self, before: &Activity) -> bool {
        self.state == before.state && self.ai == before.ai
    }

    /// With its name if it is not Claude.
    pub fn caption(&self) -> (String, Pixel) {
        let mut text = tr(STATES[self.state.0].1).to_string();
        let color = match self.state.name() {
            "waiting" => theme().yellow,
            "done" => theme().green,
            "error" => theme().red,
            _ => theme().text,
        };
        if !self.ai.is_claude() {
            text = format!("{}: {text}", self.ai.name());
        }
        if self.sessions > 1 {
            text += &format!(" ({})", self.sessions);
        }
        (text, color)
    }

    pub fn scene(&self, step: i32) -> Image {
        self.ai.paint(scene(self.state.name(), step))
    }
}

/// poked: steps since it was touched.
pub fn render(font: &Font, span: Span, activity: &Activity, step: i32, poked: Option<i32>) -> Image {
    let mut tile = new_tile(span);
    let size = span.art(1);
    let art = match poked {
        Some(poked) => activity.ai.paint(happy_scene(poked)),
        None => activity.scene(step),
    };
    tile.paste(&on_wide_floor(&art, size.width, size.height).upscale(size.scale), 0, 0);
    let (text, color) = activity.caption();
    draw_footer(&mut tile, font, &text, color);
    tile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions() {
        for (text, age, state, ai) in [
            ("writing 1 none codex", 0.0, "writing", "Codex"),
            ("thinking 1 running", 1.0, "running", "Claude"),
            ("thinking 1 none gemini", 1.0, "thinking", "Gemini"),
            ("done 1", 100.0, "ready", "Claude"),
        ] {
            let session = parse_session(text, age).unwrap();
            assert_eq!((session.state.name(), session.ai.name().as_str()), (state, ai), "{text}");
        }
        assert!(parse_session("dancing 1", 0.0).is_none() && parse_session("", 0.0).is_none());
    }

    #[test]
    fn captions() {
        let state = State::from_name("writing").unwrap();
        let caption = |ai: &str, sessions| Activity { state, sessions, ai: Ai::new(ai) }.caption().0;
        assert_eq!(caption("claude", 1), tr("Coding"));
        assert_eq!(caption("codex", 2), format!("Codex: {} (2)", tr("Coding")));
    }
}
