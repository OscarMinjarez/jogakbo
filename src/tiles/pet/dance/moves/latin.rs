//! Of the parties with somebody to dance with.
use super::super::pose::*;
use super::{dance, Dance};

/// One, two, three, and the hip.
pub const CUMBIA: Dance = dance(
    2,
    &[
        pose(-5, 0, (0, 0), [OUT, CHEST]).feet(2, 0),
        pose(-3, 0, (1, 0), [CHEST, OUT]).feet(0, 2),
        pose(0, 0, (-1, 0), [OUT, CHEST]).feet(2, 0),
        pose(3, 1, (-2, 0), [WAVE, HIP]).feet(1, 3).happy(),
        pose(5, 0, (0, 0), [CHEST, OUT]).feet(0, 2),
        pose(3, 0, (-1, 0), [OUT, CHEST]).feet(2, 0),
        pose(0, 0, (1, 0), [CHEST, OUT]).feet(0, 2),
        pose(-3, 1, (2, 0), [HIP, WAVE]).feet(3, 1).happy(),
    ],
);

/// Turning, as when dancing with somebody.
pub const TURNS: Dance = dance(
    2,
    &[
        pose(-3, 0, (0, 0), [OUT, UP]).feet(2, 0),
        pose(-1, 1, (0, 0), [CHEST, HIGH]).feet(1, 1).turned(Turn::Left),
        pose(1, 1, (0, 0), [CHEST, HIGH]).feet(1, 1).turned(Turn::Back),
        pose(3, 1, (0, 0), [CHEST, HIGH]).feet(1, 1).turned(Turn::Right),
        pose(3, 0, (0, 0), [UP, OUT]).feet(0, 2),
        pose(1, 1, (0, 0), [HIGH, CHEST]).feet(1, 1).turned(Turn::Right),
        pose(-1, 1, (0, 0), [HIGH, CHEST]).feet(1, 1).turned(Turn::Back),
        pose(-3, 1, (0, 0), [HIGH, CHEST]).feet(1, 1).turned(Turn::Left),
    ],
);

/// Forward, back, and a turn under the arm.
pub const SALSA: Dance = dance(
    1,
    &[
        pose(-3, 0, (1, 0), [CHEST, OUT]).feet(3, 0),
        pose(-3, -1, (0, 1), [OUT, CHEST]),
        pose(-1, 0, (0, 0), [CHEST, OUT]).happy(),
        pose(2, 0, (-1, 0), [OUT, CHEST]).feet(0, 3),
        pose(3, -1, (0, 1), [CHEST, OUT]),
        pose(2, 0, (0, 0), [OUT, CHEST]).happy(),
        pose(1, 1, (0, 0), [CHEST, HIGH]).feet(1, 1).turned(Turn::Right),
        pose(0, 1, (0, 0), [CHEST, HIGH]).feet(1, 1).turned(Turn::Back),
        pose(-1, 1, (0, 0), [CHEST, HIGH]).feet(1, 1).turned(Turn::Left),
        pose(-1, 0, (0, 0), [OUT, HIGH]).happy(),
    ],
);

/// Three steps and the hip up, with the eyes closed, to each side.
pub const BACHATA: Dance = dance(
    2,
    &[
        pose(-1, 0, (0, 0), [CHEST, OUT]).feet(2, 0),
        pose(-3, 0, (0, 0), [CHEST, OUT]).feet(0, 2),
        pose(-5, 0, (0, 0), [CHEST, OUT]).feet(2, 0),
        pose(-5, 1, (3, 1), [HIP, WAVE]).feet(1, 4).closed(),
        pose(-3, 0, (0, 0), [OUT, CHEST]).feet(0, 2),
        pose(0, 0, (0, 0), [OUT, CHEST]).feet(2, 0),
        pose(3, 0, (0, 0), [OUT, CHEST]).feet(0, 2),
        pose(3, 1, (-3, 1), [WAVE, HIP]).feet(4, 1).closed(),
    ],
);

/// Marching with the hips.
pub const MERENGUE: Dance = dance(
    1,
    &[
        pose(-2, 0, (1, 0), [WAVE, CHEST]).feet(3, 0),
        pose(-1, -1, (0, 1), [OUT, HIP]),
        pose(2, 0, (-1, 0), [CHEST, WAVE]).feet(0, 3),
        pose(1, -1, (0, 1), [HIP, OUT]).happy(),
    ],
);

/// The feet do not stop, and the arms are always open.
pub const SAMBA: Dance = dance(
    1,
    &[
        pose(-4, 1, (1, 0), [WAVE, OUT]).feet(1, 4),
        pose(-3, 0, (0, 1), [OUT, WAVE]),
        pose(-1, 1, (-1, 0), [WAVE, OUT]).feet(4, 1).happy(),
        pose(1, 0, (0, 1), [OUT, WAVE]),
        pose(4, 1, (-1, 0), [OUT, WAVE]).feet(4, 1),
        pose(3, 0, (0, 1), [WAVE, OUT]),
        pose(1, 1, (1, 0), [OUT, WAVE]).feet(1, 4).happy(),
        pose(-1, 0, (0, 1), [WAVE, OUT]),
    ],
);

/// A long step, a stop, and the head to the other side.
pub const TANGO: Dance = dance(
    2,
    &[
        pose(-7, 0, (0, 0), [OUT, CHEST]).feet(0, 2).turned(Turn::Right),
        pose(-3, -1, (1, 0), [OUT, CHEST]).feet(2, 0).turned(Turn::Right),
        pose(2, 0, (0, 0), [OUT, CHEST]).feet(0, 2).turned(Turn::Right),
        pose(6, -2, (1, 1), [OUT, CHEST]).turned(Turn::Right).closed(),
        pose(6, 0, (0, 0), [CHEST, OUT]).turned(Turn::Left),
        pose(3, -1, (-1, 0), [CHEST, OUT]).feet(0, 2).turned(Turn::Left),
        pose(-2, 0, (0, 0), [CHEST, OUT]).feet(2, 0).turned(Turn::Left),
        pose(-7, -2, (-1, 1), [CHEST, OUT]).turned(Turn::Left).closed(),
    ],
);
