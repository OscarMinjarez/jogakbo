//! Of the concerts of rock.
use super::super::pose::*;
use super::{dance, Dance};

/// The head goes down with every beat. The paws are for the guitar.
pub const HEADBANG: Dance = dance(
    1,
    &[
        pose(0, 0, (0, -1), [CHEST, (4, 0)]),
        pose(0, 0, (-1, 2), [CHEST, (4, 0)]).closed(),
        pose(0, 0, (-1, 4), [CHEST, (5, -1)]).closed(),
        pose(0, 0, (0, 1), [CHEST, (5, -1)]).closed(),
    ],
);

/// Walking with the guitar, and one leg up.
pub const RIFF: Dance = dance(
    2,
    &[
        pose(-3, 0, (-1, 0), [CHEST, (5, -1)]),
        pose(-1, 1, (0, 1), [CHEST, (4, 0)]).feet(3, 1).closed(),
        pose(2, 0, (1, 0), [CHEST, (5, -1)]),
        pose(1, 1, (0, 1), [CHEST, (4, 0)]).feet(1, 3).closed(),
    ],
);

/// As high as it can, with one paw up.
pub const POGO: Dance = dance(
    1,
    &[
        pose(0, -2, (0, 2), [DOWN, WAVE]).closed(),
        pose(-1, 4, (0, 0), [DOWN, HIGH]).feet(3, 5),
        pose(-2, 7, (-1, -1), [WAVE, HIGH]).feet(6, 8).happy(),
        pose(-1, 3, (0, 0), [DOWN, HIGH]).feet(3, 3),
        pose(0, -2, (0, 2), [WAVE, DOWN]).closed(),
        pose(1, 4, (0, 0), [HIGH, DOWN]).feet(5, 3),
        pose(2, 7, (1, -1), [HIGH, WAVE]).feet(8, 6).happy(),
        pose(1, 3, (0, 0), [HIGH, DOWN]).feet(3, 3),
    ],
);

/// The head goes around, and the hair with it. The paws are for the guitar.
pub const WINDMILL: Dance = dance(
    1,
    &[
        pose(0, 0, (-2, 1), [CHEST, (4, 0)]).closed(),
        pose(0, -1, (-1, 3), [CHEST, (5, -1)]).closed(),
        pose(0, -1, (1, 3), [CHEST, (4, 0)]).closed(),
        pose(0, 0, (2, 1), [CHEST, (5, -1)]).closed(),
        pose(0, 0, (1, -1), [CHEST, (4, 0)]),
        pose(0, 0, (-1, -1), [CHEST, (5, -1)]),
    ],
);

/// The hips to one side and the paws to the other.
pub const TWIST: Dance = dance(
    1,
    &[
        pose(-2, 0, (2, 0), [(5, 1), CHEST]),
        pose(0, -1, (0, 1), [CHEST, CHEST]).happy(),
        pose(2, 0, (-2, 0), [CHEST, (5, 1)]),
        pose(0, -2, (0, 1), [CHEST, CHEST]).happy(),
    ],
);
