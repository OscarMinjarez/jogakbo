//! The pieces that tiles are made of: sources, which say what a tile shows, and actions, which are
//! what it does when it is touched. Each one is a type that implements a trait, and it only has to
//! be in one of the lists of here: its options, its file and its place in the menus come from what
//! it declares. The plugins of the person are more pieces.
use super::actions::{self, Effect};
use super::plugin::Plugin;
use super::reading::Reading;
use super::setting::Setting;
use super::sources;
use crate::graphics::theme::Themes;
use crate::tiles::Pc;
use crate::values::{Folder, Values};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// What a tile shows.
pub trait Source {
    /// Its name in the files.
    fn id(&self) -> &str;
    fn title(&self) -> String;
    /// The first one can also be written after its name: "source = timer 25".
    fn settings(&self) -> Vec<Setting> {
        vec![]
    }
    fn read(&self, tile: &str, values: &Args, moment: &Moment) -> Reading;

    /// The command that gives the reading, if it is one.
    fn command(&self, _values: &Args) -> Option<Shell> {
        None
    }
    /// Usual seconds between two times that it runs.
    fn every(&self) -> u64 {
        60
    }
    /// It has its own reaction to a touch.
    fn tap(&self, _tile: &str, _values: &Args, _now: f64) {}
    fn reacts(&self) -> bool {
        false
    }
    /// The tile was changed or deleted.
    fn forget(&self, _tile: &str) {}
    /// Whether it says how full something is.
    fn has_bar(&self) -> bool {
        false
    }
    /// Whether it can be seen as an image.
    fn has_image(&self) -> bool {
        false
    }
    /// The image of a new tile.
    fn image(&self) -> Option<String> {
        None
    }
    /// It does nothing useful until its options are chosen.
    fn needs_options(&self) -> bool {
        false
    }
    /// It only makes sense where there is somebody to run things.
    fn needs_pc(&self) -> bool {
        false
    }
}

/// What happens when a tile is touched.
pub trait Action {
    fn id(&self) -> &str;
    fn title(&self) -> String;
    /// One of the images: "icon star".
    fn icon(&self) -> String;
    fn settings(&self) -> Vec<Setting> {
        vec![]
    }
    fn effect(&self, values: &Args) -> Effect;
}

/// The values of a piece, by the names of its settings.
pub struct Args<'a> {
    values: &'a Values,
    /// Where the piece is: "source" or "tap".
    place: &'a str,
}

impl<'a> Args<'a> {
    pub fn new(values: &'a Values, place: &'a str) -> Args<'a> {
        Args { values, place }
    }

    /// Empty if it is missing. A plugin can be both what a tile shows and what it does: then its
    /// options are only chosen once.
    pub fn get(&self, key: &str) -> &'a str {
        let value = |place: &str| self.values.get(&format!("{place}.{key}"));
        let is_shared = self.values.get(self.place) == self.values.get("source");
        value(self.place).or_else(|| value("source").filter(|_| is_shared)).unwrap_or("")
    }
}

/// What a source can know to say something.
pub struct Moment<'a> {
    pub step: i32,
    pub now: f64,
    pub pc: &'a Pc,
    /// What its command wrote.
    pub result: Option<&'a Reading>,
}

/// Something for the shell of the system. The values of a plugin go as variables, and never inside
/// of the line: whatever they have, they cannot be taken for a command.
#[derive(Clone, PartialEq, Debug)]
pub struct Shell {
    pub line: String,
    pub variables: Vec<(String, String)>,
    /// Where it starts.
    pub dir: PathBuf,
}

pub struct Kit {
    sources: Vec<Rc<dyn Source>>,
    actions: Vec<Rc<dyn Action>>,
    pub themes: Rc<Themes>,
    plugins: Folder,
    plugin_files: Vec<(String, Values)>,
}

impl Kit {
    /// home: the folder with the files of the person.
    pub fn new(home: &Path) -> Kit {
        let kit = Kit {
            sources: sources::all(&home.join("tiles")),
            actions: actions::all(&home.join("tiles")),
            themes: Rc::new(Themes::new(home)),
            plugins: Folder::new(home.join("plugins")),
            plugin_files: vec![],
        };
        kit.updated().unwrap_or(kit)
    }

    /// Another one if the plugins changed. The rest of the pieces are the same, with their state.
    pub fn updated(&self) -> Option<Kit> {
        let files = self.plugins.load_all();
        if files == self.plugin_files {
            return None;
        }
        let is_own = |id: &str| !self.plugin_files.iter().any(|(name, _)| name == id);
        let mut new = Kit {
            sources: self.sources.iter().filter(|source| is_own(source.id())).cloned().collect(),
            actions: self.actions.iter().filter(|action| is_own(action.id())).cloned().collect(),
            themes: self.themes.clone(),
            plugins: self.plugins.clone(),
            plugin_files: vec![],
        };
        for (name, values) in &files {
            if new.source(name).is_some() || new.action(name).is_some() {
                continue; // that name is already one of ours
            }
            let plugin = Plugin::new(name, values.clone(), self.plugins.path());
            if plugin.is_source() {
                new.sources.push(Rc::new(plugin.clone()));
            }
            if plugin.is_action() {
                new.actions.push(Rc::new(plugin));
            }
        }
        new.plugin_files = files;
        Some(new)
    }

    pub fn sources(&self) -> &[Rc<dyn Source>] {
        &self.sources
    }

    pub fn actions(&self) -> &[Rc<dyn Action>] {
        &self.actions
    }

    pub fn source(&self, id: &str) -> Option<&dyn Source> {
        self.sources.iter().find(|source| source.id() == id).map(Rc::as_ref)
    }

    pub fn action(&self, id: &str) -> Option<&dyn Action> {
        self.actions.iter().find(|action| action.id() == id).map(Rc::as_ref)
    }

    pub fn plugins_dir(&self) -> &Path {
        self.plugins.path()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_piece_has_its_own_name() {
        let kit = Kit::new(Path::new("/nonexistent"));
        let sources: HashSet<_> = kit.sources.iter().map(|source| source.id()).collect();
        let actions: HashSet<_> = kit.actions.iter().map(|action| action.id()).collect();
        assert_eq!((sources.len(), actions.len()), (kit.sources.len(), kit.actions.len()));
        for action in &kit.actions {
            let icon = action.icon();
            let icon = icon.strip_prefix(crate::tiles::custom::ICON).unwrap();
            assert!(crate::tiles::custom::ICONS.iter().any(|(name, _)| *name == icon), "{icon}");
        }
    }
}
