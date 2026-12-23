//! What differs between systems: the terminal, the local hour and the language.
pub use imp::*;
use std::{io::Write, sync::atomic::{AtomicBool, Ordering}};

/// The window was closed: whoever reads the keys ends, and everything is left as it was.
static CLOSING: AtomicBool = AtomicBool::new(false);

/// False if the terminal is gone.
pub fn write_out(t: &str) -> bool { let mut o = std::io::stdout().lock(); o.write_all(t.as_bytes()).and_then(|_| o.flush()).is_ok() }
const ENTER: &str = "\x1b[?1049h\x1b[?25l\x1b]0;Jogakbo\x07";
const LEAVE: &str = "\x1b[0m\x1b[?25h\x1b[?1049l";
/// A new blank screen: after a resize, clearing it leaves pieces of old images in some terminals.
pub const RENEW: &str = "\x1b[0m\x1b[?1049l\x1b[?1049h\x1b[?25l\x1b[2J";

#[cfg(unix)]
mod imp {
    use super::{write_out, Ordering, CLOSING, ENTER, LEAVE};
    use crate::lang::tr;
    use std::io::Read;

    extern "C" fn close(_: libc::c_int) { CLOSING.store(true, Ordering::Relaxed); }

    /// Terminal without echo or line buffering; dropping it restores its state.
    pub struct Terminal(libc::termios);
    impl Terminal {
        pub fn open() -> Result<Terminal, String> {
            unsafe {
                let mut t: libc::termios = std::mem::zeroed();
                if libc::isatty(1) == 0 || libc::tcgetattr(0, &mut t) != 0 { return Err(tr("Open the dock in a terminal (over SSH, use ssh -t)").into()); }
                let r = Terminal(t); t.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG); t.c_cc[libc::VMIN] = 1; t.c_cc[libc::VTIME] = 0;
                libc::tcsetattr(0, libc::TCSADRAIN, &t);
                for s in [libc::SIGHUP, libc::SIGTERM] { libc::signal(s, close as extern "C" fn(libc::c_int) as libc::sighandler_t); }
                write_out(ENTER); Ok(r)
            }
        }
    }
    impl Drop for Terminal {
        fn drop(&mut self) { write_out(LEAVE); unsafe { libc::tcsetattr(0, libc::TCSADRAIN, &self.0); } }
    }
    /// Columns and rows.
    pub fn term_size() -> (usize, usize) {
        let mut v: libc::winsize = unsafe { std::mem::zeroed() }; unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut v); }
        if v.ws_col == 0 || v.ws_row == 0 { (80, 24) } else { (v.ws_col as usize, v.ws_row as usize) }
    }
    /// True if there is something to read before the timeout.
    pub fn input_ready(ms: u64) -> bool {
        let mut p = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
        unsafe { libc::poll(&mut p, 1, ms as i32) > 0 }
    }
    /// Keys pressed before the timeout; None if the input was closed.
    pub fn keys(ms: u64) -> Option<Vec<u8>> {
        if !input_ready(ms) { return (!CLOSING.load(Ordering::Relaxed)).then(Vec::new); }
        let mut b = [0; 256]; let n = std::io::stdin().read(&mut b).ok().filter(|&n| n > 0)?; Some(b[..n].to_vec())
    }
    pub fn local_hour(now: f64) -> i64 {
        unsafe { let mut t: libc::tm = std::mem::zeroed(); libc::localtime_r(&(now as _), &mut t); t.tm_hour as i64 }
    }
    pub fn language() -> Option<String> { None }
}

#[cfg(windows)]
mod imp {
    use super::{write_out, Ordering, CLOSING, ENTER, LEAVE};
    use crate::lang::tr;
    use std::{ffi::c_void, time::{Duration, Instant}};

    type Handle = *mut c_void;
    #[repr(C)] #[derive(Clone, Copy)]
    struct Record { kind: u16, down: i32, repeat: u16, key: u16, scan: u16, unit: u16, control: u32 } // INPUT_RECORD seen as a key
    #[repr(C)] #[derive(Default)]
    struct Buffer { size: [i16; 2], cursor: [i16; 2], attributes: u16, window: [i16; 4], largest: [i16; 2] } // CONSOLE_SCREEN_BUFFER_INFO
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(which: u32) -> Handle;
        fn GetConsoleMode(h: Handle, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: Handle, mode: u32) -> i32;
        fn GetConsoleScreenBufferInfo(h: Handle, info: *mut Buffer) -> i32;
        fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
        fn ReadConsoleInputW(h: Handle, r: *mut Record, n: u32, read: *mut u32) -> i32;
        fn SetConsoleCtrlHandler(f: extern "system" fn(u32) -> i32, add: i32) -> i32;
        fn GetLocalTime(t: *mut [u16; 8]);
        fn GetUserDefaultLocaleName(name: *mut u16, n: i32) -> i32;
    }
    fn input() -> Handle { unsafe { GetStdHandle(-10i32 as u32) } }
    fn output() -> Handle { unsafe { GetStdHandle(-11i32 as u32) } }

    /// Windows ends the program when this returns: gives the main thread time to finish.
    extern "system" fn close(_: u32) -> i32 { CLOSING.store(true, Ordering::Relaxed); std::thread::sleep(Duration::from_secs(3)); 1 }

    /// Console that understands escape codes; dropping it restores its state.
    pub struct Terminal { input: u32, output: u32 }
    impl Terminal {
        pub fn open() -> Result<Terminal, String> {
            let mut t = Terminal { input: 0, output: 0 };
            unsafe {
                if GetConsoleMode(input(), &mut t.input) == 0 || GetConsoleMode(output(), &mut t.output) == 0 { std::mem::forget(t); return Err(tr("Open the dock in a terminal (over SSH, use ssh -t)").into()); }
                SetConsoleMode(input(), 0x0200 | 0x0080);           // escape codes in, no line editing or Ctrl+C handling
                SetConsoleMode(output(), t.output | 0x0001 | 0x0004 | 0x0008); // escape codes out
            }
            unsafe { SetConsoleCtrlHandler(close, 1); }
            write_out(ENTER); Ok(t)
        }
    }
    impl Drop for Terminal {
        fn drop(&mut self) { write_out(LEAVE); unsafe { SetConsoleMode(input(), self.input); SetConsoleMode(output(), self.output); } }
    }
    /// Columns and rows.
    pub fn term_size() -> (usize, usize) {
        let mut b = Buffer::default();
        if unsafe { GetConsoleScreenBufferInfo(output(), &mut b) } == 0 { return (80, 24); }
        let n = |a: i16, z: i16| (z as i32 - a as i32 + 1).max(1) as usize;
        (n(b.window[0], b.window[2]), n(b.window[1], b.window[3]))
    }
    /// Keys pressed before the timeout; None if the input was closed.
    pub fn keys(ms: u64) -> Option<Vec<u8>> {
        let end = Instant::now() + Duration::from_millis(ms);
        loop { // focus and resize events also wake it up: keep waiting
            if CLOSING.load(Ordering::Relaxed) { return None; }
            let left = end.saturating_duration_since(Instant::now()).as_millis() as u32;
            match unsafe { WaitForSingleObject(input(), left) } { 0 => {} 0x102 => return Some(vec![]), _ => return None }
            let mut r = [Record { kind: 0, down: 0, repeat: 0, key: 0, scan: 0, unit: 0, control: 0 }; 64]; let mut n = 0;
            if unsafe { ReadConsoleInputW(input(), r.as_mut_ptr(), r.len() as u32, &mut n) } == 0 { return None; }
            let u: Vec<u16> = r[..n as usize].iter().filter(|r| r.kind == 1 && r.down != 0 && r.unit != 0).map(|r| r.unit).collect();
            if !u.is_empty() { return Some(String::from_utf16_lossy(&u).into_bytes()); }
            if left == 0 { return Some(vec![]); }
        }
    }
    pub fn local_hour(_: f64) -> i64 { let mut t = [0; 8]; unsafe { GetLocalTime(&mut t); } t[4] as i64 }
    /// For example "es-MX".
    pub fn language() -> Option<String> {
        let mut b = [0; 85]; let n = unsafe { GetUserDefaultLocaleName(b.as_mut_ptr(), b.len() as i32) };
        (n > 1).then(|| String::from_utf16_lossy(&b[..n as usize - 1]))
    }
    #[cfg(test)]
    mod tests {
        #[test]
        fn windows_layouts() { assert_eq!((std::mem::size_of::<super::Record>(), std::mem::size_of::<super::Buffer>()), (20, 22)); }
    }
}
