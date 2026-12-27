//! The tiles made by the person, from the dock or by hand: a clock, a timer, the space of a disk,
//! whatever a script writes, or a button with an image that does something.
mod definition;
mod icons;
mod images;
mod timer;

pub use definition::{Action, Definition, Source, COLORS, MOST_SPEED, MUSIC};
pub use icons::ICONS;
pub use images::ICON;
pub use timer::Timers;

use super::pc::draw_bar;
use super::{draw_footer, modified, new_tile, Pc, LINE_HEIGHT};
use crate::graphics::{
    font, Font, Image, Pixel, Span, BACKGROUND, CLEAR, FOOTER_HEIGHT, GRAY, GREEN, RED, TEXT, TILE_HEIGHT,
    TILE_WIDTH, WHITE, YELLOW,
};
use crate::lang::{fill, tr};
use crate::platform::disk_space;
use images::Images;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{fs, io};

const MARGIN: usize = 9;
const BAR_HEIGHT: usize = 12;
/// The disk is not asked at each step.
const DISK_SECONDS: f64 = 10.0;
const GIGABYTE: f64 = 1e9;
/// The largest letters, compared with those of the font.
const MAX_SCALE: usize = 5;
/// The dock takes about five steps in each second.
const STEPS: i32 = 5;
/// To touch it again, if it asks to confirm.
const CONFIRM_STEPS: i32 = 5 * STEPS;
/// The border that says how it went.
const DONE_STEPS: i32 = STEPS;
const FAILED_STEPS: i32 = 4 * STEPS;
const TOUCHED_STEPS: i32 = 3;
const BORDER: i32 = 4;
/// How much an image sinks when it is pressed.
const SINK: usize = 4;

/// What a tile shows.
#[derive(Clone, PartialEq, Debug, Default)]
struct Reading {
    title: Option<String>,
    value: String,
    /// From 0 to 100.
    percent: Option<f64>,
    color: Option<Pixel>,
    /// Below, in small.
    detail: String,
    is_error: bool,
    /// Instead of the image of the tile, and which of its frames.
    image: Option<String>,
    frame: Option<usize>,
}

/// Something to do outside of the dock, because a tile was touched.
#[derive(Clone, PartialEq, Debug)]
pub struct Launch {
    pub name: String,
    pub action: Action,
}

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
    Running,
    /// Whether it went well, and since when.
    Done(bool, i32),
}

/// A script that has to be running, for whoever runs them.
#[derive(Clone, PartialEq, Debug)]
pub struct Job {
    pub name: String,
    pub command: String,
    pub every: u64,
    /// It grows when the tile is touched, to run it at once.
    pub asked: u32,
}

/// Free and total bytes, and when they were read. None if the folder does not exist.
type Disk = (f64, Option<(u64, u64)>);

pub struct Custom {
    dir: PathBuf,
    small: Font,
    medium: Font,
    large: Font,
    definitions: Vec<Definition>,
    /// What each script wrote, with the date of its file.
    results: HashMap<String, (SystemTime, Reading)>,
    disks: HashMap<String, Disk>,
    asked: HashMap<String, u32>,
    pub timers: Timers,
    images: Images,
    touches: HashMap<String, Touch>,
    /// The tile under the finger.
    pub held: Option<&'static str>,
}

/// File where the output of a script arrives.
pub fn result_file(name: &str) -> String {
    format!("{RESULT_PREFIX}{name}")
}
pub const RESULT_PREFIX: &str = ".tile-";

/// The names of the tiles of a folder.
pub fn names(dir: &Path) -> Vec<String> {
    definition::load_all(dir).into_iter().map(|definition| definition.name).collect()
}

impl Custom {
    pub fn new(dir: &Path) -> Custom {
        Custom {
            dir: dir.into(),
            small: font::small(),
            medium: font::medium(),
            large: font::large(),
            definitions: definition::load_all(dir),
            results: HashMap::new(),
            disks: HashMap::new(),
            asked: HashMap::new(),
            timers: Timers::default(),
            images: Images::new(dir),
            touches: HashMap::new(),
            held: None,
        }
    }

    pub fn definitions(&self) -> &[Definition] {
        &self.definitions
    }

    pub fn find(&self, name: &str) -> Option<&Definition> {
        self.definitions.iter().find(|definition| definition.name == name)
    }

    /// Reads the files of the tiles again. True if something changed.
    pub fn reload(&mut self) -> bool {
        let new = definition::load_all(&self.dir);
        let has_changed = new != self.definitions;
        self.definitions = new;
        has_changed
    }

    /// Reads what the scripts wrote.
    pub fn load(&mut self, run: &Path) {
        for definition in self.definitions.iter().filter(|one| matches!(one.source, Source::Script(_))) {
            let path = run.join(result_file(&definition.name));
            let Some(stamp) = modified(&path) else {
                self.results.remove(&definition.name);
                continue;
            };
            if self.results.get(&definition.name).is_none_or(|(old, _)| *old != stamp) {
                let output = fs::read(&path).unwrap_or_default();
                let reading = parse_output(&String::from_utf8_lossy(&output), &self.small);
                self.results.insert(definition.name.clone(), (stamp, reading));
            }
        }
    }

    /// A definition that does not exist yet.
    pub fn draft(&self, source: Source) -> Definition {
        let title = match source {
            Source::Clock => tr("Clock"),
            Source::Timer(_) => tr("Timer"),
            Source::Disk(_) => tr("Disk"),
            Source::Script(_) => tr("Your command"),
            Source::Button => tr("Button"),
        };
        let image = (source == Source::Button).then(|| format!("{ICON}{}", ICONS[0].0));
        let new = Definition::new(definition::free_name(&self.dir, source.kind()), title.into(), source);
        Definition { image, ..new }
    }

    pub fn save(&mut self, definition: &Definition) -> io::Result<()> {
        definition.save(&self.dir)?;
        self.timers.reset(&definition.name);
        self.reload();
        Ok(())
    }

    pub fn delete(&mut self, name: &str) -> io::Result<()> {
        definition::delete(&self.dir, name)?;
        self.timers.reset(name);
        self.reload();
        Ok(())
    }

    /// What has to be done outside, if something.
    pub fn tap(&mut self, name: &str, step: i32, now: f64) -> Option<Launch> {
        let definition = self.find(name)?.clone();
        let before = self.touches.get(name).map(|touch| (touch.state, touch.start));
        let is_asking = before.is_some_and(|(state, start)| {
            state == State::Asking && (0..CONFIRM_STEPS).contains(&(step - start))
        });
        let state = match (&definition.source, &definition.tap) {
            (Source::Timer(minutes), _) => {
                self.timers.tap(name, *minutes, now);
                State::Idle
            }
            (_, Action::None) => {
                self.ask_again(name);
                State::Idle
            }
            // the same thing is not done twice at once
            _ if before.is_some_and(|(state, _)| state == State::Running) => return None,
            _ if definition.confirm && !is_asking => State::Asking,
            _ => State::Running,
        };
        self.touches.insert(name.into(), Touch { start: step, state });
        (state == State::Running).then(|| Launch { name: name.into(), action: definition.tap })
    }

    /// What a tile did has ended, well or not.
    pub fn finish(&mut self, name: &str, is_good: bool, step: i32) {
        if let Some(touch) = self.touches.get_mut(name) {
            touch.state = State::Done(is_good, step);
        }
        self.ask_again(name); // it may have changed what its script says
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
    pub fn preview_image(&mut self, name: Option<&str>, step: i32) -> Image {
        let size = (TILE_WIDTH, TILE_HEIGHT);
        let frames = name.and_then(|name| self.images.frames(name, None, size, WHITE));
        match frames {
            Some(frames) => frames[(step / 2) as usize % frames.len()].clone(),
            None => new_tile(Span::new(1, 1)),
        }
    }

    pub fn job(&self, name: &str) -> Option<Job> {
        let definition = self.find(name)?;
        let Source::Script(command) = &definition.source else { return None };
        let asked = self.asked.get(name).copied().unwrap_or(0);
        let (name, command) = (name.to_string(), command.clone());
        (!command.is_empty()).then_some(Job { name, command, every: definition.every, asked })
    }

    pub fn render(&mut self, span: Span, step: i32, now: f64, definition: &Definition, pc: &Pc) -> Image {
        let mut reading = match &definition.source {
            Source::Button => Reading { value: definition.title.clone(), ..Reading::default() },
            Source::Clock => read_clock(now, pc),
            Source::Timer(minutes) => self.timers.read(&definition.name, *minutes, step, now),
            Source::Disk(folder) => self.read_disk(folder, now),
            Source::Script(command) if command.is_empty() => {
                Reading { value: ">_".into(), detail: tr("Whatever you want").into(), ..Reading::default() }
            }
            Source::Script(_) => match self.results.get(&definition.name) {
                Some((_, reading)) => reading.clone(),
                None => Reading { value: "--".into(), detail: tr("No data").into(), ..Reading::default() },
            },
        };
        let touch = self.touches.get(&definition.name);
        let state = touch.map_or(State::Idle, |touch| touch.state);
        let since = touch.map_or(i32::MAX, |touch| step - touch.start);
        let is_held = self.held == Some(definition.name.as_str());
        let mut border = None;
        match state {
            State::Asking if (0..CONFIRM_STEPS).contains(&since) => {
                border = Some(YELLOW);
                reading.detail = tr("Again to confirm").into();
            }
            State::Done(true, end) if (0..DONE_STEPS).contains(&(step - end)) => border = Some(GREEN),
            State::Done(false, end) if (0..FAILED_STEPS).contains(&(step - end)) => {
                border = Some(RED);
                (reading.detail, reading.is_error) = (tr("It did not work").into(), true);
            }
            _ => {}
        }
        let is_active = is_held || state == State::Running;
        let image = reading.image.clone().or(definition.image.clone());
        let pressed = definition.pressed.clone().filter(|_| is_active);
        let mut tile = match pressed.clone().or(image) {
            Some(image) => {
                // its own image already looks pressed
                let is_sunk = is_active && pressed.is_none();
                self.draw_picture(span, definition, &reading, &image, (step, since, is_sunk))
            }
            None => {
                let is_touched = is_held || (0..TOUCHED_STEPS).contains(&since);
                border = border.or(is_touched.then_some(WHITE));
                self.draw(span, definition, &reading)
            }
        };
        if let Some(color) = border {
            let (width, height) = (tile.width as i32, tile.height as i32);
            tile.frame(0, 0, width, height, BORDER, color);
        }
        tile
    }

    /// The image, and below it what there is to say. Without a text, only the image.
    /// since: steps from the last touch.
    fn draw_picture(
        &mut self,
        span: Span,
        definition: &Definition,
        reading: &Reading,
        image: &str,
        (step, since, is_sunk): (i32, i32, bool),
    ) -> Image {
        let is_script = matches!(definition.source, Source::Script(_));
        let title = reading.title.as_ref().unwrap_or(&definition.title);
        let has_notice = !reading.detail.is_empty() && !is_script;
        let text = match () {
            _ if has_notice || reading.is_error => &reading.detail,
            _ if is_script && !matches!(reading.value.as_str(), "--" | ">_") => &reading.value,
            _ => title,
        };
        let text = self.small.clean(text);
        let mut tile = new_tile(span);
        let height = if text.is_empty() { tile.height } else { tile.height - FOOTER_HEIGHT };
        let color = reading.color.unwrap_or(definition.color());
        let size = (tile.width, height);
        match self.images.frames(image, definition.frames, size, color) {
            Some(frames) => {
                let moved = if definition.on_touch { since } else { step };
                let frame = (moved.max(0) as i64 * definition.speed as i64 / STEPS as i64) as usize;
                // after a touch they are seen once
                let frame = if definition.on_touch && frame >= frames.len() { 0 } else { frame };
                let frame = &frames[reading.frame.unwrap_or(frame) % frames.len()];
                if is_sunk {
                    tile.paste(&darker(frame), SINK, SINK);
                } else {
                    tile.paste(frame, 0, 0);
                }
            }
            None => {
                let text = self.small.centered(tr("No image"), tile.width, height, GRAY, BACKGROUND);
                tile.paste(&text, 0, 0);
            }
        }
        if !text.is_empty() {
            draw_footer(&mut tile, &self.small, &text, if reading.is_error { RED } else { TEXT });
        }
        tile
    }

    fn read_disk(&mut self, folder: &str, now: f64) -> Reading {
        let is_recent = |disk: &&Disk| (0.0..DISK_SECONDS).contains(&(now - disk.0));
        let space = match self.disks.get(folder).filter(is_recent) {
            Some(disk) => disk.1,
            None => {
                let space = disk_space(folder).filter(|(_, total)| *total > 0);
                self.disks.insert(folder.into(), (now, space));
                space
            }
        };
        let Some((free, total)) = space.map(|(free, total)| (free as f64, total as f64)) else {
            return Reading { value: "--".into(), detail: tr("No data").into(), ..Reading::default() };
        };
        let gigabytes = |bytes: f64| format!("{:.0}", bytes / GIGABYTE);
        Reading {
            value: format!("{} GB", gigabytes(free)),
            percent: Some((total - free) / total * 100.0),
            detail: fill("free of {} GB", &[&gigabytes(total)]),
            ..Reading::default()
        }
    }

    fn draw(&self, span: Span, definition: &Definition, reading: &Reading) -> Image {
        let mut tile = new_tile(span);
        let width = tile.width - 2 * MARGIN;
        let title = self.small.clean(reading.title.as_ref().unwrap_or(&definition.title));
        let title = self.small.cut(&title, width);
        tile.paste(&self.small.line(&title, LINE_HEIGHT, TEXT, CLEAR), MARGIN, 8);

        let color = reading.color.unwrap_or(definition.color());
        let top = 8 + LINE_HEIGHT;
        let mut bottom = tile.height - FOOTER_HEIGHT;
        if definition.has_bar && !matches!(definition.source, Source::Clock) {
            bottom -= BAR_HEIGHT + 10;
            draw_bar(&mut tile, reading.percent, bottom, |_| color);
        }
        let color = if reading.value == "--" { GRAY } else { color };
        let value = self.big_text(&reading.value, width, bottom - top, color);
        let (x, y) = ((tile.width - value.width) / 2, top + (bottom - top - value.height) / 2);
        tile.paste(&value, x, y);
        draw_footer(&mut tile, &self.small, &reading.detail, if reading.is_error { RED } else { TEXT });
        tile
    }

    /// As big as it fits.
    fn big_text(&self, text: &str, width: usize, height: usize, color: Pixel) -> Image {
        let sizes = [(&self.large, 32), (&self.medium, 24), (&self.small, 16)].map(|(font, letter)| {
            let scale = (width / font.text_width(text).max(1)).min(height / letter).min(MAX_SCALE);
            (font, letter, scale)
        });
        let largest = sizes.into_iter().max_by_key(|(_, letter, scale)| letter * scale);
        match largest {
            Some((font, letter, scale)) if scale > 0 => font.line(text, letter, color, CLEAR).upscale(scale),
            _ => self.small.line(&self.small.cut(text, width), LINE_HEIGHT, color, CLEAR),
        }
    }
}

fn darker(image: &Image) -> Image {
    let pixels = image.pixels.iter().map(|pixel| {
        let channel = |shift: u32| ((pixel >> shift & 255) * 7 / 10) << shift;
        pixel & 0xff00_0000 | channel(16) | channel(8) | channel(0)
    });
    Image { pixels: pixels.collect(), ..*image }
}

fn read_clock(now: f64, pc: &Pc) -> Reading {
    let (weekday, minutes) = pc.clock(now);
    let days = [
        tr("Sunday"),
        tr("Monday"),
        tr("Tuesday"),
        tr("Wednesday"),
        tr("Thursday"),
        tr("Friday"),
        tr("Saturday"),
    ];
    let value = format!("{}:{:02}", minutes / 60, minutes % 60);
    Reading { value, detail: days[weekday as usize % 7].into(), ..Reading::default() }
}

/// What a script wrote: a value as it is, or JSON with more.
fn parse_output(output: &str, font: &Font) -> Reading {
    let clean = |text: &str| font.clean(text);
    let data = match serde_json::from_str::<Value>(output) {
        Ok(data) if data.is_object() => data,
        _ => {
            let mut lines = output.lines().map(clean).filter(|line| !line.is_empty());
            let Some(value) = lines.next() else {
                return Reading { value: "--".into(), detail: tr("No data").into(), ..Reading::default() };
            };
            return Reading { value, detail: lines.next().unwrap_or_default(), ..Reading::default() };
        }
    };
    let text = |name: &str| match &data[name] {
        Value::String(text) => Some(clean(text)),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    };
    let error = text("error");
    let color = text("color").and_then(|name| COLORS.iter().find(|(color, _)| *color == name));
    Reading {
        title: text("title"),
        value: text("value").filter(|value| !value.is_empty()).unwrap_or("--".into()),
        percent: data["bar"].as_f64().map(|percent| percent.clamp(0.0, 100.0)),
        color: color.map(|color| color.1),
        is_error: error.is_some(),
        detail: error.or(text("detail")).unwrap_or_default(),
        image: data["image"].as_str().map(String::from),
        frame: data["frame"].as_u64().map(|frame| frame as usize),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::GREEN;

    #[test]
    fn output_of_scripts() {
        let read = |output: &str| parse_output(output, &font::small());
        assert_eq!(
            (read("120G\nfree\n").value.as_str(), read("120G\nfree\n").detail.as_str()),
            ("120G", "free")
        );
        assert_eq!(read("7").value, "7");
        assert_eq!(read("").value, "--");
        let all = read(r#"{"title":"a","value":3,"bar":150,"color":"green","detail":"b"}"#);
        assert_eq!((all.value.as_str(), all.percent, all.color), ("3", Some(100.0), Some(GREEN)));
        let error = read(r#"{"error":"no network"}"#);
        assert!(error.is_error && error.detail == "no network" && error.value == "--");
        assert_eq!(read(r#"{"value":[1],"bar":"x","color":"pink"}"#).value, "--");
    }

    fn button(dir: &Path, tap: Action, confirm: bool) -> Custom {
        let mut custom = Custom::new(dir);
        let mut one = custom.draft(Source::Button);
        (one.name, one.tap, one.confirm) = ("one".into(), tap, confirm);
        custom.definitions = vec![one];
        custom
    }

    #[test]
    fn touching_a_button() {
        let run = Action::Run("x".into());
        let mut custom = button(Path::new("/nonexistent"), run.clone(), true);
        let launch = Some(Launch { name: "one".into(), action: run });
        assert_eq!(custom.tap("one", 10, 0.0), None);
        assert_eq!(custom.tap("one", 10 + CONFIRM_STEPS, 0.0), None); // too late: it asks again
        assert_eq!(custom.tap("one", 12 + CONFIRM_STEPS, 0.0), launch);
        assert_eq!(custom.tap("one", 60, 0.0), None); // it is still running
        custom.finish("one", true, 70);
        assert_eq!(custom.tap("one", 71, 0.0), None);
        assert_eq!(custom.tap("one", 72, 0.0), launch);
    }

    /// It has to be seen when it is under the finger, when it ends and when it fails.
    #[test]
    fn states_of_a_button() {
        let mut custom = button(Path::new("/nonexistent"), Action::Music("play"), false);
        let one = custom.definitions[0].clone();
        let draw = |custom: &mut Custom, step| custom.render(Span::new(1, 1), step, 0.0, &one, &Pc::new());
        let still = draw(&mut custom, 0);
        custom.held = Some("one");
        assert!(draw(&mut custom, 0) != still);
        custom.held = None;
        assert!(draw(&mut custom, 0) == still);
        custom.tap("one", 1, 0.0);
        assert!(draw(&mut custom, 2) != still);
        for (is_good, color, steps) in [(true, GREEN, DONE_STEPS), (false, RED, FAILED_STEPS)] {
            custom.finish("one", is_good, 3);
            assert_eq!(draw(&mut custom, 4).pixels[0], color);
            assert!(draw(&mut custom, 3 + steps) == still);
        }
    }

    #[test]
    fn frames_that_move() {
        let dir = std::env::temp_dir().join(format!("jogakbo-frames-{}", std::process::id()));
        fs::create_dir_all(dir.join("images")).unwrap();
        let mut sheet = Image::new(32, 16, RED);
        sheet.rect(16, 0, 16, 16, GREEN);
        fs::write(dir.join("images/a.png"), sheet.png()).unwrap();
        let mut custom = button(&dir, Action::None, false);
        let mut one = custom.definitions[0].clone();
        (one.image, one.speed) = (Some("a.png".into()), 5);
        let color = |custom: &mut Custom, one: &Definition, step| {
            custom.render(Span::new(1, 1), step, 0.0, one, &Pc::new()).row(80)[84]
        };
        assert_eq!([0, 1, 2].map(|step| color(&mut custom, &one, step)), [RED, GREEN, RED]);
        one.on_touch = true;
        assert_eq!([0, 1].map(|step| color(&mut custom, &one, step)), [RED, RED]);
        custom.tap("one", 10, 0.0);
        assert_eq!([10, 11, 12, 13].map(|step| color(&mut custom, &one, step)), [RED, GREEN, RED, RED]);
        // a script chooses the image and the frame
        one.source = Source::Script("x".into());
        let reading = parse_output(r#"{"value":"on","image":"a.png","frame":1}"#, &custom.small);
        custom.results.insert("one".into(), (SystemTime::now(), reading));
        assert_eq!(color(&mut custom, &one, 20), GREEN);
        fs::remove_dir_all(&dir).unwrap();
    }
}
