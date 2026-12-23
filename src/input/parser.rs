//! Understands what a terminal sends: letters, arrows and the mouse.
use super::{Input, Key};

const ESCAPE: u8 = 0x1b;
const CTRL_C: u8 = 3;
const CTRL_D: u8 = 4;
/// No sequence that matters is this long.
const MAX_SEQUENCE: usize = 40;

/// Keeps the sequences that arrive cut in half until the rest comes.
#[derive(Default)]
pub struct Parser {
    pending: Vec<u8>,
}

impl Parser {
    pub fn read(&mut self, new: &[u8]) -> Vec<Input> {
        self.pending.extend_from_slice(new);
        let bytes = std::mem::take(&mut self.pending);
        let mut rest = &bytes[..];
        let mut inputs = vec![];
        while let Some(&first) = rest.first() {
            let starts_sequence = first == ESCAPE && matches!(rest.get(1), None | Some(b'[' | b'O'));
            if !starts_sequence {
                inputs.extend(parse_letter(first));
                rest = &rest[1..];
                continue;
            }
            let Some(length) = sequence_length(rest) else {
                if rest.len() < MAX_SEQUENCE {
                    self.pending = rest.to_vec();
                }
                break;
            };
            inputs.extend(parse_sequence(&rest[..length]));
            rest = &rest[length..];
        }
        inputs
    }
}

/// ESC, [ or O, and then until a letter. None if it is not complete.
fn sequence_length(bytes: &[u8]) -> Option<usize> {
    bytes.iter().skip(2).position(|byte| (0x40..=0x7e).contains(byte)).map(|i| i + 3)
}

fn parse_letter(letter: u8) -> Option<Input> {
    let key = match letter.to_ascii_lowercase() {
        b'q' | CTRL_C | CTRL_D => return Some(Input::Quit),
        b'+' | b'=' => Key::More,
        b'-' | b'_' => Key::Less,
        b'm' => Key::Mute,
        b' ' => Key::Play,
        b'n' => Key::Next,
        b'b' => Key::Previous,
        _ => return None,
    };
    Some(Input::Key(key))
}

fn parse_sequence(sequence: &[u8]) -> Option<Input> {
    let (last, start) = sequence.split_last()?;
    match last {
        b'A' => Some(Input::Key(Key::Up)),
        b'B' => Some(Input::Key(Key::Down)),
        b'C' => Some(Input::Key(Key::More)),
        b'D' => Some(Input::Key(Key::Less)),
        b'M' | b'm' => parse_mouse(start.strip_prefix(b"\x1b[<")?, *last == b'm'),
        _ => None,
    }
}

/// "button;column;row"
fn parse_mouse(text: &[u8], released: bool) -> Option<Input> {
    const LEFT_BUTTON: i32 = 0;
    const LEFT_BUTTON_MOVING: i32 = 32;
    const WHEEL_UP: i32 = 64;
    const WHEEL_DOWN: i32 = 65;

    let numbers = std::str::from_utf8(text).ok()?.split(';').map(|number| number.parse().ok());
    let [button, x, y] = numbers.collect::<Option<Vec<i32>>>()?[..] else { return None };
    match button {
        LEFT_BUTTON if released => Some(Input::Release(x, y)),
        LEFT_BUTTON => Some(Input::Press(x, y)),
        LEFT_BUTTON_MOVING => Some(Input::Drag(x, y)),
        WHEEL_UP => Some(Input::Key(Key::More)),
        WHEEL_DOWN => Some(Input::Key(Key::Less)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys() {
        let expected = [Key::Up, Key::More, Key::More, Key::Less, Key::Mute].map(Input::Key);
        assert_eq!(Parser::default().read(b"\x1b[A\x1bOC+-m\x1b[5~x"), expected);
    }

    #[test]
    fn mouse_cut_in_half() {
        let mut parser = Parser::default();
        assert_eq!(parser.read(b"\x1b[<0;12;3M\x1b[<32;13"), [Input::Press(12, 3)]);
        let expected = [Input::Drag(13, 4), Input::Release(13, 4), Input::Key(Key::Less), Input::Quit];
        assert_eq!(parser.read(b";4M\x1b[<0;13;4m\x1b[<2;1;1M\x1b[<65;1;1Mq"), expected);
    }

    #[test]
    fn escape_alone() {
        let mut parser = Parser::default();
        assert_eq!(parser.read(b"\x1b"), []);
        assert_eq!(parser.read(b"q"), [Input::Quit]);
    }
}
