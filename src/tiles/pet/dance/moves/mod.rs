//! The dances: the poses of each one, that are repeated.
mod calm;
mod famous;
mod latin;
mod mexican;
mod pop;
mod rock;
mod urban;
mod world;

pub use calm::*;
pub use famous::*;
pub use latin::*;
pub use mexican::*;
pub use pop::*;
pub use rock::*;
pub use urban::*;
pub use world::*;

use super::pose::Pose;
use crate::tiles::music::{Energy, Moment};

const STEP_SECONDS: f64 = 0.2;
/// How many poses can fit in a beat, so that there is always one in it.
const POSES_PER_BEAT: [f64; 6] = [0.25, 0.5, 1.0, 2.0, 3.0, 4.0];

pub struct Dance {
    /// Steps that each pose lasts, if the song is not faster or slower.
    pace: i32,
    poses: &'static [Pose],
}

const fn dance(pace: i32, poses: &'static [Pose]) -> Dance {
    Dance { pace, poses }
}

impl Dance {
    /// The one of a moment of the song. When it is calm, it goes at half its speed.
    pub fn pose(&self, moment: &Moment) -> Pose {
        let usual = self.poses_per_beat(moment.seconds_per_beat);
        let per_beat = if moment.energy == Energy::Calm { usual / 2.0 } else { usual };
        let index = (moment.beats * per_beat).floor() as usize + self.pose_of_the_beat(per_beat);
        self.poses[index % self.poses.len()]
    }

    /// Only once. part: how much of it is done, from 0 to 1.
    pub fn once(&self, part: f64) -> Pose {
        self.poses[((part * self.poses.len() as f64) as usize).min(self.poses.len() - 1)]
    }

    /// As many as make it go nearly as fast as it was thought, and that repeat the same with every beat.
    fn poses_per_beat(&self, seconds_per_beat: f64) -> f64 {
        let ideal = seconds_per_beat / (f64::from(self.pace) * STEP_SECONDS);
        let difference = |per_beat: &f64| (per_beat / ideal).ln().abs();
        let fits = |per_beat: &f64| *per_beat <= 1.0 || self.poses.len().is_multiple_of(*per_beat as usize);
        let options = POSES_PER_BEAT.into_iter().filter(fits);
        options.min_by(|a, b| difference(a).total_cmp(&difference(b))).unwrap_or(1.0)
    }

    /// The beat is when the body or the head go down.
    fn pose_of_the_beat(&self, per_beat: f64) -> usize {
        let per_beat = per_beat.max(1.0) as usize;
        let how_low = |first: &usize| {
            let lows = self.poses.iter().skip(*first).step_by(per_beat).map(|pose| pose.head.1 - pose.height);
            (lows.clone().max(), lows.sum::<i32>())
        };
        // of those that are the same, the first one
        (0..per_beat).rev().max_by_key(how_low).unwrap_or(0)
    }

    /// How much it moves each second.
    pub fn liveliness(&self) -> i32 {
        let next = self.poses.iter().cycle().skip(1);
        let moved: i32 = self.poses.iter().zip(next).map(|(pose, next)| pose.distance(next)).sum();
        moved * 100 / (self.poses.len() as i32 * self.pace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::music::Voice;
    use crate::tiles::pet::dance::pose::pose;

    const NOD: Dance = dance(
        1,
        &[
            pose(0, 0, (0, -1), [(0, 0); 2]),
            pose(0, 0, (0, 2), [(0, 0); 2]),
            pose(0, 0, (0, 4), [(0, 0); 2]),
            pose(0, 0, (0, 1), [(0, 0); 2]),
        ],
    );

    fn head(beats: f64, bpm: f64, energy: Energy) -> i32 {
        NOD.pose(&Moment { beats, seconds_per_beat: 60.0 / bpm, energy, voice: Voice::Unknown, line: 0 })
            .head
            .1
    }

    #[test]
    fn the_head_goes_down_with_a_beat() {
        for bpm in [82.0, 126.0, 150.0] {
            let heads: Vec<i32> =
                (0..400).map(|i| head((f64::from(i) + 0.5) / 20.0, bpm, Energy::Normal)).collect();
            let downs: Vec<usize> = (1..400).filter(|&i| heads[i] == 4 && heads[i - 1] != 4).collect();
            assert!(downs.len() >= 9 && downs.iter().all(|i| i % 20 == 0), "{bpm}: {downs:?}");
        }
    }

    #[test]
    fn a_calm_song_is_danced_slowly() {
        let changes = |energy| {
            let heads: Vec<i32> = (0..160).map(|i| head(f64::from(i) * 0.05, 126.0, energy)).collect();
            heads.windows(2).filter(|pair| pair[0] != pair[1]).count()
        };
        assert!(changes(Energy::Calm) * 2 <= changes(Energy::Normal) + 2);
    }
}
