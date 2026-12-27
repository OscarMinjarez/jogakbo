//! send: the data of this PC goes to the dock of another device over SSH, and what is touched
//! there comes back.
use super::feeder::Feeder;
use super::mixer::Mixer;
use super::user_dir;
use crate::lang::tr;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const RETRY: Duration = Duration::from_secs(15);
const CHECK: Duration = Duration::from_secs(5);
const KINDS: [&str; 6] = ["photo", "weather", "pc", "messages", "volumes", "mic"];
const SSH_OPTIONS: [&str; 9] = [
    "-T",
    "-o",
    "BatchMode=yes",
    "-o",
    "ConnectTimeout=5",
    "-o",
    "ServerAliveInterval=10",
    "-o",
    "ServerAliveCountMax=2",
];
const REMOTE_PROGRAM: &str = "/opt/jogakbo/feed-in";

/// Without a device, the one of the last time.
pub fn send(device: Option<&str>) -> Result<(), String> {
    let dir = user_dir();
    let error = |e: io::Error| e.to_string();
    fs::create_dir_all(&dir).map_err(error)?;
    let device = remember_device(&dir, device).map_err(error)?;
    if !is_device(&device) {
        return Err("jogakbo send user@ip".into());
    }
    // only one at a time: it lasts as long as the file is open
    let lock = File::create(dir.join("send.lock")).map_err(error)?;
    if lock.try_lock().is_err() {
        return Err(tr("Already sending").into());
    }
    Sending::new(dir, device).run()
}

fn remember_device(dir: &Path, device: Option<&str>) -> io::Result<String> {
    let path = dir.join("device.txt");
    if let Some(device) = device {
        fs::write(&path, format!("{device}\n"))?;
    }
    Ok(fs::read_to_string(path).unwrap_or_default().trim().to_string())
}

/// "user@ip", without anything that ssh could take as an option.
fn is_device(text: &str) -> bool {
    let is_valid = |byte: u8| byte.is_ascii_alphanumeric() || b"@.-_:".contains(&byte);
    text.contains('@') && !text.starts_with('-') && text.bytes().all(is_valid)
}

struct Sending {
    dir: PathBuf,
    device: String,
    mixer: Arc<Mixer>,
    feeder: Option<Feeder>,
    connection: Option<Child>,
    retry_at: Instant,
    /// The last line of each kind, for when the connection starts again.
    last_lines: BTreeMap<&'static str, String>,
    lines: Receiver<String>,
    line_sender: Sender<String>,
}

impl Sending {
    fn new(dir: PathBuf, device: String) -> Sending {
        let (line_sender, lines) = channel();
        let to_lines = line_sender.clone();
        let mixer = Mixer::start(move |line| {
            let _ = to_lines.send(line.to_string());
        });
        Sending {
            dir,
            device,
            mixer: Arc::new(mixer),
            feeder: None,
            connection: None,
            retry_at: Instant::now(),
            last_lines: BTreeMap::new(),
            lines,
            line_sender,
        }
    }

    fn run(mut self) -> ! {
        loop {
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
            self.connection = None;
        }
        if self.connection.is_some() || Instant::now() < self.retry_at {
            return false;
        }
        self.retry_at = Instant::now() + RETRY;
        self.connection = self.connect();
        self.connection.is_some()
    }

    fn connect(&self) -> Option<Child> {
        let mut ssh = ssh()?
            .args(SSH_OPTIONS)
            .args([&self.device, REMOTE_PROGRAM])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mixer = self.mixer.clone();
        for_each_line(ssh.stdout.take()?, move |line| {
            if let Some(command) = crate::input::Command::from_line(&line) {
                super::obey(command, &mixer);
            }
            true
        });
        Some(ssh)
    }

    fn write(&mut self, text: &str) {
        let Some(ssh) = &mut self.connection else { return };
        let Some(input) = &mut ssh.stdin else { return };
        if input.write_all(text.as_bytes()).and_then(|_| input.flush()).is_err() {
            let _ = ssh.kill();
            let _ = ssh.wait();
            self.connection = None;
        }
    }
}

#[cfg(windows)]
fn ssh() -> Option<Command> {
    let program = Path::new(&std::env::var_os("SystemRoot")?).join(r"System32\OpenSSH\ssh.exe");
    let mut ssh = Command::new(program);
    std::os::windows::process::CommandExt::creation_flags(&mut ssh, super::NO_WINDOW);
    Some(ssh)
}

#[cfg(target_os = "linux")]
fn ssh() -> Option<Command> {
    Some(Command::new("ssh"))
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

#[test]
fn devices() {
    assert!(is_device("ana@192.168.1.20") && is_device("ana@fe80::1"));
    assert!(!is_device("-oProxyCommand=x@y") && !is_device("ana@host;ls") && !is_device("host"));
}
