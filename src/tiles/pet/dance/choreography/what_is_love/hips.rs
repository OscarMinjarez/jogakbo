//! What goes before each chorus: the hips from side to side, a kick, a bow, and an arm that goes down.
use super::super::{all, with_sides, Cue};
use super::poses::*;

const DOWN_TO_CHIN: Paw = (-4, -2);
const TO_THE_BELLY: Paws = [(-3, 3), (-4, 2)];

const fn bow(lean: i32) -> Pose {
    Pose { height: -1, lean, head: (2, lean - 1), ..side_right([(-1, 4), (0, 4)]) }
}

pub const SIDE_TO_SIDE: &[Cue] = &[
    all(96.0, still([(4, 3), (3, 4)]).feet(0, 3).spread(3, 0)),
    all(97.0, bent(lean(-1, [HIP, (2, 6)]))),
    all(97.5, tilted(1, bent(lean(1, [HIP, (0, 6)])))),
    all(99.0, still([HIP, (2, 5)])),
    all(99.5, lean(1, HIPS)),
    all(100.0, still(HIPS).feet(4, 0).spread(6, 0)),
    all(101.0, still(HIPS).feet(1, 0).spread(3, 2)),
    all(101.5, wide(-1, HIPS)),
    all(102.0, wide(2, HIPS)),
    all(103.0, wide(3, HIPS)),
    all(104.0, lean(3, HIPS).feet(3, 0).spread(7, 3)),
    all(104.5, wide(2, HIPS)),
    all(105.5, wide(1, HIPS)),
    all(106.0, wide(-1, HIPS)),
    all(107.0, wide(-2, HIPS)),
    all(107.5, lean(-2, HIPS).feet(0, 2).spread(3, 7)),
    all(108.0, tilted(-2, lean(-3, HIPS)).feet(0, 6).spread(0, 8).turned(Turn::Left)),
    all(108.5, lean(-1, HIPS).feet(0, 3).spread(0, 3).turned(Turn::Left)),
    all(109.0, still(HIPS).turned(Turn::Right)),
    all(109.5, bow(4)),
    all(110.0, bow(6)),
    all(111.0, side_right([(-1, 4), (0, 4)])),
];

const ARM_UP: Paws = [HIP, (3, -10)];

pub const ARM_DOWN: &[Cue] = &[
    all(112.0, still(HIPS).feet(0, 2).spread(0, 3)),
    all(112.5, wide(0, HIPS)),
    all(113.0, lean(1, HIPS).feet(0, 3)),
    all(114.0, still(HIPS).feet(3, 0).spread(3, 3)),
    all(114.5, still(HIPS).feet(0, 2)),
    all(115.5, lean(-1, [HIP, (4, -7)])),
    all(116.0, lean(-1, ARM_UP).happy()),
    all(116.5, still([HIP, (3, -7)])),
    all(117.0, still([HIP, (-3, -5)])),
    all(117.5, still([HIP, DOWN_TO_CHIN])),
    all(118.5, still(TO_THE_BELLY)),
    all(120.0, bent(still([(-4, 4), (-5, 3)]))),
    all(120.5, still([(3, 3), (3, 3)]).feet(3, 0)),
    all(121.0, tilted(1, wide(1, HIPS)).turned(Turn::Right)),
    all(122.5, tilted(2, wide(2, HIPS)).turned(Turn::Right)),
    all(124.0, wide(1, [HIP, (6, 3)]).turned(Turn::Right)),
];

/// The second time, those of the sides do it on their knees.
pub const ARM_DOWN_KNEELING: &[Cue] = &[
    all(112.0, still(HIPS).feet(0, 2).spread(0, 3)),
    all(112.5, wide(0, HIPS)),
    with_sides(113.0, lean(1, HIPS).feet(0, 3), bent(still(HIPS))),
    with_sides(114.0, still(HIPS).feet(3, 0), kneeling(HIPS)),
    with_sides(115.5, lean(-1, [HIP, (4, -7)]), kneeling([HIP, (4, -7)])),
    with_sides(116.0, lean(-1, ARM_UP).happy(), kneeling(ARM_UP).happy()),
    with_sides(116.5, still([HIP, (3, -7)]), kneeling([HIP, (3, -7)])),
    with_sides(117.0, still([HIP, (-3, -5)]), kneeling([HIP, (-3, -5)])),
    with_sides(117.5, still([HIP, DOWN_TO_CHIN]), kneeling([HIP, DOWN_TO_CHIN])),
    with_sides(118.5, still(TO_THE_BELLY), kneeling(TO_THE_BELLY)),
    with_sides(120.0, bent(still([(-4, 4), (-5, 3)])), kneeling([(-4, 4), (-5, 3)])),
    with_sides(120.5, still([(3, 3), (3, 3)]), kneeling([(3, 3), (4, 2)])),
    with_sides(121.0, tilted(1, wide(1, HIPS)).turned(Turn::Right), kneeling(HIPS).turned(Turn::Right)),
    with_sides(122.5, tilted(2, wide(2, HIPS)).turned(Turn::Right), kneeling(HIPS).turned(Turn::Right)),
    with_sides(124.0, wide(1, [HIP, (6, 3)]).turned(Turn::Right), kneeling(OPEN_LOW)),
];
