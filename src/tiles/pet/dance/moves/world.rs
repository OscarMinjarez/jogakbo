//! Of other countries, and of the children of all of them.
use super::super::pose::*;
use super::{dance, Dance};

/// Heels against the floor, with the arms up as if they were snakes.
pub const FLAMENCO: Dance = dance(
    2,
    &[
        pose(-2, 0, (-1, 0), [CHEST, HIGH]),
        pose(-2, 0, (-1, -1), [WAVE, HIGH]).feet(3, 0).closed(),
        pose(-1, 0, (0, 0), [HIGH, WAVE]).feet(0, 3),
        pose(0, -1, (0, 1), [HIP, OUT]).closed(),
        pose(2, 0, (1, 0), [HIGH, HIP]).feet(3, 0),
        pose(2, 0, (1, -1), [HIGH, OUT]).feet(0, 3).closed(),
        pose(0, 1, (0, 0), [HIP, OUT]).feet(1, 1).turned(Turn::Left),
        pose(-1, 1, (0, 0), [OUT, OUT]).feet(1, 1).turned(Turn::Back),
        pose(-1, 1, (0, 0), [OUT, HIP]).feet(1, 1).turned(Turn::Right),
    ],
);

/// The shoulders jump, with both paws up and one leg in the air.
pub const BHANGRA: Dance = dance(
    1,
    &[
        pose(-2, 2, (0, 0), [HIGH, HIGH]).feet(6, 1),
        pose(-2, 0, (0, 1), [WAVE, WAVE]).happy(),
        pose(-1, 2, (0, 0), [HIGH, HIGH]).feet(6, 1),
        pose(0, 0, (0, 1), [WAVE, WAVE]).happy(),
        pose(2, 2, (0, 0), [HIGH, HIGH]).feet(1, 6),
        pose(2, 0, (0, 1), [WAVE, WAVE]).happy(),
        pose(1, 2, (0, 0), [HIGH, HIGH]).feet(1, 6),
        pose(0, 0, (0, 1), [WAVE, WAVE]).happy(),
    ],
);

/// A paw as if it turned on a light and the other as if it petted a dog.
pub const LANTERN: Dance = dance(
    2,
    &[
        pose(-3, 0, (-1, 0), [OUT, HIGH]),
        pose(-3, 0, (-1, 0), [(5, 1), WAVE]).feet(0, 2).happy(),
        pose(-2, 0, (0, 0), [OUT, HIGH]),
        pose(3, 0, (1, 0), [HIGH, OUT]),
        pose(3, 0, (1, 0), [WAVE, (5, 1)]).feet(2, 0).happy(),
        pose(2, 0, (0, 0), [HIGH, OUT]),
    ],
);

/// The two steps of the parties of Korea, with the fists going up and down.
pub const TWO_STEP: Dance = dance(
    2,
    &[
        pose(-3, 0, (-1, 0), [UP, CHEST]).feet(2, 0),
        pose(-4, 0, (-1, 1), [CHEST, UP]).happy(),
        pose(3, 0, (1, 0), [CHEST, UP]).feet(0, 2),
        pose(4, 0, (1, 1), [UP, CHEST]).happy(),
    ],
);

/// Hips, shoulders, cheeks and up, as in the parties of the children.
pub const COPY_ME: Dance = dance(
    2,
    &[
        pose(-1, 0, (0, 0), [HIP, HIP]),
        pose(1, 0, (0, 0), [CROSSED, CROSSED]).happy(),
        pose(-1, 0, (0, 1), [CHEEK, CHEEK]),
        pose(0, 4, (0, 0), [HIGH, HIGH]).feet(4, 4).happy(),
    ],
);
