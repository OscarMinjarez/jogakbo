//! The device that receives the data, kept in device.txt. claude-hook.sh reads it too.
use crate::computer::user_dir;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::{fs, io};

#[derive(Clone, PartialEq, Debug)]
pub struct Device {
    /// user@ip
    pub address: String,
    /// The name its key has in known_hosts, if it is no longer its address.
    pub key: Option<String>,
}

impl Device {
    /// Nothing that ssh could take as an option.
    pub fn new(address: &str) -> Option<Device> {
        let has_user = address.split_once('@').is_some_and(|(user, host)| is_name(user) && is_name(host));
        has_user.then(|| Device { address: address.into(), key: None })
    }

    /// The one of the last time.
    pub fn load() -> Option<Device> {
        Device::parse(&fs::read_to_string(path()).ok()?)
    }

    pub fn save(&self) -> io::Result<()> {
        fs::create_dir_all(user_dir())?;
        fs::write(path(), self.to_text())
    }

    /// The same device in another place: it must have the same key.
    pub fn moved_to(&self, ip: Ipv4Addr) -> Device {
        let key = self.key.clone().unwrap_or_else(|| self.host().into());
        Device { address: format!("{}@{ip}", self.user()), key: Some(key) }
    }

    pub fn user(&self) -> &str {
        self.address.split_once('@').map_or("", |(user, _)| user)
    }

    pub fn host(&self) -> &str {
        self.address.split_once('@').map_or("", |(_, host)| host)
    }

    fn parse(text: &str) -> Option<Device> {
        let mut lines = text.lines().map(str::trim);
        let device = Device::new(lines.next()?)?;
        let key = lines.next().filter(|key| is_name(key)).map(String::from);
        Some(Device { key, ..device })
    }

    fn to_text(&self) -> String {
        let key = self.key.as_ref().map_or(String::new(), |key| format!("{key}\n"));
        format!("{}\n{key}", self.address)
    }
}

fn path() -> PathBuf {
    user_dir().join("device.txt")
}

fn is_name(text: &str) -> bool {
    let is_valid = |byte: u8| byte.is_ascii_alphanumeric() || b".-_:".contains(&byte);
    !text.is_empty() && !text.starts_with('-') && text.bytes().all(is_valid)
}

#[test]
fn addresses() {
    assert!(Device::new("ana@192.168.1.20").is_some() && Device::new("ana@fe80::1").is_some());
    for wrong in ["-oProxyCommand=x@y", "ana@host;ls", "host", "ana@", "@host", "ana@-x", ""] {
        assert_eq!(Device::new(wrong), None, "{wrong}");
    }
}

#[test]
fn moves() {
    let device = Device::parse("ana@192.168.1.20\r\n").unwrap();
    let moved = device.moved_to([192, 168, 1, 31].into()).moved_to([192, 168, 1, 40].into());
    assert_eq!(moved.to_text(), "ana@192.168.1.40\n192.168.1.20\n");
    assert_eq!(Device::parse(&moved.to_text()), Some(moved));
}
