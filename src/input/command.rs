//! What the dock asks the PC to do. It travels as a line of JSON.

/// What can be opened in the PC; "tasks" is the task manager.
#[cfg(any(windows, target_os = "linux", test))]
pub const PROGRAMS: [&str; 4] = ["whatsapp", "discord", "spotify", "tasks"];

#[derive(Clone, PartialEq, Debug)]
pub enum Command {
    /// Volume of the PC or of a program, from 0 to 100.
    Level(String, u8),
    Mute(String, bool),
    /// "play" (or pause), "next" or "previous".
    Media(&'static str),
    /// One of the known programs.
    Open(&'static str),
    /// To know once which programs use the most memory and CPU.
    ListApps,
    /// Mutes the microphone, or opens it.
    Microphone {
        muted: bool,
    },
}

impl Command {
    #[cfg(any(target_os = "linux", test))]
    pub fn to_line(&self) -> String {
        use serde_json::json;
        let data = match self {
            Command::Level(name, level) => json!({"volume": name, "level": level}),
            Command::Mute(name, muted) => json!({"volume": name, "mute": muted}),
            Command::Media(action) => json!({"media": action}),
            Command::Open(program) => json!({"open": program}),
            Command::ListApps => json!({"list": "apps"}),
            Command::Microphone { muted } => json!({"mic": {"mute": muted}}),
        };
        format!("{data}\n")
    }

    #[cfg(any(windows, target_os = "linux", test))]
    pub fn from_line(line: &str) -> Option<Command> {
        let data: serde_json::Value = serde_json::from_str(line).ok()?;
        if let Some(action) = data["media"].as_str() {
            let known = ["play", "next", "previous"].into_iter().find(|known| *known == action)?;
            return Some(Command::Media(known));
        }
        if let Some(program) = data["open"].as_str() {
            return PROGRAMS.into_iter().find(|known| *known == program).map(Command::Open);
        }
        if data["list"] == "apps" {
            return Some(Command::ListApps);
        }
        if let Some(muted) = data["mic"]["mute"].as_bool() {
            return Some(Command::Microphone { muted });
        }
        let name = data["volume"].as_str()?.to_string();
        if let Some(muted) = data["mute"].as_bool() {
            return Some(Command::Mute(name, muted));
        }
        let level = data["level"].as_u64().filter(|level| *level <= 100)?;
        Some(Command::Level(name, level as u8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back() {
        let commands = [
            Command::Level("Spotify".into(), 35),
            Command::Mute("PC".into(), true),
            Command::Media("next"),
            Command::Open("tasks"),
            Command::ListApps,
            Command::Microphone { muted: true },
        ];
        for command in commands {
            assert_eq!(Command::from_line(&command.to_line()), Some(command));
        }
    }

    #[test]
    fn bad_lines() {
        for line in [
            "",
            "{}",
            r#"{"volume":"PC","level":101}"#,
            r#"{"media":"x"}"#,
            r#"{"open":"calc.exe"}"#,
            r#"{"mic":{"mute":1}}"#,
            r#"{"list":"files"}"#,
            r#"{"volume":3,"level":1}"#,
        ] {
            assert_eq!(Command::from_line(line), None, "{line}");
        }
    }
}
