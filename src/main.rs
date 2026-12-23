//! Tile dock for any Linux screen: music (2x2), Claude (1), weather (1),
//! messages (1), PC (1) and pet (2x1).
//!
//! Draws straight to the framebuffer, without a desktop. The number of tiles comes
//! from the screen size (7x4 on 1280x800). Adjusted in /etc/dock.conf.
mod tiles;
mod draw;
mod dock;
mod input;
mod lang;
mod mirror;
mod font;
mod screen;

use std::path::Path;

pub const RUN: &str = "/run/dock"; // data arrives here
pub const PUB: &str = "/run/dock-screen"; // only the service writes here (root)

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let name = a.first().and_then(|n| Path::new(n).file_name()).and_then(|n| n.to_str()).unwrap_or("");
    lang::set(screen::Conf::load().get("language"));
    let r = match (name, a.get(1).map(String::as_str)) {
        ("dock-in", _) => input::state(&a[1..]),
        ("feed-in", _) => input::feed(),
        (_, None | Some("view" | "--view" | "--blocks")) => mirror::view(a.iter().any(|x| x == "--blocks")),
        (_, Some("info" | "--info")) => dock::info(),
        (_, Some("service")) => dock::service(),
        (_, Some("simulate")) if a.len() >= 4 => dock::simulate(&a[2], &a[3], &a[4..]),
        (_, Some("states")) if a.len() == 3 => dock::states(&a[2]),
        (_, Some("--version" | "version")) => { println!("dock {}", env!("CARGO_PKG_VERSION")); Ok(()) }
        (_, Some("--help" | "-h" | "help")) => { println!("{}", lang::tr(lang::HELP)); Ok(()) }
        _ => Err(lang::tr(lang::HELP).to_string()),
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
