//! Of the parties of a Mexican town.
use super::super::pose::*;
use super::{dance, Dance};

/// Heels against the ground, with the paws at the belt.
pub const STOMP: Dance = dance(
    1,
    &[
        pose(-2, 0, (-1, 0), [HIP, HIP]).feet(3, 0),
        pose(-2, 0, (-1, 0), [HIP, HIP]),
        pose(-1, 0, (0, 0), [HIP, HIP]).feet(0, 3),
        pose(-1, 0, (0, 0), [HIP, HIP]),
        pose(1, 1, (1, 0), [HIP, HIP]).feet(4, 1),
        pose(2, 0, (1, 0), [HIP, HIP]),
        pose(1, 0, (0, 0), [HIP, HIP]).feet(0, 3),
        pose(0, 0, (0, 0), [HIP, HIP]),
    ],
);

/// Jumping from one foot to the other with a paw at the hat.
pub const QUEBRADITA: Dance = dance(
    2,
    &[
        pose(-4, 0, (-1, 0), [HIGH, OUT]).feet(0, 4),
        pose(-1, 3, (0, 0), [HIGH, WAVE]).feet(3, 3).happy(),
        pose(4, 0, (1, 0), [HIGH, OUT]).feet(4, 0),
        pose(1, 3, (0, 0), [HIGH, WAVE]).feet(3, 3).happy(),
    ],
);

/// Opening and closing the accordion.
pub const ACCORDION: Dance = dance(
    2,
    &[
        pose(-2, 0, (-1, 0), [(2, 1), (2, 1)]).feet(2, 0),
        pose(-1, -1, (0, 1), [(-2, 3), (-2, 3)]).happy(),
        pose(2, 0, (1, 0), [(2, 1), (2, 1)]).feet(0, 2),
        pose(1, -1, (0, 1), [(-2, 3), (-2, 3)]).happy(),
    ],
);

/// Playing the trumpet to one side, and showing it to the audience.
pub const FANFARE: Dance = dance(
    3,
    &[
        pose(-1, 0, (0, 0), [HIP, MOUTH]).closed(),
        pose(-1, 1, (0, -1), [HIP, MOUTH]).feet(1, 1).closed(),
        pose(1, 0, (0, 0), [HIP, MOUTH]).closed(),
        pose(1, 0, (1, 0), [OUT, WAVE]).happy(),
    ],
);
