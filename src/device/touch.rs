//! The touch screen.
use super::framebuffer::{Framebuffer, GLASS_SIZE};
use crate::input::Input;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read};
use std::os::{fd::AsRawFd, unix::fs::OpenOptionsExt};
use std::path::Path;

const EVIOCGPROP: u32 = 0x8004_4509;
const EVIOCGABS: u32 = 0x8018_4540;
/// The bit of a device that is a screen, and not a pad.
const PROP_DIRECT: u8 = 1 << 1;

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;
const SYN_REPORT: u16 = 0;
const BTN_TOUCH: u16 = 0x14a;
const ABS_X: u16 = 0;
const ABS_Y: u16 = 1;

const EVENT_SIZE: usize = size_of::<libc::input_event>();

/// The least and the most that an axis can be.
type Range = (i64, i64);

pub struct TouchScreen {
    pub file: File,
    range_x: Range,
    range_y: Range,
    x: i64,
    y: i64,
    is_down: bool,
    was_down: bool,
}

impl TouchScreen {
    /// The first one there is.
    pub fn find() -> Option<TouchScreen> {
        let entries = fs::read_dir("/dev/input").ok()?.flatten();
        let is_event = |name: std::ffi::OsString| name.as_encoded_bytes().starts_with(b"event");
        entries.filter(|entry| is_event(entry.file_name())).find_map(|entry| TouchScreen::open(&entry.path()))
    }

    fn open(path: &Path) -> Option<TouchScreen> {
        let file = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path).ok()?;
        let mut properties = [0u8; 4];
        unsafe {
            libc::ioctl(file.as_raw_fd(), EVIOCGPROP as _, properties.as_mut_ptr());
        }
        if properties[0] & PROP_DIRECT == 0 {
            return None;
        }
        let (range_x, range_y) = (axis_range(&file, ABS_X)?, axis_range(&file, ABS_Y)?);
        Some(TouchScreen { file, range_x, range_y, x: 0, y: 0, is_down: false, was_down: false })
    }

    /// What was touched since the last time. None if the device is gone.
    pub fn read(&mut self, screen: &Framebuffer) -> Option<Vec<Input>> {
        let mut buffer = [0u8; EVENT_SIZE * 64];
        let mut inputs = vec![];
        loop {
            let count = match self.file.read(&mut buffer) {
                Ok(0) => return None,
                Ok(count) => count,
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Some(inputs),
                Err(_) => return None,
            };
            for event in buffer[..count].as_chunks::<EVENT_SIZE>().0 {
                inputs.extend(self.read_event(event, screen));
            }
        }
    }

    /// Each touch comes in pieces, until a report says that it is complete.
    fn read_event(&mut self, event: &[u8; EVENT_SIZE], screen: &Framebuffer) -> Option<Input> {
        // after the time: kind, code and value
        let [.., a, b, c, d, e, f, g, h] = *event;
        let (kind, code) = (u16::from_ne_bytes([a, b]), u16::from_ne_bytes([c, d]));
        let value = i32::from_ne_bytes([e, f, g, h]) as i64;
        match (kind, code) {
            (EV_ABS, ABS_X) => self.x = value,
            (EV_ABS, ABS_Y) => self.y = value,
            (EV_KEY, BTN_TOUCH) => self.is_down = value != 0,
            (EV_SYN, SYN_REPORT) => return self.report(screen),
            _ => {}
        }
        None
    }

    fn report(&mut self, screen: &Framebuffer) -> Option<Input> {
        let (x, y) = screen.point(fraction(self.x, self.range_x), fraction(self.y, self.range_y));
        let was_down = std::mem::replace(&mut self.was_down, self.is_down);
        match (was_down, self.is_down) {
            (false, true) => Some(Input::Press(x, y)),
            (true, true) => Some(Input::Drag(x, y)),
            (true, false) => Some(Input::Release(x, y)),
            (false, false) => None,
        }
    }
}

fn axis_range(file: &File, axis: u16) -> Option<Range> {
    let mut info = [0i32; 6]; // value, minimum, maximum...
    let result = unsafe { libc::ioctl(file.as_raw_fd(), (EVIOCGABS + axis as u32) as _, info.as_mut_ptr()) };
    (result == 0 && info[2] > info[1]).then_some((info[1] as i64, info[2] as i64))
}

/// Position in the glass, whatever its units are.
fn fraction(value: i64, (min, max): Range) -> i64 {
    (value - min).clamp(0, max - min) * GLASS_SIZE / (max - min + 1)
}
