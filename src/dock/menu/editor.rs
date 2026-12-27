//! The options of a tile made by the person.
use super::Outcome;
use crate::graphics::Image;
use crate::lang::{fill, tr};
use crate::tiles::custom::{Action, Definition, Source, COLORS, ICON, MOST_SPEED, MUSIC};

const MINUTES: [u32; 12] = [1, 3, 5, 10, 15, 20, 25, 30, 45, 60, 90, 120];
const EVERY: [u64; 7] = [5, 10, 30, 60, 300, 900, 3600];
const SPEEDS: [i32; 3] = [1, 2, MOST_SPEED];
const MOST_FRAMES: usize = 32;
const MAX_TITLE: usize = 24;
const MAX_TEXT: usize = 500;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Field {
    Title,
    Minutes,
    /// The folder of the disk, or the command of the script.
    Text,
    Every,
    Show,
    Image,
    /// Those of a file with several.
    Frames,
    Speed,
    Play,
    Pressed,
    Tap,
    /// What is opened or run.
    Target,
    Music,
    Confirm,
    Color,
    Save,
    Delete,
}

/// How the value of a field is changed.
pub enum Control {
    /// It is written with the keyboard. The example is seen while it is empty.
    Text {
        value: String,
        example: &'static str,
    },
    /// With a button on each side.
    Stepper(String),
    /// All of them are seen, and one is chosen.
    Options(Vec<&'static str>, usize),
    Colors(usize),
    /// It opens the images. The name of the chosen one.
    Image(String),
    /// Whether it can be saved.
    Save(bool),
    /// Whether it was already asked.
    Delete(bool),
    Button,
}

/// A list of things that can be changed.
pub trait Form {
    fn title(&self) -> &'static str;
    fn count(&self) -> usize;
    fn name(&self, i: usize) -> String;
    fn control(&self, i: usize) -> Control;
    /// Goes to the next value, or the previous one.
    fn adjust(&mut self, i: usize, step: isize);
    /// One of the buttons.
    fn activate(&mut self, i: usize) -> Option<Outcome>;
    /// Under the picture beside the list.
    fn caption(&self) -> &'static str;

    fn is_button(&self, i: usize) -> bool {
        matches!(self.control(i), Control::Save(_) | Control::Delete(_) | Control::Button | Control::Image(_))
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
    /// The image of a row, and another one for it.
    fn image(&self, _i: usize) -> Option<String> {
        None
    }
    fn set_image(&mut self, _i: usize, _name: Option<String>) {}
    /// The tile that is being changed, to show it.
    fn definition(&self) -> Option<&Definition> {
        None
    }
    /// What is shown if it is not a tile.
    fn picture(&self) -> Option<Image> {
        None
    }
}

pub struct Editor {
    definition: Definition,
    is_new: bool,
    can_run: bool,
    /// They change with the values: some only make sense with others.
    fields: Vec<Field>,
    /// It was asked to delete it, and the next time it is.
    is_sure: bool,
}

impl Editor {
    pub fn new(mut definition: Definition, is_new: bool, can_run: bool) -> Editor {
        if is_new && definition.source == Source::Button {
            definition.title.clear(); // an image needs no name
        }
        let mut editor = Editor { definition, is_new, can_run, fields: vec![], is_sure: false };
        editor.update_fields();
        editor
    }

    fn update_fields(&mut self) {
        let one = &self.definition;
        let mut fields = vec![Field::Title];
        fields.extend(match one.source {
            Source::Clock | Source::Button => &[][..],
            Source::Timer(_) => &[Field::Minutes, Field::Show],
            Source::Disk(_) => &[Field::Text, Field::Show],
            Source::Script(_) if one.image.is_some() => &[Field::Text, Field::Every],
            Source::Script(_) => &[Field::Text, Field::Every, Field::Show],
        });
        if matches!(one.source, Source::Script(_) | Source::Button) {
            fields.push(Field::Image);
            if one.image.as_ref().is_some_and(|name| !name.starts_with(ICON)) {
                fields.extend([Field::Frames, Field::Speed, Field::Play]);
            }
            if one.image.is_some() {
                fields.push(Field::Pressed);
            }
        }
        // a timer already does something
        if self.can_run && !matches!(one.source, Source::Timer(_)) {
            fields.push(Field::Tap);
            fields.extend(match one.tap {
                Action::None => &[][..],
                Action::Open(_) | Action::Run(_) => &[Field::Target, Field::Confirm],
                Action::Music(_) => &[Field::Music],
            });
        }
        fields.extend([Field::Color, Field::Save]);
        if !self.is_new {
            fields.push(Field::Delete);
        }
        self.fields = fields;
    }

    fn set_tap(&mut self, kind: usize) {
        // what was written is still there if it goes from one to the other
        let text = match &self.definition.tap {
            Action::Open(text) | Action::Run(text) => text.clone(),
            _ => String::new(),
        };
        self.definition.tap = match kind {
            0 => Action::None,
            1 => Action::Open(text),
            2 => Action::Run(text),
            _ => Action::Music(MUSIC[0]),
        };
    }

    /// Where it starts: at what has to be written, if there is something.
    pub fn first_focus(&self) -> usize {
        self.fields.iter().position(|field| self.is_untried() && *field == Field::Text).unwrap_or(0)
    }

    fn is_untried(&self) -> bool {
        self.is_new && matches!(self.definition.source, Source::Script(_))
    }

    /// Whether nothing that it needs is missing.
    fn is_ready(&self) -> bool {
        let is_written = |text: &str| !text.trim().is_empty();
        let has_source = !matches!(&self.definition.source, Source::Script(text) if !is_written(text));
        let tap = &self.definition.tap;
        has_source && !matches!(tap, Action::Open(text) | Action::Run(text) if !is_written(text))
    }

    /// The position of the current value of a row with all of them in sight.
    fn chosen(&self, field: Field) -> Option<(usize, usize)> {
        let one = &self.definition;
        Some(match field {
            Field::Show => (one.has_bar as usize, 2),
            Field::Play => (one.on_touch as usize, 2),
            Field::Confirm => (one.confirm as usize, 2),
            Field::Color => (one.color, COLORS.len()),
            Field::Speed => (SPEEDS.iter().rposition(|speed| *speed <= one.speed).unwrap_or(0), SPEEDS.len()),
            Field::Tap => match one.tap {
                Action::None => (0, 4),
                Action::Open(_) => (1, 4),
                Action::Run(_) => (2, 4),
                Action::Music(_) => (3, 4),
            },
            Field::Music => {
                (MUSIC.iter().position(|what| one.tap == Action::Music(what)).unwrap_or(0), MUSIC.len())
            }
            _ => return None,
        })
    }

    fn text(&mut self, i: usize) -> Option<(&mut String, usize)> {
        match (self.fields[i], &mut self.definition) {
            (Field::Title, one) => Some((&mut one.title, MAX_TITLE)),
            (Field::Text, Definition { source: Source::Disk(text) | Source::Script(text), .. }) => {
                Some((text, MAX_TEXT))
            }
            (Field::Target, Definition { tap: Action::Open(text) | Action::Run(text), .. }) => {
                Some((text, MAX_TEXT))
            }
            _ => None,
        }
    }
}

impl Form for Editor {
    fn title(&self) -> &'static str {
        if self.is_new {
            tr("New tile")
        } else {
            tr("Change tile")
        }
    }

    fn count(&self) -> usize {
        self.fields.len()
    }

    fn name(&self, i: usize) -> String {
        let name = match self.fields[i] {
            Field::Title => tr("Title"),
            Field::Minutes => tr("Time"),
            Field::Text if matches!(self.definition.source, Source::Script(_)) => tr("Command"),
            Field::Text => tr("Folder"),
            Field::Every => tr("Every"),
            Field::Show => tr("Show"),
            Field::Image => tr("Image"),
            Field::Frames => tr("Frames"),
            Field::Speed => tr("Speed"),
            Field::Play => tr("It moves"),
            Field::Pressed => tr("Pressed image"),
            Field::Tap => tr("When touched"),
            Field::Target if matches!(self.definition.tap, Action::Run(_)) => tr("Command"),
            Field::Target => tr("What to open"),
            Field::Music => tr("Music"),
            Field::Confirm => tr("Ask first"),
            Field::Color => tr("Color"),
            Field::Save if !self.is_ready() => tr("Something is not written yet"),
            Field::Save if self.is_new => tr("Add"),
            Field::Save => tr("Save"),
            Field::Delete if self.is_sure => tr("Press again to delete it"),
            Field::Delete => tr("Delete"),
        };
        name.into()
    }

    fn control(&self, i: usize) -> Control {
        let one = &self.definition;
        let text = |value: &str, example| Control::Text { value: value.into(), example };
        let options =
            |names| Control::Options(names, self.chosen(self.fields[i]).map_or(0, |(chosen, _)| chosen));
        match (self.fields[i], &one.source) {
            (Field::Title, _) => text(&one.title, ""),
            (Field::Text, Source::Script(command)) => text(command, "echo 42"),
            (Field::Text, Source::Disk(folder)) => text(folder, "/"),
            (Field::Minutes, Source::Timer(minutes)) => Control::Stepper(fill("{} min", &[minutes])),
            (Field::Every, _) => Control::Stepper(duration(one.every)),
            (Field::Show, _) => options(vec![tr("Number"), tr("Number and bar")]),
            (Field::Image | Field::Pressed, _) => Control::Image(match self.image(i) {
                Some(name) => name.strip_prefix(ICON).unwrap_or(&name).to_string(),
                None if self.fields[i] == Field::Pressed => tr("The same one").into(),
                None => tr("None").into(),
            }),
            (Field::Frames, _) => Control::Stepper(match one.frames {
                None => tr("Automatic").into(),
                Some((columns, 1)) => columns.to_string(),
                Some((columns, rows)) => format!("{columns} x {rows}"),
            }),
            (Field::Speed, _) => options(vec![tr("Slow"), tr("Normal"), tr("Fast")]),
            (Field::Play, _) => options(vec![tr("Always"), tr("When touched")]),
            (Field::Tap, _) => options(vec![tr("Nothing"), tr("Open"), tr("Command"), tr("Music")]),
            (Field::Target, _) => match &one.tap {
                Action::Run(command) => text(command, "notify-send Hola"),
                Action::Open(what) => text(what, "https://github.com"),
                _ => text("", ""),
            },
            (Field::Music, _) => options(vec![tr("Pause"), tr("Next"), tr("Previous")]),
            (Field::Confirm, _) => options(vec![tr("No"), tr("Yes")]),
            (Field::Color, _) => Control::Colors(one.color),
            (Field::Delete, _) => Control::Delete(self.is_sure),
            _ => Control::Save(self.is_ready()),
        }
    }

    fn pick(&mut self, i: usize, value: usize) {
        let one = &mut self.definition;
        match self.fields[i] {
            Field::Show => one.has_bar = value == 1,
            Field::Play => one.on_touch = value == 1,
            Field::Confirm => one.confirm = value == 1,
            Field::Color if value < COLORS.len() => one.color = value,
            Field::Speed if value < SPEEDS.len() => one.speed = SPEEDS[value],
            Field::Music if value < MUSIC.len() => one.tap = Action::Music(MUSIC[value]),
            Field::Tap => self.set_tap(value),
            _ => {}
        }
        self.update_fields();
    }

    fn image(&self, i: usize) -> Option<String> {
        match self.fields[i] {
            Field::Image => self.definition.image.clone(),
            Field::Pressed => self.definition.pressed.clone(),
            _ => None,
        }
    }

    fn set_image(&mut self, i: usize, name: Option<String>) {
        let one = &mut self.definition;
        match self.fields[i] {
            Field::Image => (one.image, one.frames) = (name, None),
            Field::Pressed => one.pressed = name,
            _ => {}
        }
        self.update_fields();
    }

    fn write(&mut self, i: usize, letter: char) -> bool {
        let Some((text, max)) = self.text(i) else { return false };
        if text.chars().count() < max {
            text.push(letter);
        }
        true
    }

    fn erase(&mut self, i: usize) {
        if let Some((text, _)) = self.text(i) {
            text.pop();
        }
    }

    fn adjust(&mut self, i: usize, step: isize) {
        let one = &mut self.definition;
        match (self.fields[i], &mut one.source) {
            (Field::Minutes, Source::Timer(minutes)) => *minutes = next(&MINUTES, *minutes, step),
            (Field::Every, _) => one.every = next(&EVERY, one.every, step),
            (Field::Frames, _) => {
                let count = one.frames.map_or(0, |(columns, _)| columns);
                let count = count.saturating_add_signed(step).min(MOST_FRAMES);
                one.frames = (count > 0).then_some((count, 1));
            }
            (field, _) => {
                if let Some((chosen, count)) = self.chosen(field) {
                    self.pick(i, (chosen as isize + step).rem_euclid(count as isize) as usize);
                }
            }
        }
    }

    fn activate(&mut self, i: usize) -> Option<Outcome> {
        match self.fields[i] {
            Field::Image | Field::Pressed => return Some(Outcome::AskImage),
            Field::Save if self.is_ready() => {
                let mut saved = self.definition.clone();
                saved.title = saved.title.trim().into();
                return Some(Outcome::Save(saved));
            }
            Field::Delete if self.is_sure => return Some(Outcome::Delete(self.definition.name.clone())),
            Field::Delete => self.is_sure = true,
            _ => {}
        }
        None
    }

    fn leave(&mut self) {
        self.is_sure = false;
    }

    fn definition(&self) -> Option<&Definition> {
        Some(&self.definition)
    }

    fn caption(&self) -> &'static str {
        // a new command has not run yet
        if self.is_untried() {
            tr("It will run when added")
        } else {
            tr("This is how it looks")
        }
    }
}

/// The value after another one, or before it, even if the current one is not in the list.
fn next<T: Copy + PartialOrd>(values: &[T], current: T, step: isize) -> T {
    let found = if step > 0 {
        values.iter().find(|value| **value > current)
    } else {
        values.iter().rev().find(|value| **value < current)
    };
    let around = if step > 0 { values[0] } else { values[values.len() - 1] };
    found.copied().unwrap_or(around)
}

fn duration(seconds: u64) -> String {
    match seconds {
        0..60 => fill("{} s", &[&seconds]),
        60..3600 => fill("{} min", &[&(seconds / 60)]),
        _ => fill("{} h", &[&(seconds / 3600)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_out_of_the_list() {
        assert_eq!((next(&EVERY, 45, 1), next(&EVERY, 45, -1)), (60, 30));
        assert_eq!((next(&EVERY, 3600, 1), next(&EVERY, 5, -1)), (5, 3600));
    }
}
