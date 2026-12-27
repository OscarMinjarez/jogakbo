//! The tiles made by the person. Each one is a file (definition.rs) that puts together a source,
//! which says what it shows, and actions, which are what it does when it is touched (kit.rs).
//! Here is what happens to them: what their commands wrote, and how their last touch went.
mod actions;
mod definition;
mod icons;
mod images;
pub mod kit;
mod plugin;
mod reading;
pub mod setting;
mod sources;
mod view;

pub use actions::{Change, Effect, Start};
pub use definition::Definition;
pub use icons::ICONS;
pub use images::ICON;
pub use kit::{Kit, Shell};

use super::{modified, new_tile, Pc};
use crate::graphics::{font, theme, Image, Span, TILE_HEIGHT, TILE_WIDTH};
use crate::lang::tr;
use crate::values::{is_valid, Folder};
use definition::TAPS;
use images::Images;
use kit::{Moment, Source};
use reading::{Reading, UNKNOWN};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::time::SystemTime;
use std::{fs, io};
use view::Pose;

/// The dock takes about five steps in each second.
const STEPS: i32 = 5;
/// To touch it again, if it asks to confirm.
const CONFIRM_STEPS: i32 = 5 * STEPS;
/// The border that says how it went.
const DONE_STEPS: i32 = STEPS;
const FAILED_STEPS: i32 = 4 * STEPS;
const TOUCHED_STEPS: i32 = 3;
const BORDER: i32 = 4;
/// Values that say nothing: with an image, its title is better.
const BLANKS: [&str; 3] = ["", UNKNOWN, ">_"];

/// The last touch of a tile, and in which step.
struct Touch {
    start: i32,
    state: State,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    /// It has nothing to do.
    Idle,
    /// Another touch confirms it.
    Asking,
    /// Which of its actions, from 0.
    Running(usize),
    /// Whether it went well, and since when.
    Done(bool, i32),
}

/// A command that has to be running, for whoever runs them.
#[derive(Clone, PartialEq, Debug)]
pub struct Job {
    pub name: String,
    pub shell: Shell,
    pub every: u64,
    /// It grows when the tile is touched, to run it at once.
    pub asked: u32,
}

pub struct Custom {
    folder: Folder,
    pub kit: Rc<Kit>,
    definitions: Vec<Definition>,
    /// What each command wrote, with the date of its file.
    results: HashMap<String, (SystemTime, Reading)>,
    asked: HashMap<String, u32>,
    images: Images,
    touches: HashMap<String, Touch>,
    /// The tile under the finger.
    pub held: Option<&'static str>,
}

/// File where the output of a command arrives.
pub fn result_file(name: &str) -> String {
    format!("{RESULT_PREFIX}{name}")
}
pub const RESULT_PREFIX: &str = ".tile-";

fn tiles_of(home: &Path) -> Folder {
    Folder::new(home.join("tiles"))
}

/// The names of the tiles of the person.
pub fn names(home: &Path) -> Vec<String> {
    tiles_of(home).load_all().into_iter().map(|(name, _)| name).collect()
}

impl Custom {
    /// home: the folder with the files of the person.
    pub fn new(home: &Path) -> Custom {
        let folder = tiles_of(home);
        let mut custom = Custom {
            images: Images::new(folder.path()),
            folder,
            kit: Rc::new(Kit::new(home)),
            definitions: vec![],
            results: HashMap::new(),
            asked: HashMap::new(),
            touches: HashMap::new(),
            held: None,
        };
        custom.reload();
        custom
    }

    /// For another dock, that can have other colors and counts its steps again: the timers go on,
    /// and so does what is running.
    pub fn renew(&mut self) {
        self.images = Images::new(self.folder.path());
        self.results.clear();
        self.touches.retain(|_, touch| matches!(touch.state, State::Running(_)));
        self.touches.values_mut().for_each(|touch| touch.start = 0);
    }

    pub fn definitions(&self) -> &[Definition] {
        &self.definitions
    }

    pub fn find(&self, name: &str) -> Option<&Definition> {
        self.definitions.iter().find(|definition| definition.name == name)
    }

    /// Reads the files again. True if something changed.
    pub fn reload(&mut self) -> bool {
        let kit = self.kit.updated();
        let has_kit = kit.is_some();
        if let Some(kit) = kit {
            self.kit = Rc::new(kit);
        }
        let files = self.folder.load_all().into_iter();
        let files = files.filter(|(name, values)| is_valid(name) && values.get("source").is_some());
        let new: Vec<_> = files.map(|(name, values)| Definition::new(name, values, &self.kit)).collect();
        let has_changed = has_kit || new != self.definitions;
        self.definitions = new;
        has_changed
    }

    /// Reads what the commands wrote.
    pub fn load(&mut self, run: &Path) {
        for Definition { name, .. } in &self.definitions {
            let path = run.join(result_file(name));
            let Some(stamp) = modified(&path) else {
                self.results.remove(name);
                continue;
            };
            if self.results.get(name).is_none_or(|(old, _)| *old != stamp) {
                let output = fs::read(&path).unwrap_or_default();
                let reading = Reading::parse(&String::from_utf8_lossy(&output), &font::small());
                self.results.insert(name.clone(), (stamp, reading));
            }
        }
    }

    /// One of each kind, that do not exist yet.
    pub fn drafts(&self, can_run: bool) -> Vec<Definition> {
        let sources = self.kit.sources().iter();
        let sources = sources.filter(|source| can_run || !(source.needs_pc() || source.image().is_some()));
        let name = |source: &dyn Source| self.folder.free_name(source.id());
        sources.map(|source| Definition::draft(name(source.as_ref()), source.as_ref(), &self.kit)).collect()
    }

    /// What it is called in the menus.
    pub fn title(&self, definition: &Definition) -> String {
        let source = || definition.source(&self.kit).map(|source| source.title()).unwrap_or_default();
        Some(definition.title()).filter(|title| !title.is_empty()).map_or_else(source, String::from)
    }

    pub fn save(&mut self, definition: &Definition) -> io::Result<()> {
        self.folder.save(&definition.name, &definition.values)?;
        self.forget(definition);
        Ok(())
    }

    pub fn delete(&mut self, name: &str) -> io::Result<()> {
        self.folder.delete(name)?;
        if let Some(definition) = self.find(name).cloned() {
            self.forget(&definition);
        }
        Ok(())
    }

    fn forget(&mut self, definition: &Definition) {
        self.kit.sources().iter().for_each(|source| source.forget(&definition.name));
        self.reload();
    }

    /// What has to be done, if something.
    pub fn tap(&mut self, name: &str, step: i32, now: f64) -> Option<Effect> {
        let definition = self.find(name)?.clone();
        let before = self.touches.get(name).map(|touch| (touch.state, touch.start));
        let is_asking = before.is_some_and(|(state, start)| {
            state == State::Asking && (0..CONFIRM_STEPS).contains(&(step - start))
        });
        let source = definition.source(&self.kit);
        let state = if let Some(source) = source.filter(|source| source.reacts()) {
            source.tap(name, &definition.args("source"), now);
            State::Idle
        } else if definition.action(TAPS[0]).is_none() {
            self.ask_again(name);
            State::Idle
        } else if before.is_some_and(|(state, _)| matches!(state, State::Running(_))) {
            return None; // the same thing is not done twice at once
        } else if definition.asks_first() && !is_asking {
            State::Asking
        } else {
            State::Running(0)
        };
        self.touches.insert(name.into(), Touch { start: step, state });
        if state != State::Running(0) {
            return None;
        }
        let effect = self.effect(&definition, 0);
        if effect.is_none() {
            self.finish(name, false, step);
        }
        effect
    }

    fn effect(&self, definition: &Definition, position: usize) -> Option<Effect> {
        let place = TAPS.get(position)?;
        let action = self.kit.action(definition.action(place)?)?;
        Some(action.effect(&definition.args(place)))
    }

    /// One of the actions of a tile has ended, well or not. Returns the one that follows.
    pub fn finish(&mut self, name: &str, is_good: bool, step: i32) -> Option<Effect> {
        let definition = self.find(name)?.clone();
        let State::Running(position) = self.touches.get(name)?.state else { return None };
        let has_next = TAPS.get(position + 1).is_some_and(|place| definition.action(place).is_some());
        let next = self.effect(&definition, position + 1).filter(|_| is_good);
        let state = match &next {
            Some(_) => State::Running(position + 1),
            None => State::Done(is_good && !has_next, step),
        };
        if let Some(touch) = self.touches.get_mut(name) {
            touch.state = state;
        }
        if next.is_none() {
            self.ask_again(name); // it may have changed what its command says
        }
        next
    }

    fn ask_again(&mut self, name: &str) {
        *self.asked.entry(name.into()).or_default() += 1;
    }

    pub fn images_dir(&self) -> &Path {
        self.images.dir()
    }

    /// Every image that can be chosen: the files first.
    pub fn image_names(&self) -> Vec<String> {
        let icons = ICONS.iter().map(|(name, _)| format!("{ICON}{name}"));
        self.images.names().into_iter().chain(icons).collect()
    }

    pub fn import_image(&self, path: &Path) -> io::Result<String> {
        self.images.import(path)
    }

    /// An image in a tile, to choose it. It moves if it has several frames.
    pub fn preview_image(&mut self, name: &str, step: i32) -> Image {
        match self.images.frames(name, None, (TILE_WIDTH, TILE_HEIGHT), theme().bright) {
            Some(frames) => frames[(step / 2) as usize % frames.len()].clone(),
            None => new_tile(Span::new(1, 1)),
        }
    }

    pub fn job(&self, name: &str) -> Option<Job> {
        let definition = self.find(name)?;
        let source = definition.source(&self.kit)?;
        let shell = source.command(&definition.args("source"))?;
        let asked = self.asked.get(name).copied().unwrap_or(0);
        Some(Job { name: name.into(), shell, every: definition.every(source.every()), asked })
    }

    pub fn render(&mut self, span: Span, step: i32, now: f64, definition: &Definition, pc: &Pc) -> Image {
        let name = definition.name.as_str();
        let result = self.results.get(name).map(|(_, reading)| reading);
        let moment = Moment { step, now, pc, result };
        let read = |source: &dyn Source| source.read(name, &definition.args("source"), &moment);
        // its plugin may no longer be there
        let mut reading = definition.source(&self.kit).map_or_else(Reading::missing, read);

        let touch = self.touches.get(name);
        let state = touch.map_or(State::Idle, |touch| touch.state);
        let since = touch.map_or(i32::MAX, |touch| step - touch.start);
        let is_held = self.held == Some(name);
        let (mut border, mut notice) = (None, None);
        match state {
            State::Asking if (0..CONFIRM_STEPS).contains(&since) => {
                (border, notice) = (Some(theme().yellow), Some(tr("Again to confirm")));
            }
            State::Done(true, end) if (0..DONE_STEPS).contains(&(step - end)) => {
                border = Some(theme().green);
            }
            State::Done(false, end) if (0..FAILED_STEPS).contains(&(step - end)) => {
                (border, notice) = (Some(theme().red), Some(tr("It did not work")));
                reading.is_error = true;
            }
            _ => {}
        }
        let is_active = is_held || matches!(state, State::Running(_));
        let pressed = definition.pressed().filter(|_| is_active);
        let image = pressed.or(reading.image.as_deref()).or(definition.image()).map(String::from);
        let mut tile = match image {
            Some(image) => {
                // its own image already looks pressed
                let pose = Pose { step, since, is_sunk: is_active && pressed.is_none() };
                view::draw_picture(&mut self.images, span, (definition, &reading), (&image, pose), notice)
            }
            None => {
                let is_touched = is_held || (0..TOUCHED_STEPS).contains(&since);
                border = border.or(is_touched.then_some(theme().bright));
                if let Some(notice) = notice {
                    reading.detail = notice.into();
                }
                view::draw_reading(span, definition, &reading)
            }
        };
        if let Some(color) = border {
            let (width, height) = (tile.width as i32, tile.height as i32);
            tile.outline(0, 0, width, height, BORDER, color);
        }
        tile
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{GREEN, RED};
    use crate::values::Values;

    /// The only tile is "one".
    fn custom(home: &Path, text: &str) -> Custom {
        let mut custom = Custom::new(home);
        custom.definitions = vec![Definition::new("one".into(), Values::parse(text), &custom.kit)];
        custom
    }

    fn draw(custom: &mut Custom, step: i32) -> Image {
        let one = custom.definitions[0].clone();
        custom.render(Span::new(1, 1), step, 0.0, &one, &Pc::new())
    }

    #[test]
    fn touching_a_button() {
        let mut custom = custom(Path::new("/x"), "source = button\ntap = theme nord\nconfirm = yes");
        let effect = Some(Effect::Theme("nord".into()));
        assert_eq!(custom.tap("one", 10, 0.0), None);
        assert_eq!(custom.tap("one", 10 + CONFIRM_STEPS, 0.0), None); // too late: it asks again
        assert_eq!(custom.tap("one", 12 + CONFIRM_STEPS, 0.0), effect);
        assert_eq!(custom.tap("one", 60, 0.0), None); // it is still running
        assert_eq!(custom.finish("one", true, 70), None);
        assert_eq!(custom.tap("one", 71, 0.0), None);
        assert_eq!(custom.tap("one", 72, 0.0), effect);
    }

    #[test]
    fn one_action_after_another() {
        let text = "source = button\ntap = music next\ntap2 = mic\ntap3 = lost";
        let mut custom = custom(Path::new("/x"), text);
        assert_eq!(custom.tap("one", 1, 0.0), Some(Effect::Media("next")));
        assert_eq!(custom.finish("one", true, 1), Some(Effect::Microphone));
        assert_eq!(custom.finish("one", true, 1), None); // that plugin is not there
        assert!(custom.touches["one"].state == State::Done(false, 1));
        // if one fails, the rest are not done
        custom.tap("one", 2, 0.0);
        assert_eq!(custom.finish("one", false, 2), None);
    }

    /// It has to be seen when it is under the finger, when it ends and when it fails.
    #[test]
    fn states_of_a_button() {
        let mut custom = custom(Path::new("/x"), "source = button\nimage = icon star\ntap = mic");
        let still = draw(&mut custom, 0);
        custom.held = Some("one");
        assert!(draw(&mut custom, 0) != still);
        custom.held = None;
        assert!(draw(&mut custom, 0) == still);
        custom.tap("one", 1, 0.0);
        assert!(draw(&mut custom, 2) != still);
        for (is_good, color, steps) in [(true, GREEN, DONE_STEPS), (false, RED, FAILED_STEPS)] {
            custom.tap("one", 3, 0.0);
            custom.finish("one", is_good, 3);
            assert_eq!(draw(&mut custom, 4).pixels[0], color);
            assert!(draw(&mut custom, 3 + steps) == still);
        }
    }

    #[test]
    fn frames_that_move() {
        let home = std::env::temp_dir().join(format!("jogakbo-frames-{}", std::process::id()));
        fs::create_dir_all(home.join("tiles/images")).unwrap();
        let mut sheet = Image::new(32, 16, RED);
        sheet.rect(16, 0, 16, 16, GREEN);
        fs::write(home.join("tiles/images/a.png"), sheet.png()).unwrap();
        let color = |custom: &mut Custom, step| draw(custom, step).row(80)[84];

        let text = "title =\nsource = button\nimage = a.png\nspeed = 5";
        let mut always = custom(&home, text);
        assert_eq!([0, 1, 2].map(|step| color(&mut always, step)), [RED, GREEN, RED]);
        let mut touched = custom(&home, &format!("{text}\nplay = touch"));
        assert_eq!([0, 1].map(|step| color(&mut touched, step)), [RED, RED]);
        touched.tap("one", 10, 0.0);
        assert_eq!([10, 11, 12, 13].map(|step| color(&mut touched, step)), [RED, GREEN, RED, RED]);
        // a script chooses the image and the frame
        let mut script = custom(&home, "source = script x");
        let output = r#"{"value":"on","image":"a.png","frame":1}"#;
        script.results.insert("one".into(), (SystemTime::now(), Reading::parse(output, &font::small())));
        assert_eq!(color(&mut script, 20), GREEN);
        fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn a_plugin_that_is_dropped_there() {
        let home = std::env::temp_dir().join(format!("jogakbo-plugin-{}", std::process::id()));
        fs::create_dir_all(home.join("plugins")).unwrap();
        fs::create_dir_all(home.join("tiles")).unwrap();
        fs::write(home.join("tiles/one.conf"), "source = city Seoul\n").unwrap();
        let mut custom = Custom::new(&home);
        assert!(custom.job("one").is_none());
        fs::write(home.join("plugins/city.conf"), "show = echo $city\nask = city\nevery = 900\n").unwrap();
        assert!(custom.reload() && !custom.reload());
        let job = custom.job("one").unwrap();
        assert_eq!((job.shell.line.as_str(), job.every), ("echo $city", 900));
        assert_eq!(job.shell.variables, [("city".to_string(), "Seoul".to_string())]);
        assert!(custom.drafts(true).len() == custom.drafts(false).len() + 3);

        // if it also does something, a new tile does it with the same options
        fs::write(home.join("plugins/city.conf"), "show = echo $city\nrun = go $city\nask = city\n").unwrap();
        assert!(custom.reload());
        let mut draft = custom.drafts(true).pop().unwrap();
        draft.values.set("source.city", "Busan");
        custom.save(&draft).unwrap();
        let Some(Effect::Start(Start::Run(shell))) = custom.tap(&draft.name, 0, 0.0) else { panic!() };
        assert_eq!(shell.variables[0].1, "Busan");
        assert!(draft.settings(&custom.kit, true).iter().all(|setting| setting.key != "tap.city"));
        fs::remove_dir_all(&home).unwrap();
    }
}
