//! The dock on the whole screen of a Linux device, without a desktop.
mod console;
mod framebuffer;
pub mod pipes;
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
    print_layout(&config, &Grid::new(screen.width, screen.height));
    Ok(())
}
