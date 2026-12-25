//! hooks: prepares the hook of Claude Code and of other AIs, and shows how to add it to each one.
use super::user_dir;
use crate::lang::{fill, tr};
use serde_json::{json, Map, Value};
use std::{fs, io};

const HOOK: &str = include_str!("../../scripts/claude-hook.sh");

/// An AI that runs a command each time that it does something.
struct Tool {
    key: &'static str,
    /// Where its settings go.
    file: &'static str,
    format: Format,
    events: &'static [&'static str],
}

enum Format {
    /// That of Claude Code, with the time limit in this unit for a second. Some can go on without
    /// waiting for the command.
    Groups { second: u32, waits: bool },
    /// One list for each event, with the name of the time limit.
    Flat(Option<&'static str>),
}

const TOOLS: [Tool; 6] = [
    Tool {
        key: "claude",
        file: "~/.claude/settings.json",
        format: Format::Groups { second: 1, waits: false },
        events: &[
            "SessionStart",
            "UserPromptSubmit",
            "PreToolUse",
            "PermissionRequest",
            "PostToolUse",
            "PostToolUseFailure",
            "PreCompact",
            "Stop",
            "StopFailure",
            "Interrupt",
            "SessionEnd",
        ],
    },
    Tool {
        key: "codex",
        file: "~/.codex/hooks.json",
        format: Format::Groups { second: 1, waits: false },
        events: &[
            "SessionStart",
            "UserPromptSubmit",
            "PreToolUse",
            "PermissionRequest",
            "PostToolUse",
            "PreCompact",
            "Stop",
            "Interrupt",
            "SessionEnd",
        ],
    },
    Tool {
        key: "gemini",
        file: "~/.gemini/settings.json",
        format: Format::Groups { second: 1000, waits: true },
        events: &[
            "SessionStart",
            "BeforeAgent",
            "BeforeTool",
            "AfterTool",
            "Notification",
            "PreCompress",
            "AfterAgent",
            "SessionEnd",
        ],
    },
    Tool {
        key: "qwen",
        file: "~/.qwen/settings.json",
        format: Format::Groups { second: 1, waits: true },
        events: &[
            "SessionStart",
            "UserPromptSubmit",
            "PreToolUse",
            "PermissionRequest",
            "PostToolUse",
            "PostToolUseFailure",
            "PreCompact",
            "Stop",
            "StopFailure",
            "SessionEnd",
        ],
    },
    Tool {
        key: "copilot",
        file: "~/.copilot/hooks/jogakbo.json",
        format: Format::Flat(Some("timeoutSec")),
        events: &[
            "SessionStart",
            "UserPromptSubmit",
            "PreToolUse",
            "PermissionRequest",
            "PostToolUse",
            "PostToolUseFailure",
            "PreCompact",
            "Stop",
            "ErrorOccurred",
            "SessionEnd",
        ],
    },
    // what goes before a tool can stop it, so it is not used here
    Tool {
        key: "cursor",
        file: "~/.cursor/hooks.json",
        format: Format::Flat(None),
        events: &["sessionStart", "beforeSubmitPrompt", "postToolUse", "preCompact", "stop", "sessionEnd"],
    },
];

/// The settings are not changed: they can have other things.
pub fn show_hooks(ai: &str) -> Result<(), String> {
    let path = write_hook().map_err(|e| e.to_string())?;
    match TOOLS.iter().find(|tool| tool.key == ai.to_lowercase()) {
        Some(tool) => {
            eprintln!("{}\n", fill("Add this to {}:", &[&tool.file]));
            println!("{:#}", settings(tool, &path));
        }
        None => {
            let known = TOOLS.map(|tool| tool.key).join(", ");
            eprintln!("{}", fill("With their own hooks: {}", &[&known]));
            eprintln!("{}\n", tr("Any other program can say what it is doing with this command:"));
            println!("bash \"{path}\" {} working", if is_simple(ai) { ai } else { "ai" });
            println!("# ready thinking writing reading running web agents working waiting compacting done error end");
        }
    }
    Ok(())
}

fn is_simple(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// Leaves the script in the folder of the user. Returns its path as bash wants it.
fn write_hook() -> io::Result<String> {
    let path = user_dir().join("claude-hook.sh");
    fs::create_dir_all(user_dir())?;
    fs::write(&path, HOOK)?;
    Ok(path.display().to_string().replace('\\', "/"))
}

fn settings(tool: &Tool, path: &str) -> Value {
    const SECONDS: u32 = 10;
    // in quotes for the paths with spaces
    let command = format!("bash \"{path}\" {}", tool.key);
    let hook = |event: &str| match tool.format {
        Format::Groups { second, waits } => {
            let mut hook = json!({"type": "command", "command": command, "timeout": SECONDS * second});
            // the last ones have to arrive before the program ends
            if !waits && !matches!(event, "Interrupt" | "SessionEnd") {
                hook["async"] = true.into();
            }
            json!([{"hooks": [hook]}])
        }
        Format::Flat(limit) => {
            let mut hook = json!({"command": command});
            if let Some(limit) = limit {
                hook["type"] = "command".into();
                hook[limit] = SECONDS.into();
            }
            json!([hook])
        }
    };
    let hooks: Map<String, Value> =
        tool.events.iter().map(|event| (event.to_string(), hook(event))).collect();
    match tool.format {
        Format::Groups { .. } => json!({"hooks": hooks}),
        Format::Flat(_) => json!({"version": 1, "hooks": hooks}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_one_in_its_format() {
        let find = |key| settings(TOOLS.iter().find(|tool| tool.key == key).unwrap(), "C:/Ana López/hook.sh");
        let command = |ai: &str| json!(format!("bash \"C:/Ana López/hook.sh\" {ai}"));
        let claude = find("claude");
        assert_eq!(claude["hooks"]["Stop"][0]["hooks"][0]["command"], command("claude"));
        assert_eq!(claude["hooks"]["Stop"][0]["hooks"][0]["async"], true);
        assert!(claude["hooks"]["SessionEnd"][0]["hooks"][0].get("async").is_none());
        assert_eq!(find("gemini")["hooks"]["AfterAgent"][0]["hooks"][0]["timeout"], 10_000);
        assert_eq!(find("copilot")["hooks"]["Stop"][0]["command"], command("copilot"));
        assert_eq!(find("cursor")["version"], 1);
    }

    #[test]
    fn the_script_knows_every_event() {
        for event in TOOLS.iter().flat_map(|tool| tool.events) {
            let is_known = |line: &str| {
                let names = line.trim_start().split(')').next().unwrap_or("");
                names.split('|').any(|name| name == *event)
            };
            assert!(HOOK.lines().any(is_known), "{event}");
        }
    }
}
