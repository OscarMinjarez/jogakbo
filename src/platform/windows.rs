//! Windows, directly with its console functions.
use super::{is_closing, start_closing, write_out, ENTER, LEAVE};
use crate::lang::tr;
use std::ffi::c_void;
use std::time::{Duration, Instant};

type Handle = *mut c_void;

const STD_INPUT: u32 = -10i32 as u32;
const STD_OUTPUT: u32 = -11i32 as u32;
const STD_ERROR: u32 = -12i32 as u32;
const INHERIT: u32 = 1;
const VIRTUAL_TERMINAL_INPUT: u32 = 0x0200;
const EXTENDED_FLAGS: u32 = 0x0080;
const PROCESSED_OUTPUT: u32 = 0x0001;
const VIRTUAL_TERMINAL_OUTPUT: u32 = 0x0004;
const NO_AUTO_RETURN: u32 = 0x0008;
const WAIT_READY: u32 = 0;
const WAIT_TIMEOUT: u32 = 0x102;
const KEY_EVENT: u16 = 1;

/// INPUT_RECORD, seen as a key.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct InputRecord {
    kind: u16,
    is_down: i32,
    repeat: u16,
    key: u16,
    scan: u16,
    character: u16,
    control: u32,
}

/// CONSOLE_SCREEN_BUFFER_INFO; the window is left, top, right and bottom.
#[repr(C)]
#[derive(Default)]
struct BufferInfo {
    size: [i16; 2],
    cursor: [i16; 2],
    attributes: u16,
    window: [i16; 4],
    largest: [i16; 2],
}

#[link(name = "kernel32")]
extern "system" {
    fn GetStdHandle(which: u32) -> Handle;
    fn SetHandleInformation(object: Handle, which: u32, value: u32) -> i32;
    fn GetConsoleMode(console: Handle, mode: *mut u32) -> i32;
    fn SetConsoleMode(console: Handle, mode: u32) -> i32;
    fn GetConsoleScreenBufferInfo(console: Handle, info: *mut BufferInfo) -> i32;
    fn WaitForSingleObject(object: Handle, milliseconds: u32) -> u32;
    fn ReadConsoleInputW(console: Handle, records: *mut InputRecord, count: u32, read: *mut u32) -> i32;
    fn SetConsoleCtrlHandler(handler: extern "system" fn(u32) -> i32, add: i32) -> i32;
    fn GetDiskFreeSpaceExW(folder: *const u16, free: *mut u64, total: *mut u64, all: *mut u64) -> i32;
    fn GetLocalTime(time: *mut [u16; 8]);
    fn GetUserDefaultLocaleName(name: *mut u16, length: i32) -> i32;
}

fn input() -> Handle {
    unsafe { GetStdHandle(STD_INPUT) }
}

fn output() -> Handle {
    unsafe { GetStdHandle(STD_OUTPUT) }
}

/// What is started next does not keep the output of this program open: whoever reads it would wait
/// forever.
pub fn keep_output_private() {
    for which in [STD_INPUT, STD_OUTPUT, STD_ERROR] {
        unsafe { SetHandleInformation(GetStdHandle(which), INHERIT, 0) };
    }
}

/// Windows ends the program when this returns: gives the main thread time to finish.
extern "system" fn on_close(_: u32) -> i32 {
    start_closing();
    std::thread::sleep(Duration::from_secs(3));
    1
}

/// Console that understands escape codes; dropping it restores its state.
pub struct Terminal {
    input_mode: u32,
    output_mode: u32,
}

impl Terminal {
    pub fn open() -> Result<Terminal, String> {
        let (mut input_mode, mut output_mode) = (0, 0);
        unsafe {
            let is_console = GetConsoleMode(input(), &mut input_mode) != 0
                && GetConsoleMode(output(), &mut output_mode) != 0;
            if !is_console {
                return Err(tr("Open the dock in a terminal (over SSH, use ssh -t)").into());
            }
            // without line editing or handling of Ctrl+C
            SetConsoleMode(input(), VIRTUAL_TERMINAL_INPUT | EXTENDED_FLAGS);
            SetConsoleMode(
                output(),
                output_mode | PROCESSED_OUTPUT | VIRTUAL_TERMINAL_OUTPUT | NO_AUTO_RETURN,
            );
            SetConsoleCtrlHandler(on_close, 1);
        }
        write_out(ENTER);
        Ok(Terminal { input_mode, output_mode })
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        write_out(LEAVE);
        unsafe {
            SetConsoleMode(input(), self.input_mode);
            SetConsoleMode(output(), self.output_mode);
        }
    }
}

/// Columns and rows.
pub fn terminal_size() -> (usize, usize) {
    let mut info = BufferInfo::default();
    if unsafe { GetConsoleScreenBufferInfo(output(), &mut info) } == 0 {
        return (80, 24);
    }
    let [left, top, right, bottom] = info.window.map(i32::from);
    ((right - left + 1).max(1) as usize, (bottom - top + 1).max(1) as usize)
}

/// What was typed before the timeout; None if the terminal was closed.
pub fn read_keys(milliseconds: u64) -> Option<Vec<u8>> {
    let end = Instant::now() + Duration::from_millis(milliseconds);
    // focus and resize events also wake it up: then it keeps waiting
    loop {
        if is_closing() {
            return None;
        }
        let left = end.saturating_duration_since(Instant::now()).as_millis() as u32;
        match unsafe { WaitForSingleObject(input(), left) } {
            WAIT_READY => {}
            WAIT_TIMEOUT => return Some(vec![]),
            _ => return None,
        }
        let keys = read_records()?;
        if !keys.is_empty() {
            return Some(String::from_utf16_lossy(&keys).into_bytes());
        }
        if left == 0 {
            return Some(vec![]);
        }
    }
}

/// The characters of the keys that were pressed.
fn read_records() -> Option<Vec<u16>> {
    let mut records = [InputRecord::default(); 256];
    let mut count = 0;
    let result =
        unsafe { ReadConsoleInputW(input(), records.as_mut_ptr(), records.len() as u32, &mut count) };
    if result == 0 {
        return None;
    }
    let keys =
        records[..count as usize].iter().filter(|record| record.kind == KEY_EVENT && record.is_down != 0);
    Some(keys.map(|record| record.character).filter(|&character| character != 0).collect())
}

/// Day of the week, from Sunday, and minutes of the day.
pub fn local_clock(_: f64) -> (i64, i64) {
    const WEEKDAY: usize = 2;
    const HOUR: usize = 4;
    const MINUTE: usize = 5;
    let mut time = [0; 8];
    unsafe {
        GetLocalTime(&mut time);
    }
    (time[WEEKDAY] as i64, time[HOUR] as i64 * 60 + time[MINUTE] as i64)
}

/// Free and total bytes of the disk of a folder.
pub fn disk_space(folder: &str) -> Option<(u64, u64)> {
    let folder: Vec<u16> = folder.encode_utf16().chain([0]).collect();
    let (mut free, mut total) = (0, 0);
    let result = unsafe { GetDiskFreeSpaceExW(folder.as_ptr(), &mut free, &mut total, std::ptr::null_mut()) };
    (result != 0).then_some((free, total))
}

/// For example "es-MX".
pub fn language() -> Option<String> {
    let mut name = [0; 85];
    let length = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), name.len() as i32) };
    (length > 1).then(|| String::from_utf16_lossy(&name[..length as usize - 1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_that_windows_expects() {
        assert_eq!(std::mem::size_of::<InputRecord>(), 20);
        assert_eq!(std::mem::size_of::<BufferInfo>(), 22);
    }
}
