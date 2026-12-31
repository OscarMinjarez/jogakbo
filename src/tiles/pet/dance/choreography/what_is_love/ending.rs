//! Kicks with their hands on their hips, one behind the other, and the picture of the beginning.
use super::super::{all, around, with_sides, Cue};
use super::poses::*;

const LOW_HIPS: Pose = Pose { height: -3, ..still(HIPS) };
const HIGH_HIPS: Pose = Pose { height: 1, ..still(HIPS) };
const KNEELING_LOW: Pose = kneeling(CROSSED_LOW);

/// Hopping on the other foot.
const fn kick(to: i32, feet: [i32; 2], spread: [i32; 2]) -> Pose {
    Pose { height: 1, feet, spread, ..lean(to, HIPS) }
}

pub const KICKS: &[Cue] = &[
    all(512.0, bent(still(HIPS))),
    all(512.5, tilted(-1, kick(-2, [0, 4], [0, 6]))),
    all(513.5, tilted(1, kick(1, [0, 6], [0, 4]))),
    all(514.0, kick(0, [2, 0], [0, 0])),
    all(514.5, kick(0, [0, 6], [0, 1])),
    all(515.5, jumping(still(HIPS)).happy()),
    all(516.0, kick(0, [6, 0], [1, 0])),
    all(517.0, kick(0, [3, 0], [3, 0])),
    all(517.5, tilted(1, kick(1, [6, 0], [2, 0]))),
    all(518.0, tilted(-1, kick(-1, [5, 0], [5, 0]))),
    all(519.0, kick(0, [0, 3], [0, 0])),
    all(519.5, tilted(1, kick(2, [6, 0], [4, 0]))),
    all(520.5, kick(0, [2, 0], [4, 0])),
    // some go down while the others go up
    with_sides(521.0, HIGH_HIPS, LOW_HIPS),
    with_sides(522.0, bent(still(HIPS)), tilted(1, LOW_HIPS)),
    with_sides(522.5, LOW_HIPS, HIGH_HIPS.happy()),
    with_sides(523.5, tilted(-1, LOW_HIPS), HIGH_HIPS),
    all(524.0, lean(1, HIPS)),
    with_sides(524.5, still(HIPS), bent(lean(1, HIPS))),
    with_sides(525.5, HIGH_HIPS.happy(), LOW_HIPS),
    with_sides(526.0, HIGH_HIPS, tilted(-1, LOW_HIPS)),
    with_sides(526.5, LOW_HIPS, HIGH_HIPS.happy()),
    with_sides(527.5, bent(still(HIPS)), still(HIPS)),
];

/// The one in the middle stays up, and the others kneel with an arm at each time.
pub const ARMS: &[Cue] = &[
    all(528.0, still([(4, -1), (3, 0)])),
    all(529.0, bent(lean(-1, [(6, 2), (7, 2)]))),
    with_sides(529.5, still([(3, 0), (3, 0)]), bent(still([(5, -1), (5, 0)]))),
    with_sides(530.5, still([(6, -5), (1, -4)]), kneeling([(6, -5), (2, -2)])),
    with_sides(531.0, still([(0, -4), (7, -7)]).happy(), kneeling([(1, -5), (7, -7)]).happy()),
    with_sides(531.5, still([(7, -7), (0, -4)]).happy(), kneeling([(7, -6), (2, -5)])),
    with_sides(532.5, side_left([(5, 1), (3, -7)]).feet(0, 2), kneeling([(5, -6), (5, -7)]).happy()),
    with_sides(533.0, side_left([(4, 2), (4, -4)]), kneeling([(2, -5), (7, -6)])),
    with_sides(534.0, side_left(BELLY), kneeling([(7, -6), (2, -5)])),
    with_sides(534.5, sitting(side_left(BELLY)), kneeling([(2, -5), (7, -7)]).happy()),
    with_sides(535.0, side_left(BELLY), kneeling([(7, -6), (3, -5)])),
    with_sides(536.0, still([(-2, 1), (3, 3)]).turned(Turn::Left), kneeling([(1, -4), (4, -5)])),
    with_sides(536.5, wide(-2, [(3, 3), (5, -5)]), KNEELING_LOW),
    with_sides(537.5, tilted(-1, wide(-1, [(4, -1), HIP])), KNEELING_LOW),
    with_sides(538.0, wide(1, [(6, 2), HIP]).happy(), KNEELING_LOW),
    with_sides(539.0, tilted(-1, wide(-2, [(3, -2), HIP])), KNEELING_LOW),
    with_sides(539.5, still(LOW).feet(0, 2).happy(), pose(0, -3, (0, 0), CROSSED_LOW)),
    with_sides(540.0, still(LOW).feet(2, 0), bent(still(LOW))),
    around(541.0, still(LOW).feet(0, 2).happy(), side_right(BESIDE).feet(0, 3)),
    around(541.5, still([(6, 3), (6, 3)]).feet(2, 0), side_right(BESIDE).feet(3, 0)),
    around(542.5, still(LOW).feet(0, 2), side_right(BESIDE).feet(0, 3)),
    around(543.0, still(LOW).feet(2, 0), side_right(BESIDE).feet(2, 0)),
];

pub const ONE_BEHIND_THE_OTHER: &[Cue] = &[
    all(543.5, still(HIPS)),
    all(544.5, kick(0, [0, 3], [0, 3])),
    all(545.0, kick(0, [0, 6], [0, 2])),
    all(546.0, still(HIPS)),
    all(546.5, kick(0, [5, 0], [0, 0])),
    all(547.5, kick(0, [0, 4], [0, 0])),
    all(548.0, kick(0, [5, 0], [0, 0])),
    all(548.5, still(HIPS)),
    all(549.5, kick(-1, [0, 5], [0, 5])),
    all(550.0, tilted(1, kick(-1, [0, 6], [0, 7]))),
    all(551.0, still(HIPS)),
    all(551.5, kick(1, [6, 0], [5, 0])),
    all(552.0, kick(1, [5, 0], [3, 0])),
    all(553.0, bent(lean(1, HIPS))),
    all(553.5, jumping(still(HIPS)).happy()),
    all(554.5, tilted(-1, lean(-1, HIPS))),
    all(555.0, LOW_HIPS.happy()),
    all(556.0, tilted(1, LOW_HIPS)),
    all(556.5, jumping(still(HIPS)).happy()),
    all(557.0, tilted(-1, lean(1, HIPS))),
    all(558.0, bent(tilted(1, lean(-2, HIPS))).happy()),
    all(558.5, jumping(lean(2, HIPS)).happy()),
    all(559.5, LOW_HIPS.happy()),
    all(560.0, still([(4, 1), (4, 1)]).happy()),
    all(560.5, bent(still([(8, 2), (8, 2)])).happy()),
    all(561.5, pose(0, -3, (1, 0), [(7, 1), (8, 1)]).happy()),
    all(562.0, kneeling([(8, -4), (2, -4)]).happy()),
    all(563.0, kneeling([(3, -5), (7, -7)]).happy()),
    all(563.5, kneeling([(6, -7), (5, -7)]).happy()),
    all(564.5, kneeling([(5, -6), (3, -4)])),
    all(565.0, KNEELING_LOW),
    all(566.0, KNEELING_LOW.happy()),
];

/// The one in front kneels with its chin on a paw, as in the beginning.
pub const PICTURE: &[Cue] = &[
    all(567.5, pose(0, -3, (0, 0), [(-3, 3), (-3, 3)])),
    all(568.5, bent(still([(-1, 4), (-1, 4)]))),
    all(569.0, still([(8, 3), (8, 3)]).feet(2, 0)),
    all(570.0, still(LOW).feet(0, 2)),
    all(570.5, still(HIDDEN).feet(2, 0)),
    all(571.5, still(HIDDEN).feet(0, 2)),
    around(573.0, bent(still([(-2, 4), (-2, 4)])), still(LOW)),
    around(573.5, kneeling([(7, 4), (7, 4)]).happy(), still(LOW)),
    with_sides(574.0, kneeling([(-4, 1), (3, -4)]).happy(), still([(-5, 2), (3, -3)])),
    with_sides(575.0, tilted(2, kneeling(ON_RIGHT_PAW)).happy(), tilted(2, still(ON_RIGHT_PAW))),
    with_sides(575.5, kneeling([CHEEK, CHEEK]), still([(-2, -1), (3, -1)])),
    with_sides(576.5, tilted(-2, kneeling(ON_LEFT_PAW)), tilted(-2, still(ON_LEFT_PAW))),
    with_sides(580.5, tilted(-2, kneeling(ON_LEFT_PAW)).winking(), tilted(-2, still(ON_LEFT_PAW)).winking()),
    with_sides(583.0, tilted(-2, kneeling(ON_LEFT_PAW)).happy(), tilted(-2, still(ON_LEFT_PAW)).happy()),
];
