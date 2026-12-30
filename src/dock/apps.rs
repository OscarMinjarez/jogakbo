//! The full screen that opens from the tile of the PC: the programs that use the most memory or CPU,
//! as in a task manager. The PC only looks for them while it is open.
use super::canvas::Rect;
use super::menu::{draw_button, draw_cross, fill, Fonts, BUTTON, HINT_HEIGHT, MARGIN, TOP};
use super::Dock;
use crate::graphics::{font, theme, Grid, Image, Pixel, CLEAR};
use crate::input::{Command, Input, Key};
use crate::lang::{fill as fill_text, tr};
use crate::tiles::pc::Usage;
use crate::tiles::{load_json, modified, seconds};
use std::path::Path;
use std::time::SystemTime;

const ASK_SECONDS: f64 = 2.0;
/// Without news for this long, what is known is no longer true.
const EXPIRE_SECONDS: f64 = 10.0;
/// A PC that sends its usage but not this, after so long, has an older version.
const ANSWER_SECONDS: f64 = 8.0;
const ROW_HEIGHT: usize = 38;
const ROW_STEP: usize = ROW_HEIGHT + 4;
const MAX_WIDTH: usize = 960;
const PADDING: usize = 12;
const MB_PER_GB: f64 = 1024.0;

struct App {
    name: String,
    /// How many processes it has.
    count: u64,
    memory: f64,
    cpu: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Order {
    Memory,
    Cpu,
}

impl Order {
    fn value(self, app: &App) -> f64 {
        match self {
            Order::Memory => app.memory,
            Order::Cpu => app.cpu,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Target {
    Close,
    Order(Order),
    TaskManager,
}

/// What a touch or a key wants.
#[derive(PartialEq, Debug)]
enum Outcome {
    Close,
    TaskManager,
}

pub struct AppsView {
    opened_at: f64,
    asked_at: Option<f64>,
    stamp: Option<SystemTime>,
    received: f64,
    apps: Vec<App>,
    order: Order,
    pressed: Option<Target>,
}

impl AppsView {
    fn new(now: f64) -> AppsView {
        AppsView {
            opened_at: now,
            asked_at: None,
            stamp: None,
            received: 0.0,
            apps: vec![],
            order: Order::Memory,
            pressed: None,
        }
    }

    fn load(&mut self, run: &Path) {
        let path = run.join(".apps");
        let stamp = modified(&path);
        if stamp == self.stamp {
            return;
        }
        self.stamp = stamp;
        self.received = stamp.map_or(0.0, seconds);
        let data = load_json(&path).unwrap_or_default();
        let read = |app: &serde_json::Value| {
            Some(App {
                name: app["name"].as_str()?.into(),
                count: app["count"].as_u64()?,
                memory: app["mb"].as_f64()?,
                cpu: app["cpu"].as_f64()?,
            })
        };
        self.apps = data["apps"].as_array().map_or(vec![], |apps| apps.iter().filter_map(read).collect());
        self.sort();
    }

    fn sort(&mut self) {
        let order = self.order;
        self.apps
            .sort_by(|a, b| order.value(b).total_cmp(&order.value(a)).then(b.memory.total_cmp(&a.memory)));
    }

    fn set_order(&mut self, order: Order) {
        self.order = order;
        self.sort();
    }

    /// Whether the PC has to be asked again.
    fn must_ask(&mut self, now: f64) -> bool {
        // the clock may have been changed
        let is_soon = self.asked_at.is_some_and(|at| (0.0..ASK_SECONDS).contains(&(now - at)));
        if !is_soon {
            self.asked_at = Some(now);
        }
        !is_soon
    }

    fn input(&mut self, input: Input, grid: &Grid) -> Option<Outcome> {
        match input {
            Input::Press(x, y) => self.pressed = target_at((x, y), grid),
            Input::Release(x, y) => {
                // only if the finger is still where it was pressed
                let target = self.pressed.take().filter(|pressed| target_at((x, y), grid) == Some(*pressed));
                match target? {
                    Target::Close => return Some(Outcome::Close),
                    Target::TaskManager => return Some(Outcome::TaskManager),
                    Target::Order(order) => self.set_order(order),
                }
            }
            Input::Key(Key::Escape) | Input::Char('q' | 'Q') => return Some(Outcome::Close),
            Input::Key(Key::Enter) => return Some(Outcome::TaskManager),
            Input::Key(Key::Less) => self.set_order(Order::Memory),
            Input::Key(Key::More) => self.set_order(Order::Cpu),
            _ => {}
        }
        None
    }

    /// usage: that of the whole PC. None if it is not connected.
    fn draw(&self, grid: &Grid, usage: Option<&Usage>, now: f64, has_keys: bool) -> Image {
        let fonts = Fonts { small: font::small(), medium: font::medium() };
        let mut image = Image::new(grid.width, grid.height, theme().page);
        let parts = Parts::new(grid);

        let title = usage.map_or(tr("PC offline").to_string(), |usage| {
            let values = [format!("{:.1}", usage.used), format!("{:.0}", usage.total)];
            let memory = fill_text("{} of {} GB", &[&values[0], &values[1]]);
            format!("RAM {memory}   CPU {:.0}%", usage.cpu)
        });
        let left = parts.header.x - PADDING.min(parts.header.x);
        let place = Rect { x: left, y: MARGIN, width: parts.close.x.saturating_sub(left), height: BUTTON };
        fonts.left(&mut image, &place, &title, theme().bright);

        for (target, rect) in parts.targets() {
            let is_pressed = self.pressed == Some(target);
            match target {
                Target::Close => draw_cross(&mut image, rect.x, rect.y, rect.width),
                Target::TaskManager => draw_button(
                    &mut image,
                    &fonts,
                    &rect,
                    tr("Open the task manager"),
                    theme().bright,
                    is_pressed,
                ),
                Target::Order(order) => {
                    let name = if order == Order::Memory { "RAM" } else { "CPU" };
                    let is_current = order == self.order;
                    let color = if is_current { theme().accent } else { theme().gray };
                    draw_button(&mut image, &fonts, &rect, name, color, is_pressed);
                    if is_current {
                        let bottom = (rect.y + rect.height) as i32;
                        image.pill(rect.x as i32 + 8, bottom - 5, rect.width as i32 - 16, 3, color);
                    }
                }
            }
        }

        let is_known = !self.apps.is_empty() && now - self.received < EXPIRE_SECONDS;
        if is_known {
            let name = Rect { width: parts.memory.x - parts.header.x, ..parts.header };
            fonts.left(&mut image, &name, tr("Programs"), theme().gray);
            let most = self.apps.iter().map(|app| self.order.value(app)).fold(0.0, f64::max);
            for (line, app) in self.apps.iter().take(parts.rows).enumerate() {
                let y = parts.header.y + parts.header.height + 6 + line * ROW_STEP;
                self.draw_app(&mut image, &fonts, &parts, y, app, most);
            }
        } else {
            let text = match usage {
                None => tr("PC offline"),
                Some(_) if now - self.opened_at < ANSWER_SECONDS => tr("Asking the PC.."),
                Some(_) => tr("Update Jogakbo on the PC to see this"),
            };
            let middle = Rect { x: MARGIN, y: grid.height / 2, width: grid.width - 2 * MARGIN, height: 40 };
            fonts.center(&mut image, &middle, text, theme().gray);
        }
        if has_keys && parts.has_hint {
            let hint =
                fonts.small.cut(tr("Left and right: order   Enter: task manager   Esc: back"), grid.width);
            let line = fonts.small.centered(&hint, grid.width, HINT_HEIGHT, theme().gray, theme().page);
            image.paste(&line, 0, grid.height - HINT_HEIGHT);
        }
        image
    }

    /// Behind its name, a bar compares it with the first one.
    fn draw_app(&self, image: &mut Image, fonts: &Fonts, parts: &Parts, y: usize, app: &App, most: f64) {
        let row = Rect { y, height: ROW_HEIGHT, ..parts.header };
        fill(image, &row, theme().background);
        let part = if most > 0.0 { self.order.value(app) / most } else { 0.0 };
        let bar = Rect { width: (row.width as f64 * part) as usize, ..row };
        if bar.width >= ROW_HEIGHT / 2 {
            fill(image, &bar, theme().ground);
        }

        let mut name = fonts.medium.clean(&app.name);
        if app.count > 1 {
            name += &format!(" ({})", app.count);
        }
        fonts.left(image, &Rect { width: parts.memory.x - row.x, ..row }, &name, theme().bright);
        let memory = if app.memory < MB_PER_GB {
            format!("{:.0} MB", app.memory)
        } else {
            format!("{:.1} GB", app.memory / MB_PER_GB)
        };
        let cpu = if app.cpu < 10.0 { format!("{:.1}%", app.cpu) } else { format!("{:.0}%", app.cpu) };
        for (order, column, text) in [(Order::Memory, parts.memory, memory), (Order::Cpu, parts.cpu, cpu)] {
            let color = if order == self.order { theme().bright } else { theme().text };
            draw_right(image, fonts, &Rect { y, height: ROW_HEIGHT, ..column }, &text, color);
        }
    }
}

/// Against the right side, with the largest letters that fit.
fn draw_right(image: &mut Image, fonts: &Fonts, rect: &Rect, text: &str, color: Pixel) {
    let space = if rect.width > 8 * PADDING { PADDING } else { 2 };
    let width = rect.width.saturating_sub(space);
    let font = if fonts.medium.text_width(text) <= width { &fonts.medium } else { &fonts.small };
    let line = font.line(&font.cut(text, width), rect.height, color, CLEAR);
    image.paste(&line, rect.x + width.saturating_sub(line.width), rect.y);
}

/// Where each thing is.
struct Parts {
    close: Rect,
    /// From side to side of the list, with the names of the columns.
    header: Rect,
    memory: Rect,
    cpu: Rect,
    task_manager: Rect,
    /// Programs that fit.
    rows: usize,
    /// Whether there is room for what the keys do.
    has_hint: bool,
}

impl Parts {
    fn new(grid: &Grid) -> Parts {
        let width = grid.width.saturating_sub(2 * MARGIN).min(MAX_WIDTH);
        let left = (grid.width - width) / 2;
        let header = Rect { x: left, y: TOP, width, height: BUTTON };
        let (memory, cpu) = ((width * 7 / 20).min(130), (width / 4).min(110));
        let has_hint = grid.height >= 400;
        let bottom = grid.height - if has_hint { HINT_HEIGHT + 4 } else { 8 };
        let task_manager = Rect { x: left, y: bottom - BUTTON, width, height: BUTTON };
        let space = (task_manager.y - 4).saturating_sub(TOP + BUTTON + 6);
        Parts {
            close: Rect {
                x: grid.width.saturating_sub(MARGIN + BUTTON),
                y: MARGIN,
                width: BUTTON,
                height: BUTTON,
            },
            header,
            memory: Rect { x: left + width - cpu - memory, width: memory, ..header },
            cpu: Rect { x: left + width - cpu, width: cpu, ..header },
            task_manager,
            rows: (space + ROW_STEP - ROW_HEIGHT) / ROW_STEP,
            has_hint,
        }
    }

    fn targets(&self) -> [(Target, Rect); 4] {
        let column = |rect: Rect| Rect { x: rect.x + 4, width: rect.width - 4, ..rect };
        [
            (Target::Close, self.close),
            (Target::Order(Order::Memory), column(self.memory)),
            (Target::Order(Order::Cpu), column(self.cpu)),
            (Target::TaskManager, self.task_manager),
        ]
    }
}

fn target_at((x, y): (i32, i32), grid: &Grid) -> Option<Target> {
    let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
    let is_inside = |rect: &Rect| {
        (rect.x..rect.x + rect.width).contains(&x) && (rect.y..rect.y + rect.height).contains(&y)
    };
    Parts::new(grid).targets().into_iter().find(|(_, rect)| is_inside(rect)).map(|(target, _)| target)
}

impl Dock {
    pub(super) fn open_apps(&mut self, now: f64) {
        self.apps = Some(AppsView::new(now));
    }

    /// The programs instead of the tiles.
    pub(super) fn show_apps(&mut self, now: f64, everything: bool) -> std::io::Result<()> {
        let Some(view) = &mut self.apps else { return Ok(()) };
        if view.must_ask(now) {
            self.commands.push(Command::ListApps);
        }
        view.load(&self.run);
        // on the screen of a device, nobody has a keyboard
        let image = view.draw(&self.grid, self.pc.usage(now), now, self.can_run_scripts);
        self.canvas.cover(image, everything)
    }

    pub(super) fn input_apps(&mut self, input: Input) {
        let Some(view) = &mut self.apps else { return };
        match view.input(input, &self.grid) {
            Some(Outcome::Close) => {
                self.apps = None;
                self.set_layout(self.layout.clone());
            }
            Some(Outcome::TaskManager) => self.commands.push(Command::Open("tasks")),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn view() -> AppsView {
        let app = |name: &str, count, memory, cpu| App { name: name.repeat(9), count, memory, cpu };
        let mut view = AppsView::new(0.0);
        view.apps = vec![app("ab", 1, 90.0, 7.5), app("cd", 12, 5000.0, 0.0), app("한", 1, 1023.0, 100.0)];
        view.sort();
        view
    }

    fn touch(view: &mut AppsView, target: Target, grid: &Grid) -> Option<Outcome> {
        let rect = Parts::new(grid).targets().into_iter().find(|(other, _)| *other == target).unwrap().1;
        let point = ((rect.x + rect.width / 2) as i32, (rect.y + rect.height / 2) as i32);
        assert_eq!(view.input(Input::Press(point.0, point.1), grid), None);
        view.input(Input::Release(point.0, point.1), grid)
    }

    /// In any screen, nothing is outside and at least one program is seen.
    #[test]
    fn small_screens() {
        let usage = Usage { cpu: 50.0, used: 8.0, total: 16.0 };
        for (width, height) in [(1280, 800), (540, 1170), (480, 320), (200, 215)] {
            let (grid, mut view) = (Grid::new(width, height), view());
            for target in [Target::Order(Order::Cpu), Target::Order(Order::Memory)] {
                assert_eq!(touch(&mut view, target, &grid), None);
                assert_eq!(Target::Order(view.order), target);
                view.draw(&grid, Some(&usage), 1.0, true);
                view.draw(&grid, None, 99.0, false);
            }
            let parts = Parts::new(&grid);
            let bottom = parts.header.y + parts.header.height + 6 + (parts.rows - 1) * ROW_STEP + ROW_HEIGHT;
            assert!(parts.rows > 0 && bottom <= parts.task_manager.y, "{width}x{height}");
            for (_, rect) in parts.targets() {
                assert!(rect.x + rect.width <= width && rect.y + rect.height <= height, "{rect:?}");
            }
            assert_eq!(touch(&mut view, Target::TaskManager, &grid), Some(Outcome::TaskManager));
            assert_eq!(touch(&mut view, Target::Close, &grid), Some(Outcome::Close));
        }
    }

    #[test]
    fn order() {
        let mut view = view();
        let first = |view: &AppsView| view.apps[0].memory;
        assert_eq!(first(&view), 5000.0);
        view.input(Input::Key(Key::More), &Grid::new(1280, 800));
        assert_eq!(first(&view), 1023.0);
    }

    #[test]
    fn the_pc_is_only_asked_while_it_is_open() {
        let run = std::env::temp_dir().join(format!("jogakbo-apps-{}", std::process::id()));
        std::fs::create_dir_all(&run).unwrap();
        std::fs::write(run.join(".apps"), r#"{"apps":[{"name":"A","count":1,"mb":5,"cpu":0}]}"#).unwrap();
        let mut dock = Dock::new((&run, Path::new("/nonexistent")), 1280, 800, None, &Config::default());
        let asked = |dock: &mut Dock, now| {
            dock.paint(now).unwrap();
            std::mem::take(&mut dock.commands)
        };
        assert_eq!(asked(&mut dock, 0.0), []);
        let before = dock.image().clone();
        dock.open_apps(0.0);
        assert_eq!(asked(&mut dock, 0.0), [Command::ListApps]);
        assert_eq!(dock.apps.as_ref().unwrap().apps.len(), 1);
        assert!(*dock.image() != before && dock.is_writing());
        assert_eq!(asked(&mut dock, 1.0), []);
        assert_eq!(asked(&mut dock, 2.0), [Command::ListApps]);
        dock.input(Input::Key(Key::Escape), 2.0);
        assert_eq!(asked(&mut dock, 9.0), []);
        assert!(!dock.is_writing());
        std::fs::remove_dir_all(run).unwrap();
    }
}
