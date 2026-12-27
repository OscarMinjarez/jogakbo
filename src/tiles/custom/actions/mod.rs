//! What a tile can do when it is touched. To add another one: a type that implements Action, and
//! its line in the list.
mod media;
mod open;
mod run;
mod sound;
mod theme;

use super::kit::{Action, Shell};
use std::path::Path;
use std::rc::Rc;

/// What the dock has to do.
#[derive(Clone, PartialEq, Debug)]
pub enum Effect {
    /// "play", "next" or "previous".
    Media(&'static str),
    Volume(Change),
    /// Mutes it, or opens it.
    Microphone,
    /// Another theme; without a name, the one that follows.
    Theme(String),
    Start(Start),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Change {
    Up,
    Down,
    Mute,
}

/// Something that ends when it ends, and that only the PC of the person can do.
#[derive(Clone, PartialEq, Debug)]
pub enum Start {
    /// A page, a file or a program. From this folder.
    Open(String),
    Run(Shell),
}

/// tiles: the folder where the commands start.
pub fn all(tiles: &Path) -> Vec<Rc<dyn Action>> {
    vec![
        Rc::new(open::Open),
        Rc::new(run::Run::new(tiles)),
        Rc::new(media::Media),
        Rc::new(sound::Volume),
        Rc::new(sound::Microphone),
        Rc::new(theme::ChangeTheme),
    ]
}
