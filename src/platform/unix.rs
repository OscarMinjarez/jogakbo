//! Linux and macOS.
use super::{is_closing, start_closing, write_out, ENTER, LEAVE};
use crate::lang::tr;
use std::io::Read;

extern "C" fn on_signal(_: libc::c_int) {
    start_closing();
}

/// Terminal without echo or line buffering; dropping it restores its state.
pub struct Terminal {
    previous: libc::termios,
}

impl Terminal {
    pub fn open() -> Result<Terminal, String> {
        unsafe {
            let mut previous: libc::termios = std::mem::zeroed();
            if libc::isatty(1) == 0 || libc::tcgetattr(0, &mut previous) != 0 {
                return Err(tr("Open the dock in a terminal (over SSH, use ssh -t)").into());
            }
            let mut raw = previous;
            raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
            raw.c_cc[libc::VMIN] = 1;
            raw.c_cc[libc::VTIME] = 0;
            libc::tcsetattr(0, libc::TCSADRAIN, &raw);
            for signal in [libc::SIGHUP, libc::SIGTERM] {
                libc::signal(signal, on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t);
            }
            write_out(ENTER);
            Ok(Terminal { previous })
        }
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        write_out(LEAVE);
        unsafe {
            libc::tcsetattr(0, libc::TCSADRAIN, &self.previous);
        }
    }
}

/// Columns and rows.
pub fn terminal_size() -> (usize, usize) {
    let mut size: libc::winsize = unsafe { std::mem::zeroed() };
    unsafe {
        libc::ioctl(1, libc::TIOCGWINSZ, &mut size);
    }
    if size.ws_col == 0 || size.ws_row == 0 {
        return (80, 24);
    }
    (size.ws_col as usize, size.ws_row as usize)
}

/// True if there is something to read before the timeout.
pub fn input_ready(milliseconds: u64) -> bool {
    let mut input = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
    unsafe { libc::poll(&mut input, 1, milliseconds as i32) > 0 }
}

/// What was typed before the timeout; None if the terminal was closed.
pub fn read_keys(milliseconds: u64) -> Option<Vec<u8>> {
    if !input_ready(milliseconds) {
        return (!is_closing()).then(Vec::new);
    }
    let mut buffer = [0; 4096];
    let count = std::io::stdin().read(&mut buffer).ok().filter(|&count| count > 0)?;
    Some(buffer[..count].to_vec())
}

/// Day of the week, from Sunday, and minutes of the day.
pub fn local_clock(now: f64) -> (i64, i64) {
    let time = local_time(now);
    (time.tm_wday as i64, time.tm_hour as i64 * 60 + time.tm_min as i64)
}

/// Free and total bytes of the disk of a folder.
pub fn disk_space(folder: &str) -> Option<(u64, u64)> {
    let folder = std::ffi::CString::new(folder).ok()?;
    unsafe {
        let mut disk: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(folder.as_ptr(), &mut disk) != 0 {
            return None;
        }
        #[allow(clippy::unnecessary_cast)] // their size depends on the system
        let (block, free, total) = (disk.f_frsize as u64, disk.f_bavail as u64, disk.f_blocks as u64);
        Some((free * block, total * block))
    }
}

/// Seconds of difference with UTC.
#[cfg(target_os = "linux")]
pub fn utc_offset(now: f64) -> i64 {
    #[allow(clippy::useless_conversion)] // on 32 bits it is shorter
    i64::from(local_time(now).tm_gmtoff)
}

fn local_time(now: f64) -> libc::tm {
    unsafe {
        let mut time: libc::tm = std::mem::zeroed();
        libc::localtime_r(&(now as _), &mut time);
        time
    }
}

/// Only known from the environment.
pub fn language() -> Option<String> {
    None
}
