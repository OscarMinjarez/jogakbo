//! What Claude Code is doing, acted out by its mascot.
mod scene;
mod snowman;

pub use scene::scene;
use scene::{happy_scene, on_wide_floor};

use super::{draw_footer, modified, new_tile, seconds};
use crate::graphics::{Font, Image, Pixel, Span, GREEN, RED, TEXT, YELLOW};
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
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct State(usize);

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

/// The most important state among all open sessions, and how many are active.
pub fn current_state(run: &Path, now: f64) -> (State, usize) {
    let mut states = vec![];
    for entry in fs::read_dir(run).into_iter().flatten().flatten() {
        if !entry.file_name().as_encoded_bytes().starts_with(b".") {
            states.extend(session_state(&entry.path(), now));
        }
    }
    let active = states.iter().filter(|state| state.is_active()).count();
    (states.into_iter().min().unwrap_or(State::ASLEEP), active)
}

/// Each session has a file: state, time and the action before it.
fn session_state(path: &Path, now: f64) -> Option<State> {
    let text = fs::read_to_string(path).ok()?;
    let mut age = now - seconds(modified(path)?);
    let mut words = text.split_whitespace();
    let mut name = words.next()?;
    if age > FORGET_SECONDS {
        let _ = fs::remove_file(path);
        return None;
    }
    State::from_name(name)?;
    if name == "thinking" && age < ACTION_SECONDS {
        name = words.nth(1).filter(|previous| is_action(previous)).unwrap_or(name);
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
    State::from_name(name)
}

pub fn caption(state: State, sessions: usize) -> (String, Pixel) {
    let text = tr(STATES[state.0].1);
    let color = match state.name() {
        "waiting" => YELLOW,
        "done" => GREEN,
        "error" => RED,
        _ => TEXT,
    };
    let text = if sessions > 1 { format!("{text} ({sessions})") } else { text.to_string() };
    (text, color)
}

/// poked: steps since it was touched.
pub fn render(
    font: &Font,
    span: Span,
    state: State,
    step: i32,
    sessions: usize,
    poked: Option<i32>,
) -> Image {
    let mut tile = new_tile(span);
    let size = span.art(1);
    let art = match poked {
        Some(poked) => happy_scene(poked),
        None => scene(state.name(), step),
    };
    tile.paste(&on_wide_floor(&art, size.width, size.height).upscale(size.scale), 0, 0);
    let (text, color) = caption(state, sessions);
    draw_footer(&mut tile, font, &text, color);
    tile
}
