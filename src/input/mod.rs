//! What the person does with the dock, and what the dock asks the PC to do.
mod command;
mod parser;

pub use command::Command;
#[cfg(all(any(windows, target_os = "linux"), test))]
pub use command::PROGRAMS;
pub use parser::Parser;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Up,
    Down,
    Less,
    More,
    Mute,
    Play,
    Next,
    Previous,
    /// Put a new tile.
    Add,
    /// Choose how many tiles there are.
    Size,
    Theme,
    /// Shows or hides them.
    Lyrics,
    Enter,
    Escape,
    Erase,
}

/// Positions are pixels of the dock; in the terminal, cells until the view converts them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Input {
    Key(Key),
    /// A letter, for whoever is writing.
    Char(char),
    Press(i32, i32),
    Drag(i32, i32),
    Release(i32, i32),
    Quit,
}

impl Input {
    /// What a letter does when nobody is writing. None if it does nothing.
    pub fn shortcut(self) -> Option<Input> {
        let Input::Char(letter) = self else { return Some(self) };
        Some(Input::Key(match letter.to_ascii_lowercase() {
            'q' => return Some(Input::Quit),
            '+' | '=' => Key::More,
            '-' | '_' => Key::Less,
            'm' => Key::Mute,
            ' ' => Key::Play,
            'n' => Key::Next,
            'b' => Key::Previous,
            'a' => Key::Add,
            'g' => Key::Size,
            't' => Key::Theme,
            'l' => Key::Lyrics,
            _ => return None,
        }))
    }

    /// The same with its position converted. None if there is no position for it.
    pub fn map_position(self, convert: impl Fn(i32, i32) -> Option<(i32, i32)>) -> Option<Input> {
        Some(match self {
            Input::Press(x, y) => convert(x, y).map(|(x, y)| Input::Press(x, y))?,
            Input::Drag(x, y) => convert(x, y).map(|(x, y)| Input::Drag(x, y))?,
            Input::Release(x, y) => convert(x, y).map(|(x, y)| Input::Release(x, y))?,
            other => other,
        })
    }
}

/// As text, to pass it from the terminal of a device to its service.
#[cfg(target_os = "linux")]
mod text {
    use super::{Input, Key};

    const KEYS: [(Key, &str); 15] = [
        (Key::Up, "up"),
        (Key::Down, "down"),
        (Key::Less, "less"),
        (Key::More, "more"),
        (Key::Mute, "mute"),
        (Key::Play, "play"),
        (Key::Next, "next"),
        (Key::Previous, "previous"),
        (Key::Add, "add"),
        (Key::Size, "size"),
        (Key::Theme, "theme"),
        (Key::Lyrics, "lyrics"),
        (Key::Enter, "enter"),
        (Key::Escape, "escape"),
        (Key::Erase, "erase"),
    ];

    impl Input {
        pub fn to_line(self) -> Option<String> {
            Some(match self {
                Input::Key(key) => format!("{}\n", KEYS.iter().find(|known| known.0 == key)?.1),
                Input::Press(x, y) => format!("press {x} {y}\n"),
                Input::Drag(x, y) => format!("drag {x} {y}\n"),
                Input::Release(x, y) => format!("release {x} {y}\n"),
                Input::Char(_) | Input::Quit => return None,
            })
        }

        pub fn from_line(line: &str) -> Option<Input> {
            let words: Vec<&str> = line.split_whitespace().collect();
            match words[..] {
                [key] => KEYS.iter().find(|known| known.1 == key).map(|known| Input::Key(known.0)),
                [action, x, y] => {
                    let (x, y) = (x.parse().ok()?, y.parse().ok()?);
                    match action {
                        "press" => Some(Input::Press(x, y)),
                        "drag" => Some(Input::Drag(x, y)),
                        "release" => Some(Input::Release(x, y)),
                        _ => None,
                    }
                }
                _ => None,
            }
        }
    }

    #[test]
    fn there_and_back() {
        for input in [Input::Press(3, -4), Input::Drag(1, 2), Input::Release(0, 0), Input::Key(Key::Next)] {
            assert_eq!(Input::from_line(&input.to_line().unwrap()), Some(input));
        }
        assert_eq!(Input::from_line("press 1"), None);
    }
}
