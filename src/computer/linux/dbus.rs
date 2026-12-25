//! Just enough D-Bus to talk with the desktop: calls with texts, and watching the calls of others.
//! What arrives is read as JSON, which is how the rest of the program looks at data.
use serde_json::{Map, Value};
use std::io::{self, ErrorKind, Read, Write};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixStream};
use std::time::{Duration, Instant};
use std::{env, path::Path};

const TIMEOUT: Duration = Duration::from_secs(2);
const DAEMON: &str = "org.freedesktop.DBus";
pub const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
/// The largest message that D-Bus allows.
const MAX_MESSAGE: usize = 128 << 20;
/// A program that is not running is not started only to ask it something.
const NO_AUTO_START: u8 = 2;

pub struct Bus {
    socket: UnixStream,
    /// What arrived and is not a whole message yet.
    pending: Vec<u8>,
    serial: u32,
}

/// Who is asked: name in the bus, object, interface and method.
pub type Target<'a> = [&'a str; 4];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Call,
    Reply,
    Error,
    Signal,
}

#[derive(Debug)]
pub struct Message {
    pub kind: Kind,
    pub serial: u32,
    pub reply_to: Option<u32>,
    pub member: String,
    pub sender: String,
    pub destination: String,
    pub body: Vec<Value>,
}

impl Bus {
    /// The bus of the session of this user.
    pub fn connect() -> io::Result<Bus> {
        let addresses = env::var("DBUS_SESSION_BUS_ADDRESS").ok().filter(|text| !text.is_empty());
        let addresses =
            addresses.or_else(|| Some(format!("unix:path={}/bus", env::var("XDG_RUNTIME_DIR").ok()?)));
        let addresses = addresses.ok_or(ErrorKind::NotFound)?;
        let socket = addresses.split(';').find_map(open).ok_or(ErrorKind::NotFound)?;
        socket.set_read_timeout(Some(TIMEOUT))?;
        socket.set_write_timeout(Some(TIMEOUT))?;
        let mut bus = Bus { socket, pending: vec![], serial: 0 };
        bus.authenticate()?;
        bus.call([DAEMON, "/org/freedesktop/DBus", DAEMON, "Hello"], &[])?;
        Ok(bus)
    }

    /// The bus already knows who is at the other side of the socket: it only has to be confirmed.
    fn authenticate(&mut self) -> io::Result<()> {
        let user = unsafe { libc::getuid() }.to_string();
        let user: String = user.bytes().map(|digit| format!("{digit:02x}")).collect();
        self.socket.write_all(format!("\0AUTH EXTERNAL {user}\r\n").as_bytes())?;
        let mut reply = vec![];
        while !reply.ends_with(b"\r\n") {
            let mut byte = [0];
            self.socket.read_exact(&mut byte)?;
            reply.push(byte[0]);
        }
        if !reply.starts_with(b"OK") {
            return Err(ErrorKind::PermissionDenied.into());
        }
        self.socket.write_all(b"BEGIN\r\n")
    }

    /// Calls a method and waits for what it returns.
    pub fn call(&mut self, target: Target, texts: &[&str]) -> io::Result<Vec<Value>> {
        let mut body = vec![];
        texts.iter().for_each(|text| put_text(&mut body, text));
        self.call_with(target, &"s".repeat(texts.len()), &body)
    }

    /// All the properties of an interface of an object.
    pub fn properties(&mut self, name: &str, path: &str, interface: &str) -> io::Result<Value> {
        let reply = self.call([name, path, PROPERTIES, "GetAll"], &[interface])?;
        Ok(reply.into_iter().next().unwrap_or_default())
    }

    /// From now on, only the messages that follow these rules arrive, even if they are for others.
    pub fn monitor(&mut self, rules: &[&str]) -> io::Result<()> {
        let mut list = vec![];
        rules.iter().for_each(|rule| put_text(&mut list, rule));
        let mut body = (list.len() as u32).to_le_bytes().to_vec();
        body.extend(list);
        pad(&mut body, 4);
        body.extend(0u32.to_le_bytes());
        let target = [DAEMON, "/org/freedesktop/DBus", "org.freedesktop.DBus.Monitoring", "BecomeMonitor"];
        self.call_with(target, "asu", &body).map(drop)
    }

    fn call_with(&mut self, target: Target, signature: &str, body: &[u8]) -> io::Result<Vec<Value>> {
        self.serial += 1;
        self.socket.write_all(&write_call(target, self.serial, signature, body))?;
        let end = Instant::now() + TIMEOUT;
        while let Some(message) = self.next(end.saturating_duration_since(Instant::now()))? {
            if message.reply_to != Some(self.serial) {
                continue;
            }
            return match message.kind {
                Kind::Reply => Ok(message.body),
                _ => Err(io::Error::other(message.body.first().map(Value::to_string).unwrap_or_default())),
            };
        }
        Err(ErrorKind::TimedOut.into())
    }

    /// The next message; None if there is none in this time.
    pub fn next(&mut self, wait: Duration) -> io::Result<Option<Message>> {
        let end = Instant::now() + wait;
        loop {
            if let Some(length) = message_length(&self.pending)? {
                if self.pending.len() >= length {
                    let bytes: Vec<u8> = self.pending.drain(..length).collect();
                    return read_message(&bytes).map(Some).ok_or(ErrorKind::InvalidData.into());
                }
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            self.socket.set_read_timeout(Some(left))?;
            let mut buffer = [0; 16384];
            match self.socket.read(&mut buffer) {
                Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
                Ok(count) => self.pending.extend_from_slice(&buffer[..count]),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => return Ok(None),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }
}

/// "unix:path=/run/user/1000/bus,guid=..."
fn open(address: &str) -> Option<UnixStream> {
    let options = address.strip_prefix("unix:")?;
    options.split(',').find_map(|option| match option.split_once('=')? {
        ("path", path) => UnixStream::connect(Path::new(path)).ok(),
        ("abstract", name) => UnixStream::connect_addr(&SocketAddr::from_abstract_name(name).ok()?).ok(),
        _ => None,
    })
}

fn pad(bytes: &mut Vec<u8>, alignment: usize) {
    bytes.resize(bytes.len().next_multiple_of(alignment), 0);
}

fn put_text(bytes: &mut Vec<u8>, text: &str) {
    pad(bytes, 4);
    bytes.extend((text.len() as u32).to_le_bytes());
    bytes.extend(text.as_bytes());
    bytes.push(0);
}

fn put_signature(bytes: &mut Vec<u8>, signature: &str) {
    bytes.push(signature.len() as u8);
    bytes.extend(signature.as_bytes());
    bytes.push(0);
}

fn write_call([name, path, interface, member]: Target, serial: u32, signature: &str, body: &[u8]) -> Vec<u8> {
    const START: usize = 16; // what goes before the fields
    let mut bytes = vec![b'l', 1, NO_AUTO_START, 1];
    for number in [body.len() as u32, serial, 0] {
        bytes.extend(number.to_le_bytes());
    }
    for (code, kind, text) in [(1, "o", path), (2, "s", interface), (3, "s", member), (6, "s", name)] {
        pad(&mut bytes, 8);
        bytes.push(code);
        put_signature(&mut bytes, kind);
        put_text(&mut bytes, text);
    }
    if !signature.is_empty() {
        pad(&mut bytes, 8);
        bytes.push(8);
        put_signature(&mut bytes, "g");
        put_signature(&mut bytes, signature);
    }
    let length = (bytes.len() - START) as u32;
    bytes[START - 4..START].copy_from_slice(&length.to_le_bytes());
    pad(&mut bytes, 8);
    bytes.extend(body);
    bytes
}

/// Of the message that starts here; None if it is not known yet.
fn message_length(bytes: &[u8]) -> io::Result<Option<usize>> {
    if bytes.len() < 16 {
        return Ok(None);
    }
    let number =
        |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize;
    let (body, fields) = (number(4), number(12));
    // the programs of this computer all write the numbers in the same order
    if bytes[0] != b'l' || body > MAX_MESSAGE || fields > MAX_MESSAGE {
        return Err(ErrorKind::InvalidData.into());
    }
    Ok(Some((16 + fields).next_multiple_of(8) + body))
}

fn read_message(bytes: &[u8]) -> Option<Message> {
    let mut reader = Reader { bytes, at: 0 };
    let kind = match bytes.get(1)? {
        1 => Kind::Call,
        2 => Kind::Reply,
        3 => Kind::Error,
        _ => Kind::Signal,
    };
    reader.at = 8;
    let serial = u32::from_le_bytes(reader.take()?);
    let fields = reader.value(b"a(yv)")?.0;
    let field = |code: u64| fields.as_array()?.iter().find(|field| field[0] == code).map(|field| &field[1]);
    let text = |code: u64| field(code).and_then(Value::as_str).unwrap_or("").to_string();
    reader.align(8)?;
    // the body counts from its own start, which is aligned
    let body = reader.values(text(8).as_bytes())?;
    Some(Message {
        kind,
        serial,
        reply_to: field(5).and_then(Value::as_u64).map(|serial| serial as u32),
        member: text(3),
        sender: text(7),
        destination: text(6),
        body,
    })
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn align(&mut self, alignment: usize) -> Option<()> {
        self.at = self.at.next_multiple_of(alignment);
        (self.at <= self.bytes.len()).then_some(())
    }

    /// A number, aligned to its size.
    fn take<const SIZE: usize>(&mut self) -> Option<[u8; SIZE]> {
        self.align(SIZE)?;
        let bytes = *self.bytes.get(self.at..)?.first_chunk()?;
        self.at += SIZE;
        Some(bytes)
    }

    fn text(&mut self, length: usize) -> Option<String> {
        let end = self.at.checked_add(length)?;
        // it ends in zero
        let (_, text) = self.bytes.get(self.at..=end)?.split_last()?;
        let text = String::from_utf8_lossy(text).into_owned();
        self.at = end + 1;
        Some(text)
    }

    fn values(&mut self, mut signature: &[u8]) -> Option<Vec<Value>> {
        let mut values = vec![];
        while !signature.is_empty() {
            let (value, used) = self.value(signature)?;
            values.push(value);
            signature = &signature[used..];
        }
        Some(values)
    }

    /// The first value of the signature, and how many letters of it are its type.
    fn value(&mut self, signature: &[u8]) -> Option<(Value, usize)> {
        let value = match signature.first()? {
            b'y' => self.take::<1>()?[0].into(),
            b'b' => (u32::from_le_bytes(self.take()?) != 0).into(),
            b'n' => i16::from_le_bytes(self.take()?).into(),
            b'q' => u16::from_le_bytes(self.take()?).into(),
            b'i' => i32::from_le_bytes(self.take()?).into(),
            b'u' | b'h' => u32::from_le_bytes(self.take()?).into(),
            b'x' => i64::from_le_bytes(self.take()?).into(),
            b't' => u64::from_le_bytes(self.take()?).into(),
            b'd' => f64::from_le_bytes(self.take()?).into(),
            b's' | b'o' => {
                let length = u32::from_le_bytes(self.take()?);
                self.text(length as usize)?.into()
            }
            b'g' => self.signature()?.into(),
            b'v' => {
                let signature = self.signature()?;
                self.value(signature.as_bytes())?.0
            }
            b'(' => {
                let length = type_length(signature)?;
                self.align(8)?;
                return Some((self.values(&signature[1..length - 1])?.into(), length));
            }
            b'a' => return Some((self.array(&signature[1..])?, type_length(signature)?)),
            _ => return None,
        };
        Some((value, 1))
    }

    fn signature(&mut self) -> Option<String> {
        let length = self.take::<1>()?[0];
        self.text(length.into())
    }

    fn array(&mut self, item: &[u8]) -> Option<Value> {
        let length = u32::from_le_bytes(self.take()?) as usize;
        self.align(match item.first()? {
            b'x' | b't' | b'd' | b'(' | b'{' => 8,
            _ => 1,
        })?;
        let end = self.at.checked_add(length).filter(|&end| end <= self.bytes.len())?;
        if item[0] == b'y' {
            self.at = end; // images inside of a notification: nobody needs them
            return Some(Value::Null);
        }
        if item[0] != b'{' {
            let mut values = vec![];
            while self.at < end {
                values.push(self.value(item)?.0);
            }
            return Some(values.into());
        }
        let mut values = Map::new();
        while self.at < end {
            self.align(8)?;
            let (key, used) = self.value(&item[1..])?;
            let (value, _) = self.value(&item[1 + used..])?;
            values.insert(key.as_str().map_or_else(|| key.to_string(), String::from), value);
        }
        Some(values.into())
    }
}

/// Letters of the first type of a signature.
fn type_length(signature: &[u8]) -> Option<usize> {
    let (mut depth, mut at) = (0, 0);
    loop {
        match signature.get(at)? {
            b'(' | b'{' => depth += 1,
            b')' | b'}' => depth -= 1,
            _ => {}
        }
        at += 1;
        if depth == 0 && signature[at - 1] != b'a' {
            return Some(at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_call_is_read_as_it_was_written() {
        let mut body = vec![];
        put_text(&mut body, "año");
        put_text(&mut body, "");
        let bytes = write_call(["a.b", "/c", "d.e", "Do"], 7, "ss", &body);
        assert_eq!(message_length(&bytes).unwrap(), Some(bytes.len()));
        assert_eq!(message_length(&bytes[..15]).unwrap(), None);
        let message = read_message(&bytes).unwrap();
        assert_eq!((message.kind, message.serial, message.reply_to), (Kind::Call, 7, None));
        assert_eq!((message.member.as_str(), message.destination.as_str()), ("Do", "a.b"));
        assert_eq!(message.body, [json!("año"), json!("")]);
        for length in 16..bytes.len() {
            assert!(read_message(&bytes[..length]).is_none(), "{length}");
        }
    }

    #[test]
    fn dictionaries_and_nested_types() {
        // {"n": variant int64 5, "l": variant ["x"]} and then a byte
        let mut bytes = vec![0; 4];
        pad(&mut bytes, 8);
        put_text(&mut bytes, "n");
        put_signature(&mut bytes, "x");
        pad(&mut bytes, 8);
        bytes.extend(5i64.to_le_bytes());
        pad(&mut bytes, 8);
        put_text(&mut bytes, "l");
        put_signature(&mut bytes, "as");
        pad(&mut bytes, 4);
        bytes.extend(6u32.to_le_bytes());
        put_text(&mut bytes, "x");
        let length = bytes.len() as u32 - 8;
        bytes[..4].copy_from_slice(&length.to_le_bytes());
        bytes.push(9);
        let values = Reader { bytes: &bytes, at: 0 }.values(b"a{sv}y");
        assert_eq!(values, Some(vec![json!({"n": 5, "l": ["x"]}), json!(9)]));
    }

    #[test]
    fn lengths_of_types() {
        for (signature, length) in [("s", 1), ("as", 2), ("aas", 3), ("a{sv}i", 5), ("(ia(ss))u", 8)] {
            assert_eq!(type_length(signature.as_bytes()), Some(length), "{signature}");
        }
        assert_eq!(type_length(b"a"), None);
        assert_eq!(type_length(b"(i"), None);
    }
}
