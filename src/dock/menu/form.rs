//! A list of things that can be changed, each one in a row.
use super::Outcome;
use crate::graphics::Image;
use crate::tiles::custom::setting::Gallery;
use crate::tiles::custom::Definition;

/// How the value of a row is changed.
pub enum Control {
    /// It is written with the keyboard. The example is seen while it is empty.
    Text {
        value: String,
        example: String,
    },
    /// With a button on each side.
    Stepper(String),
    /// All of them are seen, and one is chosen.
    Options(Vec<String>, Option<usize>),
    /// Those of the theme.
    Colors(Option<usize>),
    /// Any color: it can be written, or changed as a stepper.
    Tint(String),
    /// It opens another screen. What is chosen now.
    Choose(String),
    /// Whether it can be saved.
    Save(bool),
    /// Whether it was already asked.
    Delete(bool),
    Button,
}

pub trait Form {
    fn title(&self) -> String;
    fn count(&self) -> usize;
    fn name(&self, i: usize) -> String;
    fn control(&self, i: usize) -> Control;
    /// Goes to the next value, or the previous one.
    fn adjust(&mut self, i: usize, step: isize);
    /// One of the buttons.
    fn activate(&mut self, i: usize) -> Option<Outcome>;

    fn is_button(&self, i: usize) -> bool {
        matches!(
            self.control(i),
            Control::Save(_) | Control::Delete(_) | Control::Button | Control::Choose(_)
        )
    }
    /// Under the picture beside the list.
    fn caption(&self) -> &'static str {
        ""
    }
    /// One of the values that are seen.
    fn pick(&mut self, _i: usize, _value: usize) {}
    /// False if nothing is written in this row.
    fn write(&mut self, _i: usize, _letter: char) -> bool {
        false
    }
    fn erase(&mut self, _i: usize) {}
    /// Another row is the current one.
    fn leave(&mut self) {}
    /// What can be chosen in another screen, and what is chosen now.
    fn gallery(&self, _i: usize) -> Option<(Gallery, String)> {
        None
    }
    fn set(&mut self, _i: usize, _value: &str) {}
    /// The tile that is being changed, to show it.
    fn definition(&self) -> Option<&Definition> {
        None
    }
    /// What is shown if it is not a tile.
    fn picture(&self) -> Option<Image> {
        None
    }
}
