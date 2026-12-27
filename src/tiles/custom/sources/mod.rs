//! What a tile can show. To add another one: a type that implements Source, and its line in the
//! list.
mod button;
mod clock;
mod disk;
mod script;
mod timer;

use super::kit::Source;
use std::path::Path;
use std::rc::Rc;

/// tiles: the folder where the scripts start.
pub fn all(tiles: &Path) -> Vec<Rc<dyn Source>> {
    vec![
        Rc::new(clock::Clock),
        Rc::<timer::Timers>::default(),
        Rc::<disk::Disks>::default(),
        Rc::new(button::Button),
        Rc::new(script::Script::new(tiles)),
    ]
}
