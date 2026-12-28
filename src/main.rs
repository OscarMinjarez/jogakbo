//! Tile dock for a terminal or a whole Linux screen.
//!
//! The number of tiles comes from the size of the window or screen (7x4 on 1280x800).
//! It is adjusted in jogakbo.conf.
mod computer;
mod config;
#[cfg(any(windows, target_os = "linux"))]
mod connect;
#[cfg(target_os = "linux")]
mod device;
#[cfg(any(windows, target_os = "linux"))]
mod discovery;
mod dock;
mod graphics;
mod input;
mod lang;
mod platform;
mod receive;
mod terminal;
mod tiles;
mod update;
mod values;

use config::Config;
use lang::tr;
use std::path::Path;

/// The data arrives here if the service is installed.
pub const RUN: &str = "/run/jogakbo";
/// Only the service, which is root, writes here.
#[cfg(target_os = "linux")]
pub const PUBLIC: &str = "/run/jogakbo-screen";

fn main() {
    lang::set(Config::load().get("language"));
    let arguments: Vec<String> = std::env::args().collect();
    if let Err(message) = run(&arguments) {
        eprintln!("{message}");
        std::process::exit(1);
    }
}

fn run(arguments: &[String]) -> Result<(), String> {
    // it can also be called through links with the names of what receives data
    let program = arguments.first().map(Path::new).and_then(Path::file_name).and_then(|name| name.to_str());
    let rest = arguments.get(1..).unwrap_or_default();
    match program {
        Some("claude-in") => return receive::claude_in(rest),
        Some("feed-in") => return receive::feed_in(),
        _ => {}
    }
    let (command, options) = match rest.split_first() {
        Some((command, options)) => (command.as_str(), options),
        None => ("view", rest),
    };
    match command {
        "view" | "--view" | "--blocks" | "local" => {
            let has = |option: &str| rest.iter().any(|argument| argument == option);
            terminal::view(has("--blocks"), has("local"))
        }
        "claude-in" => receive::claude_in(options),
        "feed-in" => receive::feed_in(),
        "info" | "--info" => info(),
        "service" => service(),
        "send" => send(options.first().map(String::as_str)),
        "connect" => connect(options.first().map(String::as_str)),
        "auto" => auto(options.first().map(String::as_str)),
        "update" => update::update(),
        "claude" => computer::show_hooks("claude"),
        "hooks" => computer::show_hooks(options.first().map_or("", String::as_str)),
        "simulate" if options.len() >= 2 => dock::simulate(&options[0], &options[1], &options[2..]),
        "states" if options.len() == 1 => dock::states(&options[0]),
        "dances" if matches!(options.len(), 1 | 2) => dock::dances(&options[0], options.get(1)),
        "version" | "--version" => {
            println!("jogakbo {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "help" | "--help" | "-h" => {
            println!("{}", tr(lang::HELP));
            Ok(())
        }
        _ => Err(tr(lang::HELP).into()),
    }
}

#[cfg(target_os = "linux")]
use device::{info, service};

#[cfg(not(target_os = "linux"))]
fn info() -> Result<(), String> {
    Err(tr("Only on Linux").into())
}

#[cfg(not(target_os = "linux"))]
fn service() -> Result<(), String> {
    Err(tr("Only on Linux").into())
}

#[cfg(any(windows, target_os = "linux"))]
use {
    computer::send,
    connect::{auto, connect},
};

#[cfg(not(any(windows, target_os = "linux")))]
fn send(_: Option<&str>) -> Result<(), String> {
    Err(tr("Only on Windows and Linux").into())
}

#[cfg(not(any(windows, target_os = "linux")))]
fn connect(_: Option<&str>) -> Result<(), String> {
    Err(tr("Only on Windows and Linux").into())
}

#[cfg(not(any(windows, target_os = "linux")))]
fn auto(_: Option<&str>) -> Result<(), String> {
    Err(tr("Only on Windows and Linux").into())
}
