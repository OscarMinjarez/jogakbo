//! Tile dock for a terminal or a whole Linux screen: music (2x2), Claude (1), weather (1),
//! messages (1), PC (1) and pet (2x1).
//!
//! The number of tiles comes from the size of the window or screen (7x4 on 1280x800).
//! Adjusted in jogakbo.conf.
mod tiles;
mod draw;
mod dock;
mod input;
mod lang;
#[cfg(target_os = "linux")]
mod linux;
mod local;
mod mirror;
mod font;
mod screen;
mod sys;

use std::path::Path;

pub const RUN: &str = "/run/jogakbo"; // data arrives here if the service is installed
#[cfg(target_os = "linux")]
pub const PUB: &str = "/run/jogakbo-screen"; // only the service writes here (root)

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let name = a.first().and_then(|n| Path::new(n).file_name()).and_then(|n| n.to_str()).unwrap_or("");
    lang::set(screen::Conf::load().get("language"));
    let r = match (name, a.get(1).map(String::as_str)) {
        ("claude-in", _) => input::state(&a[1..]),
        ("feed-in", _) => input::feed(),
        (_, Some("claude-in")) => input::state(&a[2..]),
        (_, Some("feed-in")) => input::feed(),
        (_, None | Some("view" | "--view" | "--blocks" | "local")) => mirror::view(a.iter().any(|x| x == "--blocks"), a.iter().any(|x| x == "local")),
        #[cfg(target_os = "linux")]
        (_, Some("info" | "--info")) => linux::info(),
        #[cfg(target_os = "linux")]
        (_, Some("service")) => linux::service(),
        #[cfg(not(target_os = "linux"))]
        (_, Some("info" | "--info" | "service")) => Err(lang::tr("Only on Linux").into()),
        (_, Some("simulate")) if a.len() >= 4 => dock::simulate(&a[2], &a[3], &a[4..]),
        (_, Some("states")) if a.len() == 3 => dock::states(&a[2]),
        (_, Some("--version" | "version")) => { println!("jogakbo {}", env!("CARGO_PKG_VERSION")); Ok(()) }
        (_, Some("--help" | "-h" | "help")) => { println!("{}", lang::tr(lang::HELP)); Ok(()) }
        _ => Err(lang::tr(lang::HELP).to_string()),
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
