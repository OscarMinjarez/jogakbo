//! Draws the dock into an image, as it would look on another screen.
use super::canvas::to_bytes;
use super::layout::{Layout, Tile};
use super::Dock;
use crate::config::Config;
use crate::graphics::{font, Grid, Image, Mode, Span, BLACK};
use crate::lang::{self, fill, tr};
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
    let mut dock = Dock::new(run, width / scale, height / scale, None, &config);
    for step in 0..config.number("steps", 1, 100_000).unwrap_or(1) {
        dock.paint(now + step as f64 * STEP_SECONDS).map_err(|e| e.to_string())?;
    }
    print_layout(&config, &dock.grid);
    let image = dock.image();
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

pub fn print_layout(config: &Config, grid: &Grid) {
    println!("{}", fill("Tiles: {}x{}", &[&grid.columns, &grid.rows]));
    let layout = Layout::from_config(config, grid, true);
    for tile in Tile::ALL {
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
