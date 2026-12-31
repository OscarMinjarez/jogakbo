//! Of the street: low and relaxed.
use super::super::pose::*;
use super::{dance, Dance};

/// Low, from side to side.
pub const GROOVE: Dance = dance(
    2,
    &[
        pose(-4, -1, (-2, 1), [OUT, HIP]),
        pose(-2, 0, (0, 0), [CHEST, HIP]),
        pose(3, -1, (2, 1), [HIP, OUT]),
        pose(2, 0, (0, 0), [HIP, CHEST]),
    ],
);

/// Almost on the ground.
pub const PERREO: Dance = dance(
    1,
    &[
        pose(-1, -2, (-1, 1), [HIP, HIP]),
        pose(1, -1, (0, 0), [HIP, HIP]),
        pose(2, -2, (1, 1), [HIP, HIP]),
        pose(0, -1, (0, 0), [HIP, HIP]),
        pose(-1, -2, (-1, 1), [HIP, UP]),
        pose(1, -1, (0, 0), [HIP, UP]).happy(),
        pose(2, -2, (1, 1), [HIP, UP]),
        pose(0, -1, (0, 0), [HIP, UP]).happy(),
    ],
);

/// Relaxed, bending the knees.
pub const SKANK: Dance = dance(
    3,
    &[
        pose(-2, -1, (-1, 1), [CHEST, OUT]).happy(),
        pose(-1, 1, (0, 0), [OUT, CHEST]).feet(3, 1),
        pose(2, -1, (1, 1), [OUT, CHEST]).happy(),
        pose(1, 1, (0, 0), [CHEST, OUT]).feet(1, 3),
    ],
);

/// Walking backwards without raising the feet, and a turn with a paw at the hat.
pub const MOONWALK: Dance = dance(
    2,
    &[
        pose(8, 0, (-1, 0), [CHEST, DOWN]).feet(2, 0).turned(Turn::Right),
        pose(5, 0, (0, 0), [DOWN, CHEST]).feet(0, 2).turned(Turn::Right),
        pose(2, 0, (-1, 0), [CHEST, DOWN]).feet(2, 0).turned(Turn::Right),
        pose(-1, 0, (0, 0), [DOWN, CHEST]).feet(0, 2).turned(Turn::Right),
        pose(-4, 0, (-1, 0), [CHEST, DOWN]).feet(2, 0).turned(Turn::Right),
        pose(-7, 0, (0, 0), [DOWN, CHEST]).feet(0, 2).turned(Turn::Right),
        pose(-6, 1, (0, 0), [CHEST, CHEST]).feet(1, 1).turned(Turn::Back),
        pose(-4, 1, (0, 0), [CHEST, CHEST]).feet(1, 1).turned(Turn::Left),
        pose(-1, 0, (0, 1), [HIP, HIGH]).feet(0, 2),
        pose(3, 0, (1, 1), [OUT, HIGH]).happy(),
    ],
);

/// A wave that goes from one paw to the other.
pub const ARM_WAVE: Dance = dance(
    1,
    &[
        pose(-1, 0, (-1, 0), [(6, -3), (6, 1)]),
        pose(-1, 0, (-1, 0), [(6, 1), (6, 1)]),
        pose(0, 0, (-1, -1), [(6, 0), (6, 0)]).closed(),
        pose(0, 1, (0, -1), [(6, 1), (6, 1)]).feet(1, 1).closed(),
        pose(1, 0, (1, -1), [(6, 0), (6, 0)]).closed(),
        pose(1, 0, (1, 0), [(6, 1), (6, 1)]),
        pose(1, 0, (1, 0), [(6, 1), (6, -3)]),
        pose(0, -1, (0, 1), [(6, 1), (6, 0)]),
    ],
);

/// Only the head, while it thinks of something else.
pub const NOD: Dance = dance(
    3,
    &[
        pose(0, 0, (0, 0), [HIP, CHEST]),
        pose(0, 0, (0, 2), [HIP, CHEST]).closed(),
        pose(-1, 0, (-1, 0), [HIP, CHEST]).closed(),
        pose(-1, 0, (-1, 2), [HIP, CHEST]).closed(),
        pose(0, 0, (0, 0), [HIP, CHEEK]).closed(),
        pose(0, 0, (0, 1), [HIP, CHEEK]).closed(),
    ],
);
