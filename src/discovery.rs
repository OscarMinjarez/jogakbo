//! What a PC and a dock say to find each other in the same network: the PC asks everybody at once,
//! and each dock answers with its name.
use std::net::Ipv4Addr;

pub const PORT: u16 = 48651;
pub const QUESTION: &[u8] = b"jogakbo?";
const ANSWER: &str = "jogakbo ";
const MAX_NAME: usize = 63;

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn answer(name: &str) -> String {
    format!("{ANSWER}{}", clean(name))
}

/// The name of the dock. None if somebody else answered.
#[cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code))]
pub fn read_answer(data: &[u8]) -> Option<String> {
    let name = clean(std::str::from_utf8(data).ok()?.strip_prefix(ANSWER)?);
    (!name.is_empty()).then_some(name)
}

/// Docks are only for the home or the office, never for the Internet.
pub fn is_near(address: Ipv4Addr) -> bool {
    address.is_private() || address.is_link_local() || address.is_loopback()
}

/// It comes from the network and is shown in a terminal.
fn clean(name: &str) -> String {
    let is_valid = |letter: &char| letter.is_ascii_alphanumeric() || "-_.".contains(*letter);
    name.chars().filter(is_valid).take(MAX_NAME).collect()
}

#[test]
fn answers() {
    assert_eq!(read_answer(answer("my-tablet\n").as_bytes()).unwrap(), "my-tablet");
    assert_eq!(read_answer(b"jogakbo \x1b[2Jbad").unwrap(), "2Jbad");
    for wrong in [&b"jogakbo "[..], b"other tablet", b"\xff", b""] {
        assert_eq!(read_answer(wrong), None);
    }
    assert!(is_near([192, 168, 1, 2].into()) && !is_near([8, 8, 8, 8].into()));
}
