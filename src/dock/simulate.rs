//! Draws the dock into an image, as it would look on another screen.
use super::canvas::to_bytes;
use super::layout::{Layout, Tile};
use super::Dock;
use crate::computer::SYSTEM_HOME;
use crate::config::Config;
use crate::graphics::{font, theme, Grid, Image, Mode, Scaler, Span, BLACK};
use crate::lang::{self, fill, tr};
use crate::tiles::custom::names;
use crate::tiles::{claude, seconds};
use crate::RUN;
use std::{fs, path::Path, time::SystemTime};

const STEP_SECONDS: f64 = 0.2;

/// simulate <width>x<height> <file> [name=value...]
pub fn simulate(size: &str, file: &str, options: &[String]) -> Result<(), String> {
    let (width, height) = parse_size(size).ok_or(tr("The size is written like 1920x1080"))?;
    let config = Config::from_text(&options.join("\n"));
    if let Some(language) = config.get("language") {
        lang::set(Some(language));
    }
    let mode = Mode::simulated(width, height, config.number("mm", 1, 5000).unwrap_or(0));
    let scale = config.number("scale", 1, 8).unwrap_or_else(|| mode.automatic_scale());
    let on_its_side = config.number("rotation", 0, 3).unwrap_or(0) % 2 == 1;
    let (width, height) = if on_its_side { (height, width) } else { (width, height) };
    // these are case sensitive or have decimals: taken as they are
    let option = |name: &str| options.iter().find_map(|option| option.strip_prefix(name));
    let now = option("now=").and_then(|now| now.parse().ok()).unwrap_or_else(|| seconds(SystemTime::now()));
    let run = Path::new(option("data=").unwrap_or(RUN));
    let home = Path::new(option("home=").unwrap_or(SYSTEM_HOME));
    let chosen = config.grid().map(|(columns, rows)| Grid::size_for(columns, rows));
    let size = chosen.unwrap_or((width / scale, height / scale));
    let mut dock = Dock::new((run, home), size.0, size.1, None, &config);
    // what is seen after touching the tile of the PC
    if config.get("apps") == Some("yes") {
        dock.open_apps(now);
    }
    for step in 0..config.number("steps", 1, 100_000).unwrap_or(1) {
        let now = now + step as f64 * STEP_SECONDS;
        dock.paint(now).map_err(|e| e.to_string())?;
        if dock.is_dancing() {
            dock.paint_dance(now + STEP_SECONDS / 2.0).map_err(|e| e.to_string())?;
        }
    }
    print_layout(&config, home, &dock.grid);
    let mut image = dock.image().clone();
    if chosen.is_some() {
        let scaler = Scaler::new(size, (width, height));
        let mut scaled = Image::new(scaler.to.0, scaler.to.1, theme().page);
        scaler.update(&image.pixels, 0..size.0, 0..size.1, &mut scaled.pixels);
        image = Image::new(width, height, theme().page);
        image.paste(&scaled, (width - scaler.to.0) / 2, (height - scaler.to.1) / 2);
    }
    write(file, if file.ends_with(".bgrx") { to_bytes(&image.pixels) } else { image.png() })
}

/// states <file>: every state of the Claude tile, side by side.
pub fn states(file: &str) -> Result<(), String> {
    const SPACE: usize = 6;
    let (font, span) = (font::small(), Span::new(1, 1));
    let mut sheet = Image::new((span.width() + SPACE) * claude::STATES.len(), span.height(), BLACK);
    for (i, state) in claude::State::all().enumerate() {
        let activity = claude::Activity { state, sessions: 1, ..Default::default() };
        let tile = claude::render(&font, span, &activity, 9 + i as i32, None);
        sheet.paste(&tile, i * (span.width() + SPACE), 0);
    }
    write(file, sheet.png())
}

/// dances <file> [step]: every dance of the cat and every holiday, in one moment.
pub fn dances(file: &str, step: Option<&String>) -> Result<(), String> {
    let step = step.and_then(|step| step.parse().ok()).unwrap_or(0);
    write(file, crate::tiles::pet::sheet(step).png())
}

/// home: folder of what the person makes.
pub fn print_layout(config: &Config, home: &Path, grid: &Grid) {
    println!("{}", fill("Tiles: {}x{}", &[&grid.columns, &grid.rows]));
    let own: Vec<Tile> = names(home).iter().map(|name| Tile::custom(name)).collect();
    let layout = Layout::from_config(config, &own, grid, true);
    for tile in Tile::ALL.into_iter().chain(own) {
        let name = tile.name();
        match layout.place(tile) {
            Some(place) => {
                let (column, row) = (place.cell.0 + 1, place.cell.1 + 1);
                println!("{}", fill("  {}: column {}, row {}", &[&name, &column, &row]));
            }
            None => println!("{}", fill("  {}: not shown", &[&name])),
        }
    }
}

fn parse_size(text: &str) -> Option<(usize, usize)> {
    let (width, height) = text.split_once('x')?;
    let side = |t: &str| t.parse::<usize>().ok().filter(|side| (1..=16384).contains(side));
    Some((side(width)?, side(height)?))
}

fn write(file: &str, data: Vec<u8>) -> Result<(), String> {
    fs::write(file, data).map_err(|e| format!("{file}: {e}"))
}
