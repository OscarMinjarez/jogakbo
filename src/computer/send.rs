//! send: the data of this PC goes to the dock of another device over SSH, and what is touched
//! there comes back.
use super::apps::Apps;
use super::feeder::Feeder;
use super::mixer::Mixer;
use super::user_dir;
use crate::connect::{find_again, ssh_to, Device, Lock, BACKGROUND};
use crate::lang::tr;
use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const RETRY: Duration = Duration::from_secs(15);
const CHECK: Duration = Duration::from_secs(5);
const KINDS: [&str; 8] = ["photo", "weather", "pc", "apps", "messages", "volumes", "mic", "beat"];
/// A connection that ends before this did not work.
const WORKED: Duration = Duration::from_secs(20);
/// After so many, the device may have another address.
const FAILURES_TO_SEARCH: u32 = 2;
const SEARCH_AGAIN: Duration = Duration::from_secs(60);
const USAGE: &str = "jogakbo connect, jogakbo send user@ip";
const REMOTE_PROGRAM: &str = "/opt/jogakbo/feed-in";

/// option: the device, or that it is in the background. Without a device, the one of the last time.
pub fn send(option: Option<&str>) -> Result<(), String> {
    let error = |e: io::Error| e.to_string();
    let is_hidden = option == Some(BACKGROUND);
    if let Some(address) = option.filter(|_| !is_hidden) {
        Device::new(address).ok_or(USAGE)?.save().map_err(error)?;
    }
    let device = Device::load().ok_or(USAGE)?;
    let lock = Lock::take().map_err(error)?.ok_or(tr("Already sending"))?;
    Sending::new(user_dir(), device).run(|| lock.must_stop() || is_hidden && lock.is_outdated());
    if !lock.must_stop() {
        lock.restart().map_err(error)?;
    }
    Ok(())
}

struct Sending {
    dir: PathBuf,
    device: Device,
    mixer: Arc<Mixer>,
    apps: Arc<Apps>,
    feeder: Option<Feeder>,
    connection: Option<Child>,
    retry_at: Instant,
    connected_at: Instant,
    /// Connections in a row that did not work.
    failures: u32,
    search_at: Instant,
    /// The last line of each kind, for when the connection starts again.
    last_lines: BTreeMap<&'static str, String>,
    lines: Receiver<String>,
    line_sender: Sender<String>,
}

impl Sending {
    fn new(dir: PathBuf, device: Device) -> Sending {
        let (line_sender, lines) = channel();
        let to_lines = || {
            let lines = line_sender.clone();
            move |line: &str| {
                let _ = lines.send(line.to_string());
            }
        };
        let (mixer, apps) = (Mixer::start(to_lines()), Apps::start(to_lines()));
        #[cfg(windows)]
        super::rhythm::start(to_lines());
        Sending {
            dir,
            device,
            mixer: Arc::new(mixer),
            apps: Arc::new(apps),
            feeder: None,
            connection: None,
            retry_at: Instant::now(),
            connected_at: Instant::now(),
            failures: 0,
            search_at: Instant::now(),
            last_lines: BTreeMap::new(),
            lines,
            line_sender,
        }
    }

    fn run(mut self, must_end: impl Fn() -> bool) {
        while !must_end() {
            self.keep_feeder();
            let Ok(line) = self.lines.recv_timeout(CHECK) else { continue };
            let kind = kind_of(&line);
            self.last_lines.insert(kind, line);
            if self.keep_connection() {
                self.write(&self.last_lines.values().map(String::as_str).collect::<String>());
            } else {
                self.write(&self.last_lines[kind].clone());
            }
        }
    }

    fn keep_feeder(&mut self) {
        if self.feeder.as_mut().is_some_and(Feeder::is_running) {
            return;
        }
        self.feeder = Feeder::start(&self.dir).map(|(feeder, output)| {
            let lines = self.line_sender.clone();
            for_each_line(output, move |line| lines.send(line + "\n").is_ok());
            feeder
        });
    }

    /// True if it has just been opened.
    fn keep_connection(&mut self) -> bool {
        if self.connection.as_mut().is_some_and(|ssh| !matches!(ssh.try_wait(), Ok(None))) {
            self.disconnect();
        }
        if self.connection.is_some() || Instant::now() < self.retry_at {
            return false;
        }
        if self.failures >= FAILURES_TO_SEARCH && Instant::now() >= self.search_at {
            self.search();
        }
        self.retry_at = Instant::now() + RETRY;
        self.connected_at = Instant::now();
        self.connection = self.connect();
        self.connection.is_some()
    }

    fn disconnect(&mut self) {
        let Some(mut ssh) = self.connection.take() else { return };
        let _ = ssh.kill();
        let _ = ssh.wait();
        self.failures = if self.connected_at.elapsed() < WORKED { self.failures + 1 } else { 0 };
    }

    /// Routers may give the device another address.
    fn search(&mut self) {
        self.search_at = Instant::now() + SEARCH_AGAIN;
        if let Some(device) = find_again(&self.device) {
            let _ = device.save();
            self.device = device;
            self.failures = 0;
        }
    }

    fn connect(&self) -> Option<Child> {
        let mut ssh = ssh_to(&self.device, REMOTE_PROGRAM)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let (mixer, apps) = (self.mixer.clone(), self.apps.clone());
        for_each_line(ssh.stdout.take()?, move |line| {
            if let Some(command) = crate::input::Command::from_line(&line) {
                super::obey(command, &mixer, &apps);
            }
            true
        });
        Some(ssh)
    }

    fn write(&mut self, text: &str) {
        let Some(ssh) = &mut self.connection else { return };
        let Some(input) = &mut ssh.stdin else { return };
        if input.write_all(text.as_bytes()).and_then(|_| input.flush()).is_err() {
            self.disconnect();
        }
    }
}

impl Drop for Sending {
    fn drop(&mut self) {
        self.disconnect();
    }
}

/// What a line is about. Music has no name of its own.
fn kind_of(line: &str) -> &'static str {
    KINDS.into_iter().find(|kind| line.starts_with(&format!("{{\"{kind}\""))).unwrap_or("music")
}

/// Reads in another thread, until the end or until it returns false.
fn for_each_line(
    source: impl Read + Send + 'static,
    mut action: impl FnMut(String) -> bool + Send + 'static,
) {
    thread::spawn(move || {
        for line in BufReader::new(source).lines().map_while(Result::ok) {
            if !action(line) {
                return;
            }
        }
    });
}
