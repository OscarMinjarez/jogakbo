//! Understands what a terminal sends: letters, arrows and the mouse.
use super::{Input, Key};

const ESCAPE: u8 = 0x1b;
const CTRL_C: u8 = 3;
const CTRL_D: u8 = 4;
const BACKSPACE: u8 = 8;
const DELETE: u8 = 0x7f;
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
                let Some((input, length)) = parse_letter(rest) else {
                    self.pending = rest.to_vec();
                    break;
                };
                inputs.extend(input);
                rest = &rest[length..];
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

    /// Nothing else came for a while: if there was an ESC, it was the key and not a sequence.
    pub fn finish(&mut self) -> Option<Input> {
        let is_key = self.pending == [ESCAPE];
        is_key.then(|| {
            self.pending.clear();
            Input::Key(Key::Escape)
        })
    }
}

/// ESC, [ or O, and then until a letter. None if it is not complete.
fn sequence_length(bytes: &[u8]) -> Option<usize> {
    bytes.iter().skip(2).position(|byte| (0x40..=0x7e).contains(byte)).map(|i| i + 3)
}

/// A letter or a control key, and how many bytes it takes. None if it is not complete.
fn parse_letter(bytes: &[u8]) -> Option<(Option<Input>, usize)> {
    let input = match bytes[0] {
        CTRL_C | CTRL_D => Input::Quit,
        ESCAPE => Input::Key(Key::Escape),
        b'\r' | b'\n' => Input::Key(Key::Enter),
        b'\t' => Input::Key(Key::Down),
        BACKSPACE | DELETE => Input::Key(Key::Erase),
        first => {
            let length = match first {
                0xc2..=0xdf => 2,
                0xe0..=0xef => 3,
                0xf0..=0xf4 => 4,
                _ => 1,
            };
            let letter = std::str::from_utf8(bytes.get(..length)?).ok();
            let letter = letter.and_then(|text| text.chars().next()).filter(|letter| !letter.is_control());
            // a broken one is skipped byte by byte
            return Some((letter.map(Input::Char), if letter.is_some() { length } else { 1 }));
        }
    };
    Some((Some(input), 1))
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
        let inputs = Parser::default().read(b"\x1b[A\x1bOC+-m\x1b[5~x");
        assert_eq!(inputs.into_iter().filter_map(Input::shortcut).collect::<Vec<_>>(), expected);
    }

    #[test]
    fn mouse_cut_in_half() {
        let mut parser = Parser::default();
        assert_eq!(parser.read(b"\x1b[<0;12;3M\x1b[<32;13"), [Input::Press(12, 3)]);
        let expected = [Input::Drag(13, 4), Input::Release(13, 4), Input::Key(Key::Less), Input::Char('q')];
        assert_eq!(parser.read(b";4M\x1b[<0;13;4m\x1b[<2;1;1M\x1b[<65;1;1Mq"), expected);
    }

    #[test]
    fn escape_alone() {
        let mut parser = Parser::default();
        assert_eq!(parser.read(b"\x1b"), []);
        assert_eq!(parser.read(b"q"), [Input::Key(Key::Escape), Input::Char('q')]);
        assert_eq!((parser.finish(), parser.read(b"\x1b")), (None, vec![]));
        assert_eq!((parser.finish(), parser.finish()), (Some(Input::Key(Key::Escape)), None));
    }

    #[test]
    fn writing() {
        let mut parser = Parser::default();
        assert_eq!(parser.read("ñ가".as_bytes().split_last().unwrap().1), [Input::Char('ñ')]);
        assert_eq!(parser.read(&["가".as_bytes()[2]]), [Input::Char('가')]);
        let expected = [Input::Key(Key::Enter), Input::Key(Key::Erase), Input::Char('a'), Input::Quit];
        assert_eq!(parser.read(b"\r\x7f\xffa\x03"), expected);
    }
}
