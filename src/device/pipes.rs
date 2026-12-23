//! How the service talks with the other programs of the device:
//! - whoever looks at the dock in a terminal sends what is touched there;
//! - the service leaves what the PC has to do, and the connection of the PC takes it.
use crate::input::Command;
use crate::RUN;
use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::thread;

pub const TOUCHES: &str = "/run/jogakbo/.touch";
const COMMANDS: &str = "/run/jogakbo/.asked";
/// For the owner and the group of the folder.
const PERMISSIONS: libc::mode_t = 0o660;

/// None if nobody is reading.
pub fn open_for_writing(path: &str) -> Option<File> {
    let flags = libc::O_NONBLOCK | libc::O_NOFOLLOW;
    let file = OpenOptions::new().write(true).custom_flags(flags).open(path).ok()?;
    file.metadata().is_ok_and(|metadata| metadata.file_type().is_fifo()).then_some(file)
}

/// Creates it if needed. It is also opened to write, so that it never ends.
pub fn open_for_reading(path: &str, flags: i32) -> Option<File> {
    create(path);
    OpenOptions::new().read(true).write(true).custom_flags(flags).open(path).ok()
}

fn create(path: &str) {
    if fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_fifo()) {
        return;
    }
    let _ = fs::remove_file(path);
    let folder = Path::new(path).parent().and_then(|folder| fs::metadata(folder).ok());
    let same_user = libc::uid_t::MAX;
    let group = folder.map_or(libc::gid_t::MAX, |folder| folder.gid());
    let Ok(path) = CString::new(path) else { return };
    unsafe {
        libc::mkfifo(path.as_ptr(), PERMISSIONS);
        libc::chown(path.as_ptr(), same_user, group);
        libc::chmod(path.as_ptr(), PERMISSIONS);
    }
}

/// To the PC, if it is connected. Of several levels in a row, only the last one matters.
pub fn ask_the_pc(mut commands: Vec<Command>) {
    let last = commands.last().cloned();
    commands.retain(|command| !matches!(command, Command::Level(..)) || Some(command) == last.as_ref());
    if commands.is_empty() {
        return;
    }
    let lines: String = commands.iter().map(Command::to_line).collect();
    if let Some(mut pipe) = open_for_writing(COMMANDS) {
        let _ = pipe.write_all(lines.as_bytes());
    }
}

/// While the PC is connected, writes in its connection what it has to do.
pub fn send_commands_back(run: &Path) {
    if run != Path::new(RUN) {
        return;
    }
    let Some(pipe) = open_for_reading(COMMANDS, 0) else { return };
    thread::spawn(move || {
        for line in BufReader::new(pipe).lines().map_while(Result::ok) {
            let mut output = io::stdout().lock();
            if writeln!(output, "{line}").and_then(|_| output.flush()).is_err() {
                return;
            }
        }
    });
}
