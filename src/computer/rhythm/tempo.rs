//! Finds the beats: how often the volume rises, and when it will do it again. It is only said when
//! they came where they were expected, which does not happen in the quiet parts of a song.
use super::RATE;
use std::collections::VecDeque;
use std::ops::RangeInclusive;

/// In beats per minute. Slower and faster songs are taken as double or half.
const TEMPOS: RangeInclusive<usize> = 80..=160;
/// The part of the song where they are looked for.
const PART: usize = 8 * RATE;
const FIND_EVERY: usize = RATE;
/// How many times in a row the same tempo has to be found, and how different they can be.
const AGREE: usize = 3;
const DIFFERENCE: f32 = 2.0;
/// In its beats, the volume rises this many times more than in any other moment.
const CLEAR: f32 = 1.6;
/// A beat can come this much sooner or later.
const TOLERANCE: usize = 2;
const LARGEST_RISE: f32 = 2.0;
/// After so many times without finding them, they are lost.
const PATIENCE: usize = 2;
/// And before they are trusted, they have to be found this many times.
const CAUTION: usize = 2;

#[derive(Clone, Copy)]
struct Beats {
    bpm: f32,
    /// In which read the last one was.
    last: f32,
}

pub struct NextBeat {
    pub bpm: f32,
    /// Until it comes.
    pub seconds: f32,
}

#[derive(Default)]
pub struct Tempo {
    volume: f32,
    /// How much the volume rose in the last reads.
    rises: VecDeque<f32>,
    /// How many reads there were.
    reads: usize,
    /// The last ones that were found: some can be wrong.
    found: VecDeque<Beats>,
    sure: Option<Beats>,
    /// In a row.
    successes: usize,
    failures: usize,
}

impl Tempo {
    /// The rhythm of what plays is known.
    pub fn next_beat(&self) -> Option<NextBeat> {
        let beats = self.sure?;
        let period = beats.period();
        let since_last = (self.reads as f32 - beats.last).rem_euclid(period);
        Some(NextBeat { bpm: beats.bpm, seconds: (period - since_last) / RATE as f32 })
    }

    /// peak: from 0 to 1.
    pub fn hear(&mut self, peak: f32) {
        let volume = (peak + 0.001).ln();
        let rise = if self.reads == 0 { 0.0 } else { (volume - self.volume).clamp(0.0, LARGEST_RISE) };
        self.volume = volume;
        self.reads += 1;
        self.rises.push_back(rise);
        if self.rises.len() > PART {
            self.rises.pop_front();
        }
        if self.rises.len() == PART && self.reads.is_multiple_of(FIND_EVERY) {
            self.find();
        }
    }

    fn find(&mut self) {
        let rises = smooth(&self.rises);
        let Some((bpm, ago)) = strongest(&rises) else {
            *self = Tempo { volume: self.volume, reads: self.reads, ..Tempo::default() };
            return;
        };
        self.found.push_back(Beats { bpm, last: self.reads as f32 - 1.0 - ago });
        if self.found.len() > AGREE {
            self.found.pop_front();
        }
        let is_same = |beats: &Beats| (beats.bpm - bpm).abs() <= DIFFERENCE;
        let agree = self.found.len() == AGREE && self.found.iter().all(is_same);
        if agree && self.came_as_expected(&rises) {
            self.failures = 0;
            self.successes += 1;
            if self.sure.is_some() || self.successes >= CAUTION {
                self.sure = self.found.back().copied();
            }
            return;
        }
        self.successes = 0;
        self.failures += 1;
        if self.failures >= PATIENCE {
            self.sure = None;
        }
    }

    /// Whether the beats that were found some time ago said where those of now are.
    fn came_as_expected(&self, rises: &[f32]) -> bool {
        let expected = self.found[0];
        let recent = rises.len() - (AGREE - 1) * FIND_EVERY..rises.len() - TOLERANCE;
        let around = |i: usize| rises[i - TOLERANCE..=i + TOLERANCE].iter().copied().fold(0.0, f32::max);
        let first_read = (self.reads - rises.len()) as f32;
        let is_beat = |i: usize| {
            let from_last = (first_read + i as f32 - expected.last).rem_euclid(expected.period());
            from_last < 1.0
        };
        let in_beats = average(recent.clone().filter(|&i| is_beat(i)).map(around));
        in_beats >= CLEAR * average(recent.map(around))
    }
}

impl Beats {
    /// In reads.
    fn period(&self) -> f32 {
        period(self.bpm)
    }
}

fn period(bpm: f32) -> f32 {
    60.0 * RATE as f32 / bpm
}

/// The tempo whose beats fall on the largest rises, and how long ago its last one was. None in silence.
fn strongest(rises: &[f32]) -> Option<(f32, f32)> {
    let end = rises.len() - 1;
    let mut best = (0.0, None);
    for bpm in TEMPOS.map(|bpm| bpm as f32) {
        let period = period(bpm);
        for ago in 0..period as usize {
            let beats = ((end - ago) as f32 / period) as usize + 1;
            let read = |beat: usize| ((end - ago) as f32 - beat as f32 * period).round() as usize;
            let strength = average((0..beats).map(|beat| rises[read(beat)]));
            if strength > best.0 {
                best = (strength, Some((bpm, ago as f32)));
            }
        }
    }
    best.1
}

/// Each one with part of those beside it: a beat is not always in the same read.
fn smooth(rises: &VecDeque<f32>) -> Vec<f32> {
    let at = |i: Option<usize>| i.and_then(|i| rises.get(i)).copied().unwrap_or(0.0);
    let near = |i: usize, distance: usize| at(i.checked_sub(distance)) + at(Some(i + distance));
    (0..rises.len()).map(|i| at(Some(i)) + near(i, 1) * 2.0 / 3.0 + near(i, 2) / 3.0).collect()
}

fn average(values: impl Iterator<Item = f32>) -> f32 {
    let (sum, count) = values.fold((0.0, 0), |(sum, count), value| (sum + value, count + 1));
    sum / count.max(1) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A drum that fades away, over something that sounds all the time.
    fn drum(bpm: f32, read: usize) -> f32 {
        let since_beat = read as f32 % period(bpm);
        0.3 + 0.6 * (-since_beat / 6.0).exp()
    }

    /// Without beats: notes that last what they want.
    fn murmur(reads: usize) -> Vec<f32> {
        let mut seed = 7_u32;
        let mut chance = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as f32 / 65536.0
        };
        let mut volumes = vec![];
        while volumes.len() < reads {
            let (length, volume) = (8 + (chance() * 40.0) as usize, 0.15 + 0.15 * chance());
            volumes.extend((0..length).map(|i| volume * (1.0 - i as f32 / 100.0)));
        }
        volumes
    }

    #[test]
    fn it_finds_the_beats_of_a_drum() {
        for bpm in [90.0, 126.0, 150.0] {
            let mut tempo = Tempo::default();
            (0..15 * RATE).for_each(|read| tempo.hear(drum(bpm, read)));
            let next = tempo.next_beat().unwrap();
            assert!((next.bpm - bpm).abs() <= 1.0, "{bpm}: {}", next.bpm);
            let expected = (period(bpm) - (15 * RATE) as f32 % period(bpm)) / RATE as f32;
            let beat = 60.0 / bpm;
            let error = (next.seconds - expected + beat / 2.0).rem_euclid(beat) - beat / 2.0;
            assert!(error.abs() < 0.07, "{bpm}: {} instead of {expected}", next.seconds);
        }
    }

    #[test]
    fn without_drums_there_are_no_beats() {
        let mut tempo = Tempo::default();
        let mut wrong = 0;
        for volume in murmur(300 * RATE) {
            tempo.hear(volume);
            wrong += usize::from(tempo.next_beat().is_some());
        }
        assert!(wrong < 30 * RATE, "{wrong}");
    }

    #[test]
    fn they_are_lost_when_the_drums_stop() {
        let mut tempo = Tempo::default();
        (0..15 * RATE).for_each(|read| tempo.hear(drum(120.0, read)));
        assert!(tempo.next_beat().is_some());
        murmur(6 * RATE).into_iter().for_each(|volume| tempo.hear(volume));
        assert!(tempo.next_beat().is_none());
        (0..20 * RATE).for_each(|_| tempo.hear(0.0));
        assert!(tempo.next_beat().is_none());
    }
}
