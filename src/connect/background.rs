//! Sending without a window: it starts with the session, and by itself again if there is a new
//! version.
use super::{startup, Device};
use crate::computer::user_dir;
use crate::lang::{fill, tr};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime};
use std::{env, io};

/// Says that nobody is looking at a terminal: jogakbo send --background
pub const BACKGROUND: &str = "--background";
const LONGEST_CHECK: Duration = Duration::from_secs(1);
const LONGEST_START: Duration = Duration::from_secs(5);
const LONGEST_STOP: Duration = Duration::from_secs(25);

/// Only one at a time: it lasts as long as the file is open.
pub struct Lock {
    _file: File,
    program: PathBuf,
    /// When the program was changed for the last time.
    version: Option<SystemTime>,
}

impl Lock {
    /// None if another one is sending.
    pub fn take() -> io::Result<Option<Lock>> {
        fs::create_dir_all(user_dir())?;
        let file = File::create(user_dir().join("send.lock"))?;
        // somebody may be only checking whether it is taken
        if !wait_until(LONGEST_CHECK, || file.try_lock().is_ok()) {
            return Ok(None);
        }
        let _ = fs::remove_file(stop_file());
        let program = env::current_exe()?;
        Ok(Some(Lock { _file: file, version: changed_at(&program), program }))
    }

    /// Somebody asked to end it.
    pub fn must_stop(&self) -> bool {
        stop_file().exists()
    }

    /// There is another version in the place of this one.
    pub fn is_outdated(&self) -> bool {
        // while it is being replaced there is none
        changed_at(&self.program).is_some_and(|now| Some(now) != self.version)
    }

    /// Leaves its place to the new version.
    pub fn restart(self) -> io::Result<()> {
        let program = self.program.clone();
        drop(self);
        start(&program)
    }
}

/// auto: whether it sends by itself, or changes it.
pub fn auto(option: Option<&str>) -> Result<(), String> {
    match option {
        Some("on") => turn_on()?,
        Some("off") => {
            startup::remove().map_err(|e| e.to_string())?;
            stop()?;
        }
        None => {}
        Some(_) => return Err("jogakbo auto [on|off]".into()),
    }
    print_state();
    Ok(())
}

/// Sends from now on, and each time the session starts.
pub fn turn_on() -> Result<(), String> {
    if Device::load().is_none() {
        return Err(tr("No device yet: jogakbo connect").into());
    }
    let error = |e: io::Error| e.to_string();
    let program = env::current_exe().map_err(error)?;
    startup::add(&program).map_err(error)?;
    if !is_sending() {
        start(&program).map_err(error)?;
        wait_until(LONGEST_START, is_sending);
    }
    Ok(())
}

/// When a dock is opened: somebody may have closed what sends.
pub fn keep_sending() {
    if startup::is_on() && Device::load().is_some() && !is_sending() {
        let _ = env::current_exe().and_then(|program| start(&program));
    }
}

pub fn stop() -> Result<(), String> {
    if !is_sending() {
        return Ok(());
    }
    fs::write(stop_file(), "").map_err(|e| e.to_string())?;
    let has_ended = wait_until(LONGEST_STOP, || !is_sending());
    let _ = fs::remove_file(stop_file());
    if has_ended {
        Ok(())
    } else {
        Err(tr("It does not stop: end jogakbo by hand").into())
    }
}

/// False if the time ends first.
fn wait_until(longest: Duration, is_ready: impl Fn() -> bool) -> bool {
    let end = Instant::now() + longest;
    while !is_ready() {
        if Instant::now() > end {
            return false;
        }
        thread::sleep(Duration::from_millis(200));
    }
    true
}

fn print_state() {
    let device = Device::load().map_or("-".into(), |device| device.address);
    println!("{}", fill("Device: {}", &[&device]));
    println!("{}", if is_sending() { tr("Sending now") } else { tr("Not sending now") });
    println!(
        "{}",
        if startup::is_on() { tr("Starts with the PC") } else { tr("Does not start with the PC") }
    );
}

fn is_sending() -> bool {
    File::create(user_dir().join("send.lock")).is_ok_and(|file| file.try_lock().is_err())
}

fn stop_file() -> PathBuf {
    user_dir().join("send.stop")
}

fn changed_at(program: &Path) -> Option<SystemTime> {
    fs::metadata(program).and_then(|data| data.modified()).ok()
}

/// It stays when the terminal is closed.
fn start(program: &Path) -> io::Result<()> {
    let mut command = Command::new(program);
    command.args(["send", BACKGROUND]).current_dir(user_dir());
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        crate::platform::keep_output_private();
        std::os::windows::process::CommandExt::creation_flags(&mut command, crate::computer::NO_WINDOW);
    }
    #[cfg(unix)]
    unsafe {
        std::os::unix::process::CommandExt::pre_exec(&mut command, || {
            libc::setsid();
            Ok(())
        });
    }
    command.spawn().map(drop)
}
