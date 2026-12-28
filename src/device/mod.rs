//! The dock on the whole screen of a Linux device, without a desktop.
mod announce;
mod backlight;
mod battery;
mod console;
mod framebuffer;
pub mod pipes;
mod placement;
mod power;
mod service;
mod touch;

pub use service::service;

use crate::config::Config;
use crate::dock::print_layout;
use crate::graphics::Grid;
use framebuffer::Framebuffer;

/// info: what the screen is like and where the tiles go.
pub fn info() -> Result<(), String> {
    let config = Config::load();
    let screen = Framebuffer::open(&config)?;
    println!("{}", screen.description);
    let (width, height) =
        config.grid().map_or((screen.width, screen.height), |(columns, rows)| Grid::size_for(columns, rows));
    print_layout(&config, std::path::Path::new(crate::computer::SYSTEM_HOME), &Grid::new(width, height));
    Ok(())
}
