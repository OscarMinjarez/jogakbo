//! A piece made by the person, without touching the program: a file in the folder "plugins".
//!
//! ```text
//! title = Weather of a city
//! icon = globe
//! show = curl -s "wttr.in/$city?format=%t"   # what a tile shows, as a script
//! run = ./lamp.sh "$room"                    # or what is done when a tile is touched, or both
//! every = 900
//! ask = city                                 # what has to be chosen in each tile
//! city = City                                # how it is called on the screen
//! city.example = Seoul
//! city.usual = Madrid
//! city.options = Madrid, Seoul               # to choose instead of writing
//! ```
//! What is chosen arrives as variables with those names: $city, or %city% on Windows.
use super::actions::{Effect, Start};
use super::kit::{Action, Args, Moment, Shell, Source};
use super::reading::Reading;
use super::setting::{Kind, Setting};
use super::ICON;
use crate::values::Values;
use std::path::{Path, PathBuf};

/// Up to this many options are seen at once.
const MOST_IN_SIGHT: usize = 4;

#[derive(Clone)]
pub struct Plugin {
    name: String,
    values: Values,
    dir: PathBuf,
}

impl Plugin {
    pub fn new(name: &str, values: Values, dir: &Path) -> Plugin {
        Plugin { name: name.into(), values, dir: dir.into() }
    }

    pub fn is_source(&self) -> bool {
        self.values.get("show").is_some()
    }

    pub fn is_action(&self) -> bool {
        self.values.get("run").is_some()
    }

    fn name(&self) -> String {
        self.values.get("title").unwrap_or(&self.name).into()
    }

    fn picture(&self) -> String {
        let icon = self.values.get("icon").unwrap_or("rocket");
        if icon.contains('.') {
            icon.into()
        } else {
            format!("{ICON}{icon}")
        }
    }

    /// The names of what it asks.
    fn asks(&self) -> impl Iterator<Item = &str> {
        let names = self.values.get("ask").unwrap_or("").split([',', ' ']).map(str::trim);
        names.filter(|name| {
            let is_known = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
            name.starts_with(|letter: char| letter.is_ascii_alphabetic()) && name.chars().all(is_known)
        })
    }

    fn about(&self, name: &str, what: &str) -> &str {
        self.values.get(&format!("{name}.{what}")).unwrap_or("")
    }

    fn options(&self) -> Vec<Setting> {
        self.asks()
            .map(|name| {
                let label = self.values.get(name).unwrap_or(name);
                let options = self.about(name, "options").split(',').map(str::trim);
                let options: Vec<_> =
                    options.filter(|text| !text.is_empty()).map(|text| (text.into(), text.into())).collect();
                let kind = match options.len() {
                    0 => Kind::Text { example: self.about(name, "example").into(), is_required: true },
                    1..=MOST_IN_SIGHT => Kind::Choice(options),
                    _ => Kind::Steps(options),
                };
                Setting::new(name, label, self.usual(name), kind)
            })
            .collect()
    }

    fn usual(&self, name: &str) -> &str {
        match self.about(name, "usual") {
            "" => self.about(name, "options").split(',').next().unwrap_or("").trim(),
            usual => usual,
        }
    }

    fn shell(&self, line: &str, values: &Args) -> Shell {
        let value = |name| match values.get(name) {
            "" => self.usual(name),
            value => value,
        };
        let variables = self.asks().map(|name| (name.to_string(), value(name).to_string()));
        Shell { line: line.into(), variables: variables.collect(), dir: self.dir.clone() }
    }
}

impl Source for Plugin {
    fn id(&self) -> &str {
        &self.name
    }

    fn title(&self) -> String {
        self.name()
    }

    fn settings(&self) -> Vec<Setting> {
        self.options()
    }

    /// Until it says something, its icon.
    fn read(&self, _tile: &str, _values: &Args, moment: &Moment) -> Reading {
        let waiting = || Reading { image: Some(self.picture()), ..Reading::default() };
        moment.result.cloned().unwrap_or_else(waiting)
    }

    fn command(&self, values: &Args) -> Option<Shell> {
        self.values.get("show").map(|line| self.shell(line, values))
    }

    fn every(&self) -> u64 {
        self.values.get("every").and_then(|every| every.parse().ok()).unwrap_or(60)
    }

    fn has_bar(&self) -> bool {
        true
    }

    fn has_image(&self) -> bool {
        true
    }

    fn needs_options(&self) -> bool {
        self.asks().next().is_some()
    }

    fn needs_pc(&self) -> bool {
        true
    }
}

impl Action for Plugin {
    fn id(&self) -> &str {
        &self.name
    }

    fn title(&self) -> String {
        self.name()
    }

    fn icon(&self) -> String {
        self.picture()
    }

    fn settings(&self) -> Vec<Setting> {
        self.options()
    }

    fn effect(&self, values: &Args) -> Effect {
        Effect::Start(Start::Run(self.shell(self.values.get("run").unwrap_or(""), values)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Those of the folder "scripts" have to work as they are.
    #[test]
    fn examples() {
        let service = include_str!("../../../scripts/plugins/service.conf");
        let city = include_str!("../../../scripts/plugins/city.conf");
        for (text, is_action, asked) in [(service, true, 1), (city, false, 2)] {
            let plugin = Plugin::new("one", Values::parse(text), Path::new("/p"));
            assert!(plugin.is_source() && plugin.is_action() == is_action);
            assert_eq!(plugin.options().len(), asked);
        }
    }

    #[test]
    fn what_is_chosen_goes_as_variables() {
        let text = "title = Lamp\nrun = ./lamp.sh \"$room\" $mode\nask = room, mode, 2x, a-b\nroom = Room\n\
                    mode.options = on, off";
        let plugin = Plugin::new("lamp", Values::parse(text), Path::new("/p"));
        assert!(plugin.is_action() && !plugin.is_source());
        let settings = plugin.options();
        assert_eq!(settings.iter().map(|one| one.label.as_str()).collect::<Vec<_>>(), ["Room", "mode"]);
        assert!(matches!(&settings[1].kind, Kind::Choice(values) if values.len() == 2));

        let values = Values::parse("tap = lamp\ntap.room = $(reboot); \"x");
        let Effect::Start(Start::Run(shell)) = plugin.effect(&Args::new(&values, "tap")) else { panic!() };
        assert_eq!(shell.line, "./lamp.sh \"$room\" $mode");
        let expected = [("room", "$(reboot); \"x"), ("mode", "on")];
        assert!(shell.variables.iter().map(|(a, b)| (a.as_str(), b.as_str())).eq(expected));
    }
}
