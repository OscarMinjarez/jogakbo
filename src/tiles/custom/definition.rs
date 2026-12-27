//! The file of a tile made by the person: "name = value" lines, which can also be written by hand.
//!
//! ```text
//! title = Disk
//! source = disk /      # clock, timer MINUTES, disk FOLDER, script COMMAND or button
//! show = bar           # or number
//! color = green
//! every = 60           # seconds between two runs of a script
//! image = cat.png      # of the folder "images", or icon NAME
//! pressed = cat2.png   # while it is touched, and while what it does has not finished
//! frames = 4x2         # if the image has several: columns x rows
//! speed = 2            # frames for each second, up to 5
//! play = touch         # or always
//! tap = open URL       # or a file or program; run COMMAND, music play, music next...
//! confirm = yes        # it has to be touched twice
//! ```
//! Comments only go in lines of their own: a command can have a # in it.
use super::images::Frames;
use crate::graphics::{Pixel, GREEN, ORANGE, RED, WHITE, YELLOW};
use std::path::{Path, PathBuf};
use std::{fs, io};

const EXTENSION: &str = "conf";
const MAX_NAME: usize = 32;
pub const COLORS: [(&str, Pixel); 5] =
    [("white", WHITE), ("green", GREEN), ("yellow", YELLOW), ("orange", ORANGE), ("red", RED)];
/// Seconds: with less, a script would be running all the time.
const LEAST_EVERY: u64 = 5;
const MOST_EVERY: u64 = 86400;
const USUAL_EVERY: u64 = 60;
const MOST_MINUTES: u32 = 999;
const MOST_FRAMES: usize = 64;
/// The dock takes five steps in each second.
pub const MOST_SPEED: i32 = 5;
const USUAL_SPEED: i32 = 2;
pub const MUSIC: [&str; 3] = ["play", "next", "previous"];

#[derive(Clone, PartialEq, Debug)]
pub enum Source {
    Clock,
    /// Minutes.
    Timer(u32),
    /// Any folder of the disk.
    Disk(String),
    /// What it writes is what the tile shows.
    Script(String),
    /// Only its image.
    Button,
}

/// What a tile does when it is touched.
#[derive(Clone, PartialEq, Debug)]
pub enum Action {
    None,
    /// A page, a file or a program.
    Open(String),
    Run(String),
    /// One of MUSIC.
    Music(&'static str),
}

impl Action {
    fn parse(text: &str) -> Action {
        let (kind, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        let rest = rest.trim();
        match kind {
            "open" => Action::Open(rest.into()),
            "run" => Action::Run(rest.into()),
            "music" => MUSIC.into_iter().find(|known| *known == rest).map_or(Action::None, Action::Music),
            _ => Action::None,
        }
    }

    fn to_text(&self) -> Option<String> {
        match self {
            Action::None => None,
            Action::Open(text) => Some(format!("open {text}")),
            Action::Run(text) => Some(format!("run {text}")),
            Action::Music(what) => Some(format!("music {what}")),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Definition {
    /// That of the file, without its extension.
    pub name: String,
    pub title: String,
    pub source: Source,
    pub has_bar: bool,
    /// Position in COLORS.
    pub color: usize,
    pub every: u64,
    /// A file, or "icon" and its name.
    pub image: Option<String>,
    pub pressed: Option<String>,
    /// None: as many as it seems to have.
    pub frames: Option<Frames>,
    pub speed: i32,
    /// The frames only move when it is touched.
    pub on_touch: bool,
    pub tap: Action,
    pub confirm: bool,
}

impl Source {
    fn parse(text: &str) -> Option<Source> {
        let (kind, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        let rest = rest.trim();
        match kind {
            "clock" => Some(Source::Clock),
            "button" => Some(Source::Button),
            "timer" => {
                let minutes = rest.parse().ok().filter(|minutes| (1..=MOST_MINUTES).contains(minutes));
                minutes.map(Source::Timer)
            }
            "disk" => Some(Source::Disk(rest.into())),
            "script" => Some(Source::Script(rest.into())),
            _ => None,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Source::Clock => "clock",
            Source::Timer(_) => "timer",
            Source::Disk(_) => "disk",
            Source::Script(_) => "script",
            Source::Button => "button",
        }
    }

    fn to_text(&self) -> String {
        match self {
            Source::Clock | Source::Button => self.kind().into(),
            Source::Timer(minutes) => format!("{} {minutes}", self.kind()),
            Source::Disk(text) | Source::Script(text) => format!("{} {text}", self.kind()),
        }
    }
}

impl Definition {
    pub fn new(name: String, title: String, source: Source) -> Definition {
        let has_bar = matches!(source, Source::Disk(_) | Source::Timer(_));
        Definition {
            name,
            title,
            source,
            has_bar,
            color: 0,
            every: USUAL_EVERY,
            image: None,
            pressed: None,
            frames: None,
            speed: USUAL_SPEED,
            on_touch: false,
            tap: Action::None,
            confirm: false,
        }
    }

    /// None if it does not say what to show.
    fn parse(name: &str, text: &str) -> Option<Definition> {
        let value = |name: &str| {
            text.lines()
                .filter_map(split_line)
                .filter(|(other, _)| *other == name)
                .map(|pair| pair.1)
                .next_back()
        };
        let source = Source::parse(value("source")?)?;
        let mut new = Definition::new(name.into(), value("title").unwrap_or(name).into(), source);
        if let Some(show) = value("show") {
            new.has_bar = show == "bar";
        }
        new.color = COLORS.iter().position(|(color, _)| Some(*color) == value("color")).unwrap_or(new.color);
        if let Some(every) = value("every").and_then(|every| every.parse::<u64>().ok()) {
            new.every = every.clamp(LEAST_EVERY, MOST_EVERY);
        }
        let image = |name: &str| value(name).filter(|value| !matches!(*value, "" | "no")).map(String::from);
        (new.image, new.pressed) = (image("image"), image("pressed"));
        new.frames = value("frames").and_then(parse_frames);
        if let Some(speed) = value("speed").and_then(|speed| speed.parse::<i32>().ok()) {
            new.speed = speed.clamp(1, MOST_SPEED);
        }
        new.on_touch = value("play") == Some("touch");
        new.tap = value("tap").map_or(Action::None, Action::parse);
        new.confirm = value("confirm") == Some("yes");
        Some(new)
    }

    pub fn color(&self) -> Pixel {
        COLORS[self.color].1
    }

    /// Writes its file. If it already exists, its comments stay.
    pub fn save(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let path = path(dir, &self.name);
        let text = self.write_over(&fs::read_to_string(&path).unwrap_or_default());
        let new = path.with_extension("new");
        fs::write(&new, text)?;
        fs::rename(new, path)
    }

    fn write_over(&self, text: &str) -> String {
        let is_script = matches!(self.source, Source::Script(_));
        let yes = |is_so: bool, text: &str| is_so.then(|| text.to_string());
        // without a value, the line is only written if there was one
        let values = [
            ("title", Some(self.title.clone())),
            ("source", Some(self.source.to_text())),
            ("show", Some(if self.has_bar { "bar" } else { "number" }.into())),
            ("color", Some(COLORS[self.color].0.into())),
            ("every", is_script.then(|| self.every.to_string())),
            ("image", self.image.clone()),
            ("pressed", self.pressed.clone()),
            ("frames", self.frames.map(|(columns, rows)| format!("{columns}x{rows}"))),
            ("speed", (self.speed != USUAL_SPEED).then(|| self.speed.to_string())),
            ("play", yes(self.on_touch, "touch")),
            ("tap", self.tap.to_text()),
            ("confirm", yes(self.confirm, "yes")),
        ];
        let mut lines: Vec<String> = text.lines().map(String::from).collect();
        for (name, value) in values {
            let old = lines.iter().rposition(|line| split_line(line).is_some_and(|(other, _)| other == name));
            let line = format!("{name} = {}", value.as_deref().unwrap_or(absent(name)));
            match old {
                Some(i) => lines[i] = line,
                None if value.is_some() => lines.push(line),
                None => {}
            }
        }
        lines.join("\n") + "\n"
    }
}

/// What is written over a line that no longer has a value.
fn absent(name: &str) -> &'static str {
    match name {
        "speed" => "2",
        "every" => "60",
        "play" => "always",
        "frames" => "auto",
        _ => "no",
    }
}

/// "4x2", or only "8".
fn parse_frames(text: &str) -> Option<Frames> {
    let (columns, rows) = text.split_once('x').unwrap_or((text, "1"));
    let side = |text: &str| text.trim().parse().ok().filter(|side| (1..=MOST_FRAMES).contains(side));
    Some((side(columns)?, side(rows)?))
}

fn split_line(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line.split_once('=').filter(|_| !line.trim_start().starts_with('#'))?;
    Some((name.trim(), value.trim()))
}

fn path(dir: &Path, name: &str) -> PathBuf {
    dir.join(name).with_extension(EXTENSION)
}

/// Every tile of a folder, by name.
pub fn load_all(dir: &Path) -> Vec<Definition> {
    let paths = fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path());
    let mut all: Vec<Definition> = paths
        .filter(|path| path.extension().is_some_and(|extension| extension == EXTENSION))
        .filter_map(|path| {
            let name = path.file_stem()?.to_str().filter(|name| is_valid(name))?;
            Definition::parse(name, &fs::read_to_string(&path).ok()?)
        })
        .collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

pub fn delete(dir: &Path, name: &str) -> io::Result<()> {
    fs::remove_file(path(dir, name))
}

/// "clock", or "clock-2" if there is one already.
pub fn free_name(dir: &Path, kind: &str) -> String {
    let names = std::iter::once(kind.to_string()).chain((2..).map(|i| format!("{kind}-{i}")));
    names.into_iter().find(|name| !path(dir, name).exists()).unwrap_or_default()
}

/// It is also a name in jogakbo.conf, where capital letters do not count.
fn is_valid(name: &str) -> bool {
    let is_known = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_';
    (1..=MAX_NAME).contains(&name.len()) && name.chars().all(is_known)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back() {
        let sources = [
            Source::Clock,
            Source::Timer(25),
            Source::Disk("/home/Ana B".into()),
            Source::Script("./a.sh --tag '#1' x=2".into()),
        ];
        for source in sources {
            let mut one = Definition::new("one".into(), "My tile".into(), source);
            one.color = 3;
            one.every = 300;
            let read = Definition::parse("one", &one.write_over("")).unwrap();
            if !matches!(one.source, Source::Script(_)) {
                one.every = USUAL_EVERY; // it only matters for a script
            }
            assert_eq!(read, one);
        }
    }

    #[test]
    fn buttons() {
        let mut one = Definition::new("one".into(), String::new(), Source::Button);
        one.image = Some("icon star".into());
        one.pressed = Some("a b.png".into());
        (one.frames, one.speed, one.on_touch, one.confirm) = (Some((4, 2)), 5, true, true);
        for tap in [
            Action::Open("https://example.com/?a=1#b".into()),
            Action::Run("x --y=1".into()),
            Action::Music("next"),
        ] {
            one.tap = tap;
            assert_eq!(Definition::parse("one", &one.write_over("")).unwrap(), one);
        }
        // what is taken away is also taken away from the file
        let text = one.write_over("");
        let empty = Definition::new("one".into(), String::new(), Source::Button);
        assert_eq!(Definition::parse("one", &empty.write_over(&text)).unwrap(), empty);
        assert_eq!(empty.write_over("").lines().count(), 4);
        assert_eq!(
            (parse_frames("8"), parse_frames("0x1"), parse_frames("auto")),
            (Some((8, 1)), None, None)
        );
        assert_eq!(Action::parse("music louder"), Action::None);
    }

    #[test]
    fn bad_values() {
        for text in
            ["", "title = a", "source = rocket", "source = timer", "source = timer 0", "#source = clock"]
        {
            assert_eq!(Definition::parse("a", text), None, "{text}");
        }
        let read = Definition::parse("a", "source = script x\nevery = 0\ncolor = pink").unwrap();
        assert_eq!((read.every, read.color, read.title.as_str()), (LEAST_EVERY, 0, "a"));
        assert!(is_valid("disk-2") && !is_valid("") && !is_valid("../x") && !is_valid("Disk"));
    }

    #[test]
    fn saving_keeps_the_comments() {
        let one = Definition::new("a".into(), "New".into(), Source::Clock);
        let text = one.write_over("# mine\ntitle = Old\nother = 1\nsource = disk /\n");
        assert!(text.starts_with("# mine\ntitle = New\nother = 1\nsource = clock\n"), "{text}");
    }
}
