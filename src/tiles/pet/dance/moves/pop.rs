//! Of the groups and of the dance floors.
use super::super::pose::*;
use super::{dance, Dance};

/// For anything.
pub const BOUNCE: Dance = dance(
    2,
    &[
        pose(0, 0, (-1, 0), [UP, DOWN]),
        pose(0, 2, (0, 0), [UP, DOWN]).feet(2, 0).happy(),
        pose(0, 0, (1, 0), [DOWN, UP]),
        pose(0, 2, (0, 0), [DOWN, UP]).feet(0, 2).happy(),
    ],
);

/// Both paws up, as in front of a stage.
pub const JUMP: Dance = dance(
    1,
    &[
        pose(0, -1, (0, 1), [WAVE, WAVE]),
        pose(0, 3, (0, 0), [HIGH, HIGH]).feet(3, 3),
        pose(0, 5, (0, -1), [HIGH, HIGH]).feet(5, 5).happy(),
        pose(0, 2, (0, 0), [HIGH, HIGH]).feet(2, 2),
    ],
);

/// Sharp steps that everybody in the group does at once.
pub const SHARP: Dance = dance(
    2,
    &[
        pose(-5, 0, (-1, 0), [OUT, CROSSED]),
        pose(-5, -1, (-1, 1), [CROSSED, CROSSED]).happy(),
        pose(0, 2, (0, 0), [HIGH, HIP]).feet(2, 2),
        pose(5, 0, (1, 0), [CROSSED, OUT]),
        pose(5, -1, (1, 1), [CROSSED, CROSSED]).happy(),
        pose(0, 2, (0, 0), [HIP, HIGH]).feet(2, 2),
    ],
);

/// Rolling the shoulders, and a turn.
pub const WAVES: Dance = dance(
    2,
    &[
        pose(-2, 0, (-2, 0), [OUT, HIP]),
        pose(-1, -1, (0, 0), [WAVE, OUT]),
        pose(1, 0, (2, 0), [HIP, WAVE]),
        pose(0, -1, (0, 1), [CHEST, CHEST]).happy(),
        pose(0, 1, (0, 0), [OUT, OUT]).turned(Turn::Left),
        pose(0, 2, (0, 0), [OUT, OUT]).feet(2, 2).turned(Turn::Back),
        pose(0, 1, (0, 0), [OUT, OUT]).turned(Turn::Right),
        pose(0, 0, (0, 0), [HIP, UP]),
    ],
);

/// A heart with the paws, at the chest and at the cheeks.
pub const HEARTS: Dance = dance(
    3,
    &[
        pose(-3, 0, (-2, 0), [HEART, HEART]),
        pose(3, 0, (2, 0), [HEART, HEART]).winking(),
        pose(-2, 1, (-1, 0), [CHEEK, CHEEK]).feet(1, 3),
        pose(2, 1, (1, 0), [CHEEK, CHEEK]).feet(3, 1).happy(),
    ],
);

/// Pointing here and there while moving the hips.
pub const POINT: Dance = dance(
    2,
    &[
        pose(-3, 0, (-1, 0), [HIP, UP]),
        pose(-1, 1, (0, 0), [HIP, WAVE]).feet(1, 3),
        pose(-3, 0, (-1, 0), [HIP, UP]).happy(),
        pose(3, 0, (1, 0), [UP, HIP]),
        pose(1, 1, (0, 0), [WAVE, HIP]).feet(3, 1),
        pose(3, 0, (1, 0), [UP, HIP]).happy(),
    ],
);

/// One finger up and one down, as in a movie.
pub const FEVER: Dance = dance(
    2,
    &[
        pose(-2, 0, (1, 0), [HIP, HIGH]),
        pose(0, 0, (0, 0), [HIP, CHEST]).feet(0, 2),
        pose(-2, 0, (1, 0), [HIP, HIGH]).happy(),
        pose(2, 0, (-1, 0), [HIGH, HIP]),
        pose(0, 0, (0, 0), [CHEST, HIP]).feet(2, 0),
        pose(2, 0, (-1, 0), [HIGH, HIP]).happy(),
    ],
);

/// Both arms from one side of the hips to the other.
pub const FLOSS: Dance = dance(
    1,
    &[
        pose(-1, 0, (0, 0), [(6, 2), (-5, 4)]),
        pose(1, 0, (0, 0), [(-5, 4), (6, 2)]),
        pose(-1, 0, (0, 0), [(5, 3), (-4, 3)]).happy(),
        pose(1, 0, (0, 0), [(-4, 3), (5, 3)]).happy(),
    ],
);

/// Stiff arms that stop in every position.
pub const ROBOT: Dance = dance(
    3,
    &[
        pose(-1, 0, (-1, 0), [(5, 0), (3, 5)]),
        pose(-1, 0, (1, 0), [(5, -4), (3, 5)]),
        pose(1, 0, (1, 0), [(3, 5), (5, 0)]).closed(),
        pose(1, 0, (-1, 0), [(3, 5), (5, -4)]),
        pose(0, -1, (0, 1), [(5, 0), (5, 0)]).closed(),
        pose(0, 0, (0, 0), [(5, -4), (5, 4)]),
    ],
);

/// Running without leaving its place.
pub const SHUFFLE: Dance = dance(
    1,
    &[
        pose(-3, 1, (-1, 0), [UP, HIP]).feet(5, 0),
        pose(-1, 0, (0, 1), [CHEST, OUT]),
        pose(1, 1, (0, 0), [HIP, UP]).feet(0, 5),
        pose(3, 0, (1, 1), [OUT, CHEST]),
        pose(3, 1, (1, 0), [HIP, UP]).feet(0, 5),
        pose(1, 0, (0, 1), [OUT, CHEST]),
        pose(-1, 1, (0, 0), [UP, HIP]).feet(5, 0),
        pose(-3, 0, (-1, 1), [CHEST, OUT]),
    ],
);

/// A step to each side, and a clap.
pub const CLAP: Dance = dance(
    2,
    &[
        pose(-3, 0, (-1, 0), [OUT, OUT]).feet(2, 0),
        pose(-3, -1, (-1, 1), [CLASPED, CLASPED]).happy(),
        pose(3, 0, (1, 0), [OUT, OUT]).feet(0, 2),
        pose(3, -1, (1, 1), [CLASPED, CLASPED]).happy(),
    ],
);
