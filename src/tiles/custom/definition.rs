//! A tile made by the person: a file in the folder "tiles", which can also be written by hand.
//!
//! ```text
//! title = Lamp
//! source = button         # what it shows, and after it, its first option: timer 25
//! source.OPTION = ...     # the rest of its options, by name
//! show = bar              # or number
//! color = green           # one of the theme, or #rrggbb
//! every = 60              # seconds between two times that a command runs
//! image = cat.png         # of the folder "images" of the tiles, or icon NAME
//! pressed = cat2.png      # while it is touched, and until what it does has ended
//! frames = 4x2            # if the image has several: columns x rows
//! speed = 2               # frames for each second, up to 5
//! play = touch            # or always
//! tap = open URL          # an action, and after it, its first option
//! tap.OPTION = ...
//! tap2 = music next       # and then, up to tap5
//! confirm = yes           # it has to be touched twice
//! ```
use super::kit::{Args, Kit, Source};
use super::setting::{Gallery, Setting};
use super::ICON;
use crate::graphics::{theme, Pixel};
use crate::lang::{fill, tr};
use crate::values::Values;

/// What it does when it is touched, one after another.
pub const TAPS: [&str; 5] = ["tap", "tap2", "tap3", "tap4", "tap5"];
/// Seconds: with less, a script would be running all the time.
const LEAST_EVERY: u64 = 5;
const MOST_EVERY: u64 = 86400;
const EVERY: [u64; 7] = [5, 10, 30, 60, 300, 900, 3600];
const MOST_FRAMES: usize = 64;
/// The dock takes five steps in each second.
const MOST_SPEED: i32 = 5;
const USUAL_SPEED: &str = "2";

/// Columns and rows of the frames of an image.
pub type Frames = (usize, usize);

#[derive(Clone, PartialEq, Debug)]
pub struct Definition {
    /// That of its file, without the extension.
    pub name: String,
    pub values: Values,
}

impl Definition {
    /// The options that were written after the name of a piece go to their place.
    pub fn new(name: String, mut values: Values, kit: &Kit) -> Definition {
        for place in std::iter::once("source").chain(TAPS) {
            let Some(text) = values.get(place).map(String::from) else { continue };
            let Some((id, rest)) = text.split_once(char::is_whitespace) else { continue };
            let settings = match place {
                "source" => kit.source(id).map(|source| source.settings()),
                _ => kit.action(id).map(|action| action.settings()),
            };
            if let Some(first) = settings.unwrap_or_default().into_iter().next() {
                values.set(&first.inside(place).key, rest.trim());
            }
            values.set(place, id);
        }
        Definition { name, values }
    }

    /// One that does not exist yet.
    pub fn draft(name: String, source: &dyn Source, kit: &Kit) -> Definition {
        let mut values = Values::default();
        values.set("source", source.id());
        // an image needs no name
        values.set("title", &if source.image().is_some() { String::new() } else { source.title() });
        values.set("color", "white");
        if let Some(image) = source.image() {
            values.set("image", &image);
        }
        if kit.action(source.id()).is_some() {
            values.set(TAPS[0], source.id());
        }
        Definition { name, values }
    }

    /// Something that can be missing: "no" is the same.
    fn some(&self, key: &str) -> Option<&str> {
        self.values.get(key).filter(|value| *value != "no")
    }

    /// That of its file if it does not say another one. It can be empty.
    pub fn title(&self) -> &str {
        match self.values.get("title") {
            None if !self.values.has("title") => &self.name,
            title => title.unwrap_or(""),
        }
    }

    pub fn source<'a>(&self, kit: &'a Kit) -> Option<&'a dyn Source> {
        kit.source(self.values.get("source")?)
    }

    pub fn args<'a>(&'a self, place: &'a str) -> Args<'a> {
        Args::new(&self.values, place)
    }

    /// The name of the action of one of TAPS.
    pub fn action(&self, place: &str) -> Option<&str> {
        self.some(place)
    }

    pub fn has_bar(&self) -> bool {
        self.values.get("show") != Some("number")
    }

    pub fn color(&self) -> Pixel {
        self.values.get("color").and_then(|name| theme().color(name)).unwrap_or(theme().bright)
    }

    pub fn every(&self, usual: u64) -> u64 {
        let every = self.values.get("every").and_then(|every| every.parse().ok());
        every.unwrap_or(usual).clamp(LEAST_EVERY, MOST_EVERY)
    }

    pub fn image(&self) -> Option<&str> {
        self.some("image")
    }

    pub fn pressed(&self) -> Option<&str> {
        self.some("pressed")
    }

    /// None: as many as it seems to have.
    pub fn frames(&self) -> Option<Frames> {
        parse_frames(self.values.get("frames")?)
    }

    pub fn speed(&self) -> i32 {
        let speed = self.values.get("speed").unwrap_or(USUAL_SPEED).parse().unwrap_or(1);
        speed.clamp(1, MOST_SPEED)
    }

    /// The frames only move when it is touched.
    pub fn moves_on_touch(&self) -> bool {
        self.values.get("play") == Some("touch")
    }

    pub fn asks_first(&self) -> bool {
        self.values.get("confirm") == Some("yes")
    }

    /// What can be changed in it now: some things only make sense with others.
    /// can_run: whether there is somebody to do what it asks for.
    pub fn settings(&self, kit: &Kit, can_run: bool) -> Vec<Setting> {
        let mut settings = vec![Setting::text("title", tr("Title"), "")];
        let Some(source) = self.source(kit) else { return settings };
        settings.extend(source.settings().into_iter().map(|setting| setting.inside("source")));
        if source.command(&self.args("source")).is_some() || source.needs_pc() {
            let values = EVERY.map(|seconds| (seconds.to_string(), duration(seconds))).into();
            settings.push(Setting::steps("every", tr("Every"), &source.every().to_string(), values));
        }
        if source.has_image() {
            settings.extend(self.image_settings());
        }
        if source.has_bar() && self.image().is_none() {
            let values = [("bar", tr("Number and bar")), ("number", tr("Number"))];
            settings.push(Setting::choice("show", tr("Show"), &values));
        }
        if can_run && !source.reacts() {
            settings.extend(self.tap_settings(kit));
        }
        settings.push(Setting::new("color", tr("Color"), "white", super::setting::Kind::Color));
        settings
    }

    fn image_settings(&self) -> Vec<Setting> {
        let mut settings = vec![Setting::pick("image", tr("Image"), Gallery::Images, tr("None"))];
        let Some(image) = self.image() else { return settings };
        if !image.starts_with(ICON) {
            let frames = std::iter::once(("auto".to_string(), tr("Automatic").to_string()));
            let frames = frames.chain((1..=32).map(|count| (count.to_string(), count.to_string())));
            settings.push(Setting::steps("frames", tr("Frames"), "auto", frames.collect()));
            let speeds = [("1", tr("Slow")), (USUAL_SPEED, tr("Normal")), ("5", tr("Fast"))];
            let speed = Setting::choice("speed", tr("Speed"), &speeds);
            settings.push(Setting { usual: USUAL_SPEED.into(), ..speed });
            let plays = [("always", tr("Always")), ("touch", tr("When touched"))];
            settings.push(Setting::choice("play", tr("It moves"), &plays));
        }
        settings.push(Setting::pick("pressed", tr("Pressed image"), Gallery::Images, tr("The same one")));
        settings
    }

    /// The actions that there are, and room for one more.
    fn tap_settings(&self, kit: &Kit) -> Vec<Setting> {
        let mut settings = vec![];
        for place in TAPS {
            let label = if place == TAPS[0] { tr("When touched") } else { tr("And then") };
            settings.push(Setting::pick(place, label, Gallery::Actions, tr("Nothing")));
            let Some(id) = self.action(place) else { break };
            if self.values.get("source") == Some(id) {
                continue; // they are the same options
            }
            let action = kit.action(id).map(|action| action.settings()).unwrap_or_default();
            settings.extend(action.into_iter().map(|setting| setting.inside(place)));
        }
        if self.action(TAPS[0]).is_some() {
            let values = [("no", tr("No")), ("yes", tr("Yes"))];
            settings.push(Setting::choice("confirm", tr("Ask first"), &values));
        }
        settings
    }
}

/// "4x2", or only "8".
fn parse_frames(text: &str) -> Option<Frames> {
    let (columns, rows) = text.split_once('x').unwrap_or((text, "1"));
    let side = |text: &str| text.trim().parse().ok().filter(|side| (1..=MOST_FRAMES).contains(side));
    Some((side(columns)?, side(rows)?))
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
    use std::path::Path;

    fn read(text: &str) -> (Definition, Kit) {
        let kit = Kit::new(Path::new("/nonexistent"));
        (Definition::new("one".into(), Values::parse(text), &kit), kit)
    }

    #[test]
    fn options_after_a_name() {
        let text = "source = script ./a.sh --x '#1'\ntap = open https://a.b/?c=1\ntap2 = music next";
        let (one, _) = read(text);
        assert_eq!(one.args("source").get("command"), "./a.sh --x '#1'");
        assert_eq!((one.action("tap"), one.args("tap").get("what")), (Some("open"), "https://a.b/?c=1"));
        assert_eq!(one.args("tap2").get("what"), "next");
        assert_eq!(one.title(), "one");
    }

    #[test]
    fn bad_values() {
        let (one, kit) = read("title =\nsource = rocket\nevery = 0\nspeed = 99\nframes = 0x2\ncolor = x");
        assert!(one.source(&kit).is_none() && one.title().is_empty());
        assert_eq!((one.every(60), one.speed(), one.frames()), (LEAST_EVERY, MOST_SPEED, None));
        assert_eq!((one.color(), parse_frames("8")), (theme().bright, Some((8, 1))));
        assert_eq!(one.settings(&kit, true).len(), 1);
    }

    #[test]
    fn settings_that_appear() {
        let keys = |text: &str, can_run| -> Vec<String> {
            let (one, kit) = read(text);
            one.settings(&kit, can_run).into_iter().map(|setting| setting.key).collect()
        };
        assert_eq!(keys("source = timer 5", true), ["title", "source.minutes", "show", "color"]);
        assert_eq!(keys("source = clock", false), ["title", "color"]);
        assert_eq!(keys("source = clock", true), ["title", "tap", "color"]);
        let button = keys("source = button\nimage = a.png\ntap = run x\ntap2 = mic", true);
        let expected = "title image frames speed play pressed tap tap.command tap2 tap3 confirm color";
        assert_eq!(button.join(" "), expected);
    }
}
