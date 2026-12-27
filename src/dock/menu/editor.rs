//! The options of a tile, or of a theme. It knows nothing about them: it shows whatever settings
//! they declare, and keeps their values.
use super::form::{Control, Form};
use super::Outcome;
use crate::graphics::theme::{self, Theme, COLOR_NAMES, MAX_CORNERS};
use crate::graphics::Image;
use crate::lang::{tr, translate};
use crate::tiles::custom::setting::{Gallery, Kind, Setting};
use crate::tiles::custom::{Definition, Kit, ICON};
use std::rc::Rc;

const MAX_TEXT: usize = 500;
/// Colors that go well in a dock: from dark to light, and then the vivid ones.
const TINTS: [&str; 24] = [
    "#000000", "#0d0f14", "#16181d", "#1b1c20", "#242933", "#2e3440", "#1a1025", "#102a2a", "#4a4f5c",
    "#8b909c", "#c8ccd6", "#e4e6eb", "#fbfbfd", "#ffffff", "#e0815f", "#f3c969", "#ffd166", "#7cc99a",
    "#6ee7b7", "#88c0d0", "#6db3f2", "#a78bfa", "#ff7ac6", "#ec6a5e",
];

/// What is being changed.
#[derive(Clone, Copy, PartialEq)]
enum Subject {
    Tile { can_run: bool },
    Theme,
}

pub struct Editor {
    subject: Subject,
    definition: Definition,
    is_new: bool,
    kit: Rc<Kit>,
    /// They change with the values. After them, the buttons.
    settings: Vec<Setting>,
    /// It was asked to delete it, and the next time it is.
    is_sure: bool,
}

/// The settings of a theme.
fn theme_settings() -> Vec<Setting> {
    let corners = (0..=MAX_CORNERS).step_by(4).map(|corners| (corners.to_string(), corners.to_string()));
    let tint = |key: &str, label: &str| Setting::new(key, label, "", Kind::Tint);
    vec![
        Setting::text("title", tr("Title"), ""),
        Setting::choice("style", tr("Drawings"), &[("smooth", tr("Smooth")), ("pixel", tr("Pixels"))]),
        Setting::steps("corners", tr("Corners"), "0", corners.collect()),
        Setting::text("font", tr("Font"), "/.../Font.ttf"),
        tint("page", tr("Back")),
        tint("background", tr("Tiles")),
        tint("text", tr("Text")),
        tint("bright", tr("Numbers")),
        tint("accent", tr("Highlight")),
        tint("green", tr("Good")),
        tint("yellow", tr("Careful")),
        tint("red", tr("Bad")),
    ]
}

impl Editor {
    pub fn tile(definition: Definition, is_new: bool, can_run: bool, kit: Rc<Kit>) -> Editor {
        Editor::new(Subject::Tile { can_run }, definition, is_new, kit)
    }

    /// The theme has the name and the values of the definition.
    pub fn theme(theme: Definition, is_new: bool, kit: Rc<Kit>) -> Editor {
        Editor::new(Subject::Theme, theme, is_new, kit)
    }

    fn new(subject: Subject, definition: Definition, is_new: bool, kit: Rc<Kit>) -> Editor {
        let mut editor = Editor { subject, definition, is_new, kit, settings: vec![], is_sure: false };
        editor.update();
        editor
    }

    fn update(&mut self) {
        self.settings = match self.subject {
            Subject::Tile { can_run } => self.definition.settings(&self.kit, can_run),
            Subject::Theme => theme_settings(),
        };
    }

    /// Where it starts: at what has to be written, if there is something.
    pub fn first_focus(&self) -> usize {
        self.settings.iter().position(|setting| self.is_missing(setting)).unwrap_or(0)
    }

    fn value(&self, setting: &Setting) -> String {
        let value = self.definition.values.get(&setting.key);
        match value.filter(|value| !(matches!(setting.kind, Kind::Pick(..)) && *value == "no")) {
            Some(value) => value.into(),
            // an empty title is not the same as none
            None if setting.key == "title" && matches!(self.subject, Subject::Tile { .. }) => {
                self.definition.title().into()
            }
            None => setting.usual.clone(),
        }
    }

    fn is_missing(&self, setting: &Setting) -> bool {
        let is_required = matches!(setting.kind, Kind::Text { is_required: true, .. });
        is_required && self.value(setting).trim().is_empty()
    }

    fn is_ready(&self) -> bool {
        !self.settings.iter().any(|setting| self.is_missing(setting))
    }

    fn change(&mut self, i: usize, value: &str) {
        let Some(setting) = self.settings.get(i) else { return };
        let key = setting.key.clone();
        self.definition.values.set(&key, value);
        if key == "image" {
            self.definition.values.set("frames", "auto"); // those were of the other one
        }
        self.update();
    }

    /// The values of a row that goes from one to the next one.
    fn values(&self, setting: &Setting) -> Vec<String> {
        let own = |values: &[(String, String)]| values.iter().map(|(value, _)| value.clone()).collect();
        match &setting.kind {
            Kind::Choice(values) | Kind::Steps(values) => own(values),
            Kind::Color => COLOR_NAMES.map(String::from).into(),
            Kind::Tint => TINTS.map(String::from).into(),
            Kind::Text { .. } | Kind::Pick(..) => vec![],
        }
    }

    /// The label of what is chosen in another screen.
    fn chosen_title(&self, gallery: Gallery, value: &str) -> String {
        match gallery {
            Gallery::Images => value.strip_prefix(ICON).unwrap_or(value).into(),
            Gallery::Actions => self.kit.action(value).map_or(value.into(), |action| action.title()),
            Gallery::Themes => self.kit.themes.title(value),
        }
    }

    fn is_save(&self, i: usize) -> bool {
        i == self.settings.len()
    }
}

impl Form for Editor {
    fn title(&self) -> String {
        let title = match (self.subject, self.is_new) {
            (Subject::Tile { .. }, true) => tr("New tile"),
            (Subject::Tile { .. }, false) => tr("Change tile"),
            (Subject::Theme, true) => tr("New theme"),
            (Subject::Theme, false) => tr("Change theme"),
        };
        title.into()
    }

    /// One more to save it and, if it exists, another one to delete it.
    fn count(&self) -> usize {
        self.settings.len() + if self.is_new { 1 } else { 2 }
    }

    fn name(&self, i: usize) -> String {
        let name = match self.settings.get(i) {
            Some(setting) => return setting.label.clone(),
            None if self.is_save(i) && !self.is_ready() => tr("Something is not written yet"),
            None if self.is_save(i) && self.is_new => tr("Add"),
            None if self.is_save(i) => tr("Save"),
            None if self.is_sure => tr("Press again to delete it"),
            None => tr("Delete"),
        };
        name.into()
    }

    fn control(&self, i: usize) -> Control {
        let Some(setting) = self.settings.get(i) else {
            return if self.is_save(i) {
                Control::Save(self.is_ready())
            } else {
                Control::Delete(self.is_sure)
            };
        };
        let value = self.value(setting);
        match &setting.kind {
            Kind::Text { example, .. } => Control::Text { value, example: example.clone() },
            Kind::Choice(values) => {
                let labels = values.iter().map(|(_, label)| label.clone()).collect();
                Control::Options(labels, values.iter().position(|(known, _)| *known == value))
            }
            Kind::Steps(values) => {
                let known = values.iter().find(|(known, _)| *known == value);
                Control::Stepper(known.map_or(value, |(_, label)| label.clone()))
            }
            Kind::Color => Control::Colors(COLOR_NAMES.iter().position(|name| *name == value)),
            Kind::Tint => Control::Tint(value),
            Kind::Pick(_, none) if value.is_empty() => Control::Choose(none.clone()),
            Kind::Pick(gallery, _) => Control::Choose(self.chosen_title(*gallery, &value)),
        }
    }

    fn pick(&mut self, i: usize, value: usize) {
        let chosen = self.settings.get(i).and_then(|setting| self.values(setting).into_iter().nth(value));
        if let Some(chosen) = chosen {
            self.change(i, &chosen);
        }
    }

    fn adjust(&mut self, i: usize, step: isize) {
        let next =
            self.settings.get(i).and_then(|setting| next(&self.values(setting), &self.value(setting), step));
        if let Some(next) = next {
            self.change(i, &next);
        }
    }

    fn write(&mut self, i: usize, letter: char) -> bool {
        let Some(setting) = self.settings.get(i) else { return false };
        let mut value = self.value(setting);
        match setting.kind {
            Kind::Text { .. } if value.chars().count() >= MAX_TEXT => return true,
            Kind::Text { .. } => value.push(letter),
            // from the start, once it is complete
            Kind::Tint if letter == '#' || value.len() >= 7 && letter.is_ascii_hexdigit() => {
                value = "#".into();
                value.extend(Some(letter).filter(char::is_ascii_hexdigit));
            }
            Kind::Tint if letter.is_ascii_hexdigit() => value.push(letter.to_ascii_lowercase()),
            Kind::Tint => return true,
            _ => return false,
        }
        self.change(i, &value);
        true
    }

    fn erase(&mut self, i: usize) {
        let Some(setting) = self.settings.get(i) else { return };
        if matches!(setting.kind, Kind::Text { .. } | Kind::Tint) {
            let mut value = self.value(setting);
            value.pop();
            self.change(i, &value);
        }
    }

    fn gallery(&self, i: usize) -> Option<(Gallery, String)> {
        let setting = self.settings.get(i)?;
        let Kind::Pick(gallery, _) = setting.kind else { return None };
        Some((gallery, self.value(setting)))
    }

    fn set(&mut self, i: usize, value: &str) {
        self.change(i, if value.is_empty() { "no" } else { value });
    }

    fn activate(&mut self, i: usize) -> Option<Outcome> {
        if let Some(setting) = self.settings.get(i) {
            let Kind::Pick(gallery, none) = &setting.kind else { return None };
            return Some(Outcome::Pick(*gallery, none.clone()));
        }
        let is_theme = self.subject == Subject::Theme;
        if self.is_save(i) {
            let mut saved = self.definition.clone();
            let title = saved.values.get("title").unwrap_or("").trim().to_string();
            if saved.values.has("title") {
                saved.values.set("title", &title);
            }
            return self.is_ready().then_some(match is_theme {
                true => Outcome::SaveTheme(saved),
                false => Outcome::Save(saved),
            });
        }
        if !self.is_sure {
            self.is_sure = true;
            return None;
        }
        let name = self.definition.name.clone();
        Some(if is_theme { Outcome::DeleteTheme(name) } else { Outcome::Delete(name) })
    }

    fn leave(&mut self) {
        self.is_sure = false;
    }

    fn definition(&self) -> Option<&Definition> {
        (self.subject != Subject::Theme).then_some(&self.definition)
    }

    fn picture(&self) -> Option<Image> {
        let theme = Rc::new(Theme::from_values(&self.definition.values));
        (self.subject == Subject::Theme).then(|| theme::with(theme, theme::sample))
    }

    fn caption(&self) -> &'static str {
        let has_command = || {
            let source = self.definition.source(&self.kit);
            source.is_some_and(|source| source.needs_pc())
        };
        // a new command has not run yet
        if self.is_new && self.subject != Subject::Theme && has_command() {
            tr("It will run when added")
        } else {
            tr("This is how it looks")
        }
    }
}

/// The value after another one, or before it. If the current one is not in the list and they are
/// numbers, the nearest one.
fn next(values: &[String], current: &str, step: isize) -> Option<String> {
    let last = values.len().checked_sub(1)?;
    if let Some(i) = values.iter().position(|value| value == current) {
        return Some(values[(i as isize + step).rem_euclid(values.len() as isize) as usize].clone());
    }
    let number = |text: &str| text.parse::<f64>().ok();
    let found = number(current).and_then(|current| {
        let is_after = |value: &&String| number(value).is_some_and(|value| value > current);
        let is_before = |value: &&String| number(value).is_some_and(|value| value < current);
        if step > 0 {
            values.iter().find(is_after)
        } else {
            values.iter().rev().find(is_before)
        }
    });
    Some(found.unwrap_or(&values[if step > 0 { 0 } else { last }]).clone())
}

/// A theme that starts as another one. The colors that come from others are left to them.
pub fn copy_of_theme(name: String, kit: &Kit, other: &str) -> Definition {
    let mut values = kit.themes.values(other).unwrap_or_default();
    for key in ["empty", "ground", "border", "gray"] {
        values.remove(key);
    }
    let title = values.get("title").map(translate).unwrap_or_default();
    values.set("title", &format!("{title} 2"));
    Definition { name, values }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_out_of_the_list() {
        let values = ["5", "10", "30"].map(String::from);
        let next = |current, step| next(&values, current, step).unwrap();
        assert_eq!((next("7", 1), next("7", -1)), ("10".into(), "5".into()));
        assert_eq!((next("30", 1), next("5", -1), next("x", 1)), ("5".into(), "30".into(), "5".into()));
        assert_eq!(super::next(&[], "5", 1), None);
    }

    #[test]
    fn writing_a_color() {
        let kit = Rc::new(Kit::new(std::path::Path::new("/nonexistent")));
        let mut editor = Editor::theme(copy_of_theme("mine".into(), &kit, "nord"), true, kit);
        let i = editor.settings.iter().position(|setting| setting.key == "page").unwrap();
        "#12zAB".chars().for_each(|letter| assert!(editor.write(i, letter)));
        assert_eq!(editor.definition.values.get("page"), Some("#12ab"));
        "00".chars().for_each(|letter| assert!(editor.write(i, letter)));
        assert_eq!(editor.definition.values.get("page"), Some("#12ab00"));
        editor.adjust(i, 1);
        assert_eq!(editor.definition.values.get("page"), Some(TINTS[0]));
        assert!(matches!(editor.activate(editor.count() - 1), Some(Outcome::SaveTheme(_))));
    }
}
