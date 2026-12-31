//! Dances that go with one recording from its beginning to its end: each pose has its beat.
mod what_is_love;

pub use what_is_love::WHAT_IS_LOVE;

use super::pose::Pose;

/// In beats: it starts to move this long before each pose, to be there on time.
const AHEAD: f64 = 0.25;
/// What an image takes to be seen since it starts to be drawn, in seconds: 0.1 on the tablet, but the PC says
/// that the song is 0.05 ahead of where it is.
const UNTIL_SEEN: f64 = 0.05;
/// So that an image is not drawn just before its time, in seconds.
const MARGIN: f64 = 0.004;
/// How long after its words a question mark is seen.
const QUESTION_SECONDS: f64 = 3.0;
/// With the legs straight they are longer than in the other dances, so that it is seen when they bend them.
const STANDING: i32 = 2;

pub struct Choreography {
    beats_per_minute: f64,
    /// Its second in the recording.
    first_beat: f64,
    sections: &'static [Section],
    /// When a question mark is drawn, in seconds of the recording.
    questions: &'static [f64],
}

/// Some steps, that can be repeated in another part of the song.
struct Section {
    /// Beat of the recording.
    start: f64,
    /// How much later it is than the first time: the cues have the seconds of that one.
    later: f64,
    cues: &'static [Cue],
}

struct Cue {
    /// Beat of the recording, the first time that it is danced.
    at: f64,
    /// That of the one in the middle, the one on the left and the one on the right.
    poses: [Pose; 3],
}

const fn section(start: f64, cues: &'static [Cue]) -> Section {
    again(start, 0.0, cues)
}

const fn again(start: f64, later: f64, cues: &'static [Cue]) -> Section {
    Section { start, later, cues }
}

/// The three do the same.
const fn all(at: f64, pose: Pose) -> Cue {
    Cue { at, poses: [pose; 3] }
}

/// Those at the sides do something else, each one as the mirror of the other. side: the one on the left.
const fn around(at: f64, middle: Pose, side: Pose) -> Cue {
    Cue { at, poses: [middle, side, side.mirrored()] }
}

/// The two at the sides do the same, to the same side.
const fn with_sides(at: f64, middle: Pose, side: Pose) -> Cue {
    Cue { at, poses: [middle, side, side] }
}

const fn each(at: f64, left: Pose, middle: Pose, right: Pose) -> Cue {
    Cue { at, poses: [middle, left, right] }
}

impl Choreography {
    /// at: second of the recording. number: which one of the group it is.
    pub fn pose(&self, at: f64, number: usize) -> Pose {
        let beat = self.beat(at + UNTIL_SEEN);
        let pose = self.cue(beat, number).halfway(self.cue(beat + AHEAD, number));
        let is_on_the_beat = beat.fract() < 0.5;
        Pose { height: pose.height + STANDING, ..pose }.nodding(is_on_the_beat)
    }

    fn beat(&self, at: f64) -> f64 {
        ((at - self.first_beat) * self.beats_per_minute / 60.0).max(0.0)
    }

    /// How many seconds later another pose can start, so that they are drawn with the beat.
    pub fn until_next_image(&self, at: f64) -> f64 {
        let left = AHEAD - self.beat(at + UNTIL_SEEN) % AHEAD;
        left * 60.0 / self.beats_per_minute + MARGIN
    }

    /// Since how many seconds ago it asks something.
    pub fn asking(&self, at: f64) -> Option<f64> {
        self.questions
            .iter()
            .map(|question| at - question)
            .find(|since| (0.0..QUESTION_SECONDS).contains(since))
    }

    /// The last one that started.
    fn cue(&self, beat: f64, number: usize) -> Pose {
        let section =
            self.sections.iter().rev().find(|section| section.start <= beat).unwrap_or(&self.sections[0]);
        let cue =
            section.cues.iter().rev().find(|cue| section.later + cue.at <= beat).unwrap_or(&section.cues[0]);
        cue.poses[number % cue.poses.len()]
    }
}

#[test]
fn the_poses_are_in_order_and_with_short_arms() {
    for sections in WHAT_IS_LOVE.sections.windows(2) {
        assert!(sections[0].start < sections[1].start);
    }
    for section in WHAT_IS_LOVE.sections {
        assert!(section.start >= section.later + section.cues[0].at - 0.01, "{}", section.start);
        assert!(section.cues.windows(2).all(|cues| cues[0].at < cues[1].at), "{}", section.start);
        for cue in section.cues {
            for pose in cue.poses {
                // in profile, they start in the middle of the body
                let longest = if pose.is_profile() { 13 } else { 11 };
                for (away, down) in pose.paws {
                    let is_short = away * away + down * down < longest * longest;
                    assert!(is_short, "{} + {}: {away}, {down}", section.start, cue.at);
                }
            }
        }
    }
}

#[test]
fn each_image_is_drawn_with_the_beat() {
    let half_beat = 60.0 / WHAT_IS_LOVE.beats_per_minute / 2.0;
    let mut at = 50.0;
    let mut seen = vec![];
    for _ in 0..8 {
        at += WHAT_IS_LOVE.until_next_image(at);
        seen.push((at + UNTIL_SEEN - WHAT_IS_LOVE.first_beat) / half_beat);
    }
    // two for each half of a beat: on the way and already there
    for (before, after) in seen.iter().zip(&seen[1..]) {
        assert!((after - before - 0.5).abs() < 0.01, "{before} {after}");
        assert!((after * 2.0).fract() < 0.1, "{after}");
    }
}

#[test]
fn it_asks_when_it_is_sung() {
    assert_eq!(WHAT_IS_LOVE.asking(6.0), None);
    assert!(WHAT_IS_LOVE.asking(53.0).is_some_and(|since| since < 1.0));
    assert_eq!(WHAT_IS_LOVE.asking(60.0), None);
}
