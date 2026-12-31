//! Of who sings, listens or conducts.
use super::super::pose::*;
use super::{dance, Dance};

/// With the microphone in the right paw.
pub const SING: Dance = dance(
    4,
    &[
        pose(-1, 0, (-1, 0), [OUT, MOUTH]).closed(),
        pose(0, 0, (0, 0), [WAVE, MOUTH]),
        pose(1, 0, (1, 0), [CHEST, MOUTH]).closed(),
        pose(0, 0, (0, -1), [UP, MOUTH]).closed(),
    ],
);

/// Looking at the audience with a paw in the air, a turn, and another song.
pub const SHOW: Dance = dance(
    2,
    &[
        pose(-4, 0, (-1, 0), [HIGH, MOUTH]),
        pose(-2, 1, (0, 0), [WAVE, MOUTH]).feet(3, 1).closed(),
        pose(0, 1, (0, 0), [OUT, OUT]).turned(Turn::Left),
        pose(0, 1, (0, 0), [OUT, OUT]).turned(Turn::Back),
        pose(0, 1, (0, 0), [OUT, OUT]).turned(Turn::Right),
        pose(3, 0, (1, 0), [OUT, MOUTH]).closed(),
        pose(4, 0, (1, -1), [HIGH, MOUTH]),
        pose(1, 0, (0, 0), [HIP, MOUTH]).closed(),
    ],
);

/// Slowly, with its eyes closed.
pub const SWAY: Dance = dance(
    5,
    &[
        pose(-2, 0, (-2, 0), [HIP, HIP]).closed(),
        pose(0, 0, (0, 1), [HIP, HIP]).closed(),
        pose(2, 0, (2, 0), [HIP, HIP]).closed(),
        pose(0, 0, (0, 1), [HIP, HIP]),
    ],
);

/// Snapping its fingers.
pub const SNAP: Dance = dance(
    3,
    &[
        pose(-1, 0, (-1, 0), [WAVE, HIP]),
        pose(-1, -1, (-1, 1), [OUT, HIP]).feet(0, 2).closed(),
        pose(1, 0, (1, 0), [HIP, WAVE]),
        pose(1, -1, (1, 1), [HIP, OUT]).feet(2, 0).closed(),
    ],
);

/// In front of an orchestra.
pub const CONDUCT: Dance = dance(
    3,
    &[
        pose(0, 0, (0, 0), [WAVE, UP]).closed(),
        pose(-1, 0, (-1, 1), [DOWN, (4, 1)]),
        pose(0, 0, (0, 0), [OUT, OUT]).closed(),
        pose(1, 0, (1, 0), [UP, WAVE]),
    ],
);

/// One, two, three, around the hall.
pub const WALTZ: Dance = dance(
    3,
    &[
        pose(-5, 0, (-1, 0), [OUT, WAVE]).closed(),
        pose(-3, 1, (0, 0), [OUT, WAVE]).feet(1, 1).turned(Turn::Left),
        pose(0, 2, (0, 0), [WAVE, WAVE]).feet(2, 2).turned(Turn::Back),
        pose(3, 1, (0, 0), [WAVE, OUT]).feet(1, 1).turned(Turn::Right),
        pose(5, 0, (1, 0), [WAVE, OUT]).closed(),
        pose(0, -1, (0, 1), [OUT, OUT]).closed(),
    ],
);

/// With a harmonica between the paws.
pub const HARP: Dance = dance(
    4,
    &[
        pose(-2, 0, (-1, 0), [MOUTH, MOUTH]).closed(),
        pose(0, -1, (0, 1), [MOUTH, MOUTH]).closed(),
        pose(2, 0, (1, 0), [MOUTH, MOUTH]).closed(),
        pose(0, 0, (0, -1), [MOUTH, MOUTH]).feet(0, 2),
    ],
);
