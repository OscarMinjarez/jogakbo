//! What the cat does for a moment instead of its dance.
use super::pose::*;
use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    /// The song gets loud all of a sudden.
    Leap,
    /// The song ends.
    Bow,
    /// One of its favorite songs starts.
    Welcome,
    /// Somebody touched it with the beat.
    Spin,
}

const LEAP_SECONDS: f64 = 0.8;
const LEAP_HEIGHT: f64 = 11.0;
const HOP_SECONDS: f64 = 0.5;
const HOP_HEIGHT: f64 = 5.0;
const TURN_SECONDS: f64 = 0.12;
const TURNS: [Turn; 5] = [Turn::Left, Turn::Back, Turn::Right, Turn::Front, Turn::Front];
/// What it takes to go down, and up again.
const BEND_SECONDS: f64 = 0.3;

impl Act {
    pub fn seconds(self) -> f64 {
        match self {
            Act::Leap => LEAP_SECONDS,
            Act::Bow => 3.5,
            Act::Welcome => 4.0,
            Act::Spin => TURN_SECONDS * TURNS.len() as f64,
        }
    }

    /// since: seconds from its beginning. None if it is over.
    pub fn pose(self, since: f64) -> Option<Pose> {
        if !(0.0..self.seconds()).contains(&since) {
            return None;
        }
        Some(match self {
            Act::Leap => in_the_air(since / LEAP_SECONDS, LEAP_HEIGHT, [HIGH, HIGH]),
            Act::Welcome => {
                let paws = if (since / HOP_SECONDS) as i32 % 2 == 0 { [HIGH, WAVE] } else { [WAVE, HIGH] };
                in_the_air(since / HOP_SECONDS % 1.0, HOP_HEIGHT, paws)
            }
            Act::Bow => {
                let is_low = (BEND_SECONDS..self.seconds() - BEND_SECONDS).contains(&since);
                let bend = if is_low { 6 } else { 3 };
                pose(0, -1, (0, bend), [CHEST, OUT]).closed()
            }
            Act::Spin => {
                let turn = TURNS[((since / TURN_SECONDS) as usize).min(TURNS.len() - 1)];
                let paws = if turn == Turn::Front { [HIGH, HIGH] } else { [OUT, OUT] };
                pose(0, 3, (0, 0), paws).feet(3, 1).turned(turn).happy()
            }
        })
    }
}

/// part: how much of the jump is done, from 0 to 1.
fn in_the_air(part: f64, highest: f64, paws: [Paw; 2]) -> Pose {
    let height = (highest * (part * PI).sin()).round() as i32;
    pose(0, height, (0, 0), paws).feet(height, height).happy()
}

#[test]
fn they_end() {
    for act in [Act::Leap, Act::Bow, Act::Welcome, Act::Spin] {
        assert!(act.pose(0.0).is_some() && act.pose(act.seconds() - 0.01).is_some());
        assert!(act.pose(act.seconds()).is_none() && act.pose(-0.1).is_none());
    }
    assert!(Act::Leap.pose(LEAP_SECONDS / 2.0).unwrap().height > 9);
}
