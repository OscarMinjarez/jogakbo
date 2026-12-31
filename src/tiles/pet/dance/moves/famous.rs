//! Those that everybody knows from one song.
use super::super::pose::*;
use super::{dance, Dance};

/// Both paws under the eyes, as tears.
const TEARS: [Paw; 2] = [(0, -5), (0, -5)];
const FISTS: [Paw; 2] = [(1, -4), (1, -4)];
/// Holding the reins.
const REINS: [Paw; 2] = [(-3, 1), (-3, 1)];

/// A paw draws a question mark in the air, and its dot.
pub const QUESTION: Dance = dance(
    1,
    &[
        pose(-1, 0, (0, 0), [HIP, (1, -5)]),
        pose(-1, 1, (0, 0), [HIP, (4, -6)]),
        pose(0, 1, (1, 0), [HIP, (6, -4)]),
        pose(1, 0, (1, 0), [HIP, (5, -1)]),
        pose(1, 0, (1, 1), [HIP, (3, 1)]),
        pose(1, 0, (1, 1), [HIP, (3, 1)]),
        pose(1, -1, (2, 1), [HIP, (3, 4)]).winking(),
        pose(1, -1, (2, 1), [HIP, (3, 4)]).winking(),
    ],
);

/// An arm in an arch over the head, with the other paw on it.
pub const ARCH: Dance = dance(
    1,
    &[
        pose(-1, 0, (-1, 0), [HIGH, (0, -5)]),
        pose(-2, -1, (-2, 1), [UP, (0, -5)]).winking(),
        pose(1, 0, (1, 0), [HIGH, (0, -5)]).feet(0, 2),
        pose(2, -1, (2, 1), [UP, (0, -5)]).winking(),
    ],
);

/// The letters of the title are the arms of someone who cries.
pub const CRY: Dance = dance(
    2,
    &[
        pose(-3, 0, (-1, 0), TEARS).closed(),
        pose(-3, -1, (-1, 1), TEARS).closed(),
        pose(3, 0, (1, 0), TEARS).closed(),
        pose(3, -1, (1, 1), TEARS).closed(),
    ],
);

/// Fists at the cheeks.
pub const SHY: Dance = dance(
    1,
    &[
        pose(-1, 0, (-1, 0), FISTS).happy(),
        pose(-1, -1, (-2, 1), FISTS).feet(0, 2).happy(),
        pose(1, 0, (1, 0), FISTS).happy(),
        pose(1, -1, (2, 1), FISTS).feet(2, 0).happy(),
    ],
);

/// Sideways, as a crab, opening and closing the knees.
pub const CRAB: Dance = dance(
    1,
    &[
        pose(-5, 0, (0, 0), [HIP, CHEST]).feet(2, 0),
        pose(-2, -1, (0, 1), [HIP, CHEST]),
        pose(1, 0, (0, 0), [HIP, CHEST]).feet(2, 0),
        pose(4, -1, (0, 1), [HIP, CHEST]).happy(),
        pose(5, 0, (0, 0), [CHEST, HIP]).feet(0, 2),
        pose(2, -1, (0, 1), [CHEST, HIP]),
        pose(-1, 0, (0, 0), [CHEST, HIP]).feet(0, 2),
        pose(-4, -1, (0, 1), [CHEST, HIP]).happy(),
    ],
);

/// Rubbing the paws to apologize.
pub const RUB: Dance = dance(
    1,
    &[
        pose(-2, 0, (-1, 0), [(-4, 0), (-4, 2)]),
        pose(-2, -1, (-1, 1), [(-4, 2), (-4, 0)]),
        pose(-1, 0, (-1, 0), [(-4, 0), (-4, 2)]),
        pose(0, -1, (0, 2), [(-4, 2), (-4, 0)]).closed(),
        pose(2, 0, (1, 0), [(-4, 0), (-4, 2)]),
        pose(2, -1, (1, 1), [(-4, 2), (-4, 0)]),
        pose(1, 0, (1, 0), [(-4, 0), (-4, 2)]),
        pose(0, -1, (0, 2), [(-4, 2), (-4, 0)]).closed(),
    ],
);

/// Two shots to each side.
pub const SHOTS: Dance = dance(
    1,
    &[
        pose(-1, -1, (0, 0), [OUT, CROSSED]).turned(Turn::Left),
        pose(1, 0, (1, 0), [(5, -4), CROSSED]).turned(Turn::Left),
        pose(-1, -1, (0, 0), [OUT, CROSSED]).turned(Turn::Left),
        pose(1, 0, (1, 0), [(5, -4), CROSSED]).winking(),
        pose(1, -1, (0, 0), [CROSSED, OUT]).turned(Turn::Right),
        pose(-1, 0, (-1, 0), [CROSSED, (5, -4)]).turned(Turn::Right),
        pose(1, -1, (0, 0), [CROSSED, OUT]).turned(Turn::Right),
        pose(-1, 0, (-1, 0), [CROSSED, (5, -4)]).winking(),
    ],
);

/// Riding a horse, first with the reins and then with a lasso.
pub const HORSE: Dance = dance(
    1,
    &[
        pose(-2, -1, (0, 1), REINS).feet(0, 3),
        pose(-2, 2, (0, 0), REINS).feet(4, 2),
        pose(-1, -1, (0, 1), REINS).feet(3, 0),
        pose(-1, 2, (0, 0), REINS).feet(2, 4),
        pose(1, -1, (0, 1), REINS).feet(0, 3),
        pose(1, 2, (0, 0), REINS).feet(4, 2),
        pose(2, -1, (0, 1), REINS).feet(3, 0),
        pose(2, 2, (0, 0), REINS).feet(2, 4),
        pose(2, -1, (0, 1), [(-3, 1), (2, -6)]).feet(0, 3),
        pose(2, 2, (0, 0), [(-3, 1), (4, -6)]).feet(4, 2),
        pose(1, -1, (0, 1), [(-3, 1), (6, -4)]).feet(3, 0),
        pose(1, 2, (0, 0), [(-3, 1), (4, -4)]).feet(2, 4),
        pose(-1, -1, (0, 1), [(-3, 1), (2, -6)]).feet(0, 3),
        pose(-1, 2, (0, 0), [(-3, 1), (4, -6)]).feet(4, 2),
        pose(-2, -1, (0, 1), [(-3, 1), (6, -4)]).feet(3, 0),
        pose(-2, 2, (0, 0), [(-3, 1), (4, -4)]).feet(2, 4).happy(),
    ],
);

/// Arms to the front, to the shoulders, to the head and to the hips, that move at the end.
pub const MACARENA: Dance = dance(
    3,
    &[
        pose(0, 0, (0, 0), [DOWN, OUT]),
        pose(0, 0, (0, 0), [OUT, OUT]),
        pose(1, 0, (0, 0), [OUT, (6, -3)]),
        pose(-1, 0, (0, 0), [(6, -3), (6, -3)]),
        pose(1, 0, (0, 0), [(6, -3), CROSSED]),
        pose(-1, 0, (0, 0), [CROSSED, CROSSED]),
        pose(1, 0, (0, 0), [CROSSED, UP]),
        pose(-1, 0, (0, 0), [UP, UP]),
        pose(1, 0, (0, 0), [UP, (-5, 4)]),
        pose(-1, 0, (0, 0), [(-5, 4), (-5, 4)]),
        pose(1, 0, (0, 0), [(-5, 4), HIP]),
        pose(-1, 0, (0, 0), [HIP, HIP]),
        pose(-4, -1, (1, 0), [HIP, HIP]).happy(),
        pose(4, -1, (-1, 0), [HIP, HIP]).happy(),
        pose(-4, -1, (1, 0), [HIP, HIP]).happy(),
        pose(0, 4, (0, 0), [WAVE, WAVE]).feet(4, 4).turned(Turn::Left),
    ],
);

/// Two steps to each side, looking every time to another wall.
pub const RODEO: Dance = dance(
    1,
    &[
        pose(2, 0, (0, 0), [HIP, HIP]).feet(0, 3),
        pose(5, 0, (0, 0), [HIP, HIP]).feet(3, 0),
        pose(-2, 0, (0, 0), [HIP, HIP]).feet(3, 0),
        pose(-5, 0, (0, 0), [HIP, HIP]).feet(0, 3),
        pose(2, 0, (0, 0), [HIP, HIP]).feet(0, 3).turned(Turn::Right),
        pose(5, 0, (0, 0), [HIP, HIP]).feet(3, 0).turned(Turn::Right),
        pose(-2, 0, (0, 0), [HIP, HIP]).feet(3, 0).turned(Turn::Right),
        pose(-5, 0, (0, 0), [HIP, HIP]).feet(0, 3).turned(Turn::Right),
        pose(2, 0, (0, 0), [HIP, HIP]).feet(0, 3).turned(Turn::Back),
        pose(5, 0, (0, 0), [HIP, HIP]).feet(3, 0).turned(Turn::Back),
        pose(-2, 0, (0, 0), [HIP, HIP]).feet(3, 0).turned(Turn::Back),
        pose(-5, 0, (0, 0), [HIP, HIP]).feet(0, 3).turned(Turn::Back),
        pose(2, 0, (0, 0), [HIP, HIP]).feet(0, 3).turned(Turn::Left),
        pose(5, 0, (0, 0), [HIP, HIP]).feet(3, 0).turned(Turn::Left),
        pose(-2, 0, (0, 0), [HIP, HIP]).feet(3, 0).turned(Turn::Left),
        pose(-3, 4, (0, 0), [HIGH, HIP]).feet(4, 4).happy(),
    ],
);

/// One paw over the other, a thumb over each shoulder, and the knees together with the paws at the head.
pub const KETCHUP: Dance = dance(
    1,
    &[
        pose(0, 0, (0, 0), [(-4, 0), (-4, 3)]),
        pose(0, -1, (0, 1), [(-4, 3), (-4, 0)]),
        pose(0, 0, (0, 0), [(-4, 0), (-4, 3)]),
        pose(0, -1, (0, 1), [(-4, 3), (-4, 0)]),
        pose(2, 0, (1, 0), [HIP, WAVE]),
        pose(3, 0, (2, 0), [HIP, UP]),
        pose(-2, 0, (-1, 0), [WAVE, HIP]),
        pose(-3, 0, (-2, 0), [UP, HIP]),
        pose(-2, -1, (0, 0), [(-1, -6), UP]).feet(2, 0).happy(),
        pose(0, -1, (0, 1), [(-1, -6), UP]).feet(0, 2).happy(),
        pose(2, -1, (0, 0), [(-1, -6), UP]).feet(2, 0).happy(),
        pose(0, -1, (0, 1), [(-1, -6), UP]).feet(0, 2).happy(),
    ],
);

/// Y, M, C and A, with the arms.
pub const LETTERS: Dance = dance(
    2,
    &[
        pose(0, 1, (0, 0), [HIGH, HIGH]).feet(1, 1).happy(),
        pose(0, -1, (0, 1), [(0, -6), (0, -6)]),
        pose(2, 0, (1, 0), [(5, -4), (0, -6)]),
        pose(0, 2, (0, 0), [(2, -6), (2, -6)]).feet(2, 2).happy(),
    ],
);

/// Claws to one side and to the other.
pub const CLAWS: Dance = dance(
    2,
    &[
        pose(-3, 0, (-1, 0), [WAVE, (-2, -4)]).feet(2, 0).turned(Turn::Left),
        pose(-5, -1, (-2, 1), [HIGH, (-2, -3)]).turned(Turn::Left),
        pose(3, 0, (1, 0), [(-2, -4), WAVE]).feet(0, 2).turned(Turn::Right),
        pose(5, -1, (2, 1), [(-2, -3), HIGH]).turned(Turn::Right),
    ],
);

/// Showing the paw where the ring would be.
pub const RING: Dance = dance(
    1,
    &[
        pose(-2, 0, (0, 0), [HIP, (3, -5)]),
        pose(-2, -1, (0, 1), [HIP, (5, -5)]),
        pose(2, 0, (0, 0), [HIP, (3, -5)]),
        pose(2, -1, (0, 1), [HIP, (5, -5)]).winking(),
    ],
);
