//! The dances: the poses of each one, that are repeated.
use super::pose::*;

pub struct Dance {
    /// Steps that each pose lasts.
    pub pace: i32,
    pub poses: &'static [Pose],
}

const fn dance(pace: i32, poses: &'static [Pose]) -> Dance {
    Dance { pace, poses }
}

impl Dance {
    pub fn pose(&self, step: i32) -> Pose {
        self.poses[(step / self.pace) as usize % self.poses.len()]
    }
}

/// For anything.
pub const BOUNCE: Dance = dance(
    2,
    &[
        pose(0, 0, (-1, 0), [UP, DOWN]),
        pose(0, 2, (0, 0), [UP, DOWN]).feet(2, 0).blind(),
        pose(0, 0, (1, 0), [DOWN, UP]),
        pose(0, 2, (0, 0), [DOWN, UP]).feet(0, 2).blind(),
    ],
);

/// Both paws up, as in front of a stage.
pub const JUMP: Dance = dance(
    1,
    &[
        pose(0, -1, (0, 1), [WAVE, WAVE]),
        pose(0, 3, (0, 0), [HIGH, HIGH]).feet(3, 3),
        pose(0, 5, (0, -1), [HIGH, HIGH]).feet(5, 5).blind(),
        pose(0, 2, (0, 0), [HIGH, HIGH]).feet(2, 2),
    ],
);

/// The head goes down with every beat. The paws are for the guitar.
pub const HEADBANG: Dance = dance(
    1,
    &[
        pose(0, 0, (0, -1), [CHEST, (4, 0)]),
        pose(0, 0, (-1, 2), [CHEST, (4, 0)]).blind(),
        pose(0, 0, (-1, 4), [CHEST, (5, -1)]).blind(),
        pose(0, 0, (0, 1), [CHEST, (5, -1)]).blind(),
    ],
);

/// Walking with the guitar, and one leg up.
pub const RIFF: Dance = dance(
    2,
    &[
        pose(-3, 0, (-1, 0), [CHEST, (5, -1)]),
        pose(-1, 1, (0, 1), [CHEST, (4, 0)]).feet(3, 1).blind(),
        pose(2, 0, (1, 0), [CHEST, (5, -1)]),
        pose(1, 1, (0, 1), [CHEST, (4, 0)]).feet(1, 3).blind(),
    ],
);

/// Sharp steps that everybody in the group does at once.
pub const SHARP: Dance = dance(
    2,
    &[
        pose(-5, 0, (-1, 0), [OUT, CROSSED]),
        pose(-5, -1, (-1, 1), [CROSSED, CROSSED]).blind(),
        pose(0, 2, (0, 0), [HIGH, HIP]).feet(2, 2),
        pose(5, 0, (1, 0), [CROSSED, OUT]),
        pose(5, -1, (1, 1), [CROSSED, CROSSED]).blind(),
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
        pose(0, -1, (0, 1), [CHEST, CHEST]).blind(),
        pose(0, 1, (0, 0), [OUT, OUT]).turned(Turn::Left),
        pose(0, 2, (0, 0), [OUT, OUT]).feet(2, 2).turned(Turn::Back),
        pose(0, 1, (0, 0), [OUT, OUT]).turned(Turn::Right),
        pose(0, 0, (0, 0), [HIP, UP]),
    ],
);

/// A heart with the paws, over the head and at the cheeks.
pub const HEARTS: Dance = dance(
    3,
    &[
        pose(-3, 0, (-2, 0), [(-2, -14), (-2, -14)]),
        pose(3, 0, (2, 0), [(-2, -14), (-2, -14)]).blind(),
        pose(-2, 1, (-1, 0), [(-1, -4), (-1, -4)]).feet(1, 3),
        pose(2, 1, (1, 0), [(-1, -4), (-1, -4)]).feet(3, 1).blind(),
    ],
);

/// Pointing here and there while moving the hips.
pub const POINT: Dance = dance(
    2,
    &[
        pose(-3, 0, (-1, 0), [HIP, UP]),
        pose(-1, 1, (0, 0), [HIP, WAVE]).feet(1, 3),
        pose(-3, 0, (-1, 0), [HIP, UP]).blind(),
        pose(3, 0, (1, 0), [UP, HIP]),
        pose(1, 1, (0, 0), [WAVE, HIP]).feet(3, 1),
        pose(3, 0, (1, 0), [UP, HIP]).blind(),
    ],
);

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
        pose(1, -1, (0, 0), [HIP, UP]).blind(),
        pose(2, -2, (1, 1), [HIP, UP]),
        pose(0, -1, (0, 0), [HIP, UP]).blind(),
    ],
);

/// One, two, three, and the hip.
pub const CUMBIA: Dance = dance(
    2,
    &[
        pose(-5, 0, (0, 0), [OUT, CHEST]).feet(2, 0),
        pose(-3, 0, (1, 0), [CHEST, OUT]).feet(0, 2),
        pose(0, 0, (-1, 0), [OUT, CHEST]).feet(2, 0),
        pose(3, 1, (-2, 0), [WAVE, HIP]).feet(1, 3).blind(),
        pose(5, 0, (0, 0), [CHEST, OUT]).feet(0, 2),
        pose(3, 0, (-1, 0), [OUT, CHEST]).feet(2, 0),
        pose(0, 0, (1, 0), [CHEST, OUT]).feet(0, 2),
        pose(-3, 1, (2, 0), [HIP, WAVE]).feet(3, 1).blind(),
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
        pose(-4, 0, (-1, 0), [(-1, -11), OUT]).feet(0, 4),
        pose(-1, 3, (0, 0), [(-1, -11), WAVE]).feet(3, 3).blind(),
        pose(4, 0, (1, 0), [(-1, -11), OUT]).feet(4, 0),
        pose(1, 3, (0, 0), [(-1, -11), WAVE]).feet(3, 3).blind(),
    ],
);

/// With the microphone in the right paw.
pub const SING: Dance = dance(
    4,
    &[
        pose(-1, 0, (-1, 0), [OUT, MOUTH]).blind(),
        pose(0, 0, (0, 0), [WAVE, MOUTH]),
        pose(1, 0, (1, 0), [CHEST, MOUTH]).blind(),
        pose(0, 0, (0, -1), [UP, MOUTH]).blind(),
    ],
);

/// Looking at the audience with a paw in the air, a turn, and another song.
pub const SHOW: Dance = dance(
    2,
    &[
        pose(-4, 0, (-1, 0), [HIGH, MOUTH]),
        pose(-2, 1, (0, 0), [WAVE, MOUTH]).feet(3, 1).blind(),
        pose(0, 1, (0, 0), [OUT, OUT]).turned(Turn::Left),
        pose(0, 1, (0, 0), [OUT, OUT]).turned(Turn::Back),
        pose(0, 1, (0, 0), [OUT, OUT]).turned(Turn::Right),
        pose(3, 0, (1, 0), [OUT, MOUTH]).blind(),
        pose(4, 0, (1, -1), [HIGH, MOUTH]),
        pose(1, 0, (0, 0), [HIP, MOUTH]).blind(),
    ],
);

/// Slowly, with its eyes closed.
pub const SWAY: Dance = dance(
    5,
    &[
        pose(-2, 0, (-2, 0), [HIP, HIP]).blind(),
        pose(0, 0, (0, 1), [HIP, HIP]).blind(),
        pose(2, 0, (2, 0), [HIP, HIP]).blind(),
        pose(0, 0, (0, 1), [HIP, HIP]),
    ],
);

/// Snapping its fingers.
pub const SNAP: Dance = dance(
    3,
    &[
        pose(-1, 0, (-1, 0), [WAVE, HIP]),
        pose(-1, -1, (-1, 1), [OUT, HIP]).feet(0, 2).blind(),
        pose(1, 0, (1, 0), [HIP, WAVE]),
        pose(1, -1, (1, 1), [HIP, OUT]).feet(2, 0).blind(),
    ],
);

/// In front of an orchestra.
pub const CONDUCT: Dance = dance(
    3,
    &[
        pose(0, 0, (0, 0), [WAVE, UP]).blind(),
        pose(-1, 0, (-1, 1), [DOWN, (4, 1)]),
        pose(0, 0, (0, 0), [OUT, OUT]).blind(),
        pose(1, 0, (1, 0), [UP, WAVE]),
    ],
);

/// One finger up and one down, as in a movie.
pub const FEVER: Dance = dance(
    2,
    &[
        pose(-2, 0, (1, 0), [HIP, (5, -10)]),
        pose(0, 0, (0, 0), [HIP, CHEST]).feet(0, 2),
        pose(-2, 0, (1, 0), [HIP, (5, -10)]).blind(),
        pose(2, 0, (-1, 0), [(5, -10), HIP]),
        pose(0, 0, (0, 0), [CHEST, HIP]).feet(2, 0),
        pose(2, 0, (-1, 0), [(5, -10), HIP]).blind(),
    ],
);

/// Relaxed, bending the knees.
pub const SKANK: Dance = dance(
    3,
    &[
        pose(-2, -1, (-1, 1), [CHEST, OUT]).blind(),
        pose(-1, 1, (0, 0), [OUT, CHEST]).feet(3, 1),
        pose(2, -1, (1, 1), [OUT, CHEST]).blind(),
        pose(1, 1, (0, 0), [CHEST, OUT]).feet(1, 3),
    ],
);
