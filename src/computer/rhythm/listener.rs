//! Reads how loud the program that plays is, in its own thread.
use super::{Rhythm, RATE};
use crate::computer::mixer::Programs;
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

const READ: Duration = Duration::from_millis(1000 / RATE as u64);
/// How often the programs that sound are looked for.
const FIND: Duration = Duration::from_secs(2);
/// After this much silence, nothing plays: it starts again with the next song.
const SILENCE: Duration = Duration::from_secs(3);
/// If the PC was asleep, what was missed does not count.
const LONGEST_GAP: u32 = RATE as u32;

/// output receives a line many times per second, while something plays.
pub fn start(output: impl FnMut(&str) + Send + 'static) {
    thread::spawn(move || {
        if unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok() {
            work(output);
        }
    });
}

fn work(mut output: impl FnMut(&str)) {
    let mut programs = Programs::default();
    loop {
        let meters = programs.playing_meters();
        if loudest(&meters) > 0.0 {
            follow(&mut programs, meters, &mut output);
        } else {
            thread::sleep(FIND);
        }
    }
}

/// Until it stops sounding.
fn follow(programs: &mut Programs, mut meters: Vec<IAudioMeterInformation>, output: &mut impl FnMut(&str)) {
    let mut rhythm = Rhythm::default();
    let (mut next_read, mut find_at, mut sounded_at) =
        (Instant::now(), Instant::now() + FIND, Instant::now());
    while sounded_at.elapsed() < SILENCE {
        let peak = loudest(&meters);
        if peak > 0.0 {
            sounded_at = Instant::now();
        }
        // those that it had no time for were like this one
        let late = next_read.elapsed().as_micros() / READ.as_micros();
        for _ in 0..=late.min(LONGEST_GAP.into()) {
            if let Some(line) = rhythm.hear(peak) {
                output(&line);
            }
        }
        next_read += READ * (late as u32 + 1);
        if Instant::now() >= find_at {
            meters = programs.playing_meters();
            find_at = Instant::now() + FIND;
        }
        thread::sleep(next_read.saturating_duration_since(Instant::now()));
    }
}

fn loudest(meters: &[IAudioMeterInformation]) -> f32 {
    meters.iter().filter_map(|meter| unsafe { meter.GetPeakValue().ok() }).fold(0.0, f32::max)
}
