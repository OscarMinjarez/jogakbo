//! A virtual console of Linux, so that its text does not cover the dock.
use crate::lang::fill;
use std::fs::{File, OpenOptions};
use std::os::{fd::AsRawFd, unix::fs::OpenOptionsExt};

const VT_GETSTATE: u32 = 0x5603;
const VT_ACTIVATE: u32 = 0x5606;
const VT_WAITACTIVE: u32 = 0x5607;
const KDSETMODE: u32 = 0x4B3A;
const KD_TEXT: i32 = 0;
const KD_GRAPHICS: i32 = 1;

/// Dropping it goes back to the previous one.
pub struct Console {
    terminal: File,
    number: i32,
    previous: i32,
}

impl Console {
    pub fn open(number: i32) -> Result<Console, String> {
        let path = format!("/dev/tty{number}");
        let terminal = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY)
            .open(&path)
            .map_err(|e| fill("Cannot open {}: {}", &[&path, &e]))?;
        let mut state = [0u16; 3];
        unsafe {
            libc::ioctl(terminal.as_raw_fd(), VT_GETSTATE as _, state.as_mut_ptr());
        }
        let active = state[0] as i32;
        let previous = if active == 0 || active == number { 1 } else { active };
        let console = Console { terminal, number, previous };
        console.request(VT_ACTIVATE, number);
        console.request(VT_WAITACTIVE, number);
        console.request(KDSETMODE, KD_GRAPHICS);
        Ok(console)
    }

    fn request(&self, what: u32, value: i32) {
        unsafe {
            libc::ioctl(self.terminal.as_raw_fd(), what as _, value);
        }
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        self.request(KDSETMODE, KD_TEXT);
        if self.number != self.previous {
            self.request(VT_ACTIVATE, self.previous);
        }
    }
}
