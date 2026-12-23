//! claude: prepares the hook of Claude Code and shows how to add it.
use super::user_dir;
use crate::lang::fill;
use std::{fs, io};

const HOOK: &str = include_str!("../../scripts/claude-hook.sh");
const EXAMPLE: &str = include_str!("../../scripts/hooks.example.json");
const EXAMPLE_PATH: &str = "/c/path/to/repo/scripts/claude-hook.sh";

/// The settings are not changed: they can have other things.
pub fn show_claude_hooks() -> Result<(), String> {
    let path = write_hook().map_err(|e| e.to_string())?;
    eprintln!("{}\n", fill("Add this to {}:", &[&"~/.claude/settings.json"]));
    println!("{}", settings(&path));
    Ok(())
}

/// Leaves the script in the folder of the user. Returns its path as bash wants it.
fn write_hook() -> io::Result<String> {
    let path = user_dir().join("claude-hook.sh");
    fs::create_dir_all(user_dir())?;
    fs::write(&path, HOOK)?;
    Ok(path.display().to_string().replace('\\', "/"))
}

fn settings(path: &str) -> String {
    // inside of JSON, and in quotes for the paths with spaces
    EXAMPLE.trim_end().replace(EXAMPLE_PATH, &format!("\\\"{path}\\\""))
}

#[test]
fn settings_are_valid() {
    let settings: serde_json::Value = serde_json::from_str(&settings("C:/Users/Ana López/hook.sh")).unwrap();
    let command = &settings["hooks"]["Stop"][0]["hooks"][0]["command"];
    assert_eq!(command, "bash \"C:/Users/Ana López/hook.sh\"");
}
