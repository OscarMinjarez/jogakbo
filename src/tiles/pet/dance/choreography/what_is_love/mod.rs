//! "What is Love?", by TWICE, as in the mirrored video of its dance practice: each cue has its beat. The
//! seconds of the video are also those of the recording.
mod bridge;
mod chorus;
mod ending;
mod hips;
mod last_chorus;
mod opening;
mod poses;
mod second_verse;

use super::{again, section, Choreography};

/// Beats from the first chorus to the second one, and the steps before them.
const TO_THE_SECOND: f64 = 160.0;

pub const WHAT_IS_LOVE: Choreography = Choreography {
    beats_per_minute: 170.0,
    first_beat: 0.07,
    sections: &[
        section(0.0, opening::INTRO),
        section(28.0, opening::FIRST_VERSE),
        section(96.0, hips::SIDE_TO_SIDE),
        section(112.0, hips::ARM_DOWN),
        section(124.5, chorus::CHORUS),
        section(189.5, second_verse::BETWEEN_TWO),
        section(219.5, second_verse::OVER_THE_OTHERS),
        again(96.0 + TO_THE_SECOND, TO_THE_SECOND, hips::SIDE_TO_SIDE),
        again(112.0 + TO_THE_SECOND, TO_THE_SECOND, hips::ARM_DOWN_KNEELING),
        again(124.5 + TO_THE_SECOND, TO_THE_SECOND, chorus::CHORUS),
        section(349.5, bridge::BRIDGE),
        section(414.5, bridge::ROW),
        section(447.5, last_chorus::REACHING),
        section(472.0, last_chorus::CHAIN),
        section(512.0, ending::KICKS),
        section(528.0, ending::ARMS),
        section(543.5, ending::ONE_BEHIND_THE_OTHER),
        section(567.5, ending::PICTURE),
    ],
    questions: &[7.1, 52.34, 63.63, 108.69, 119.99, 165.66, 176.59, 199.17],
};
