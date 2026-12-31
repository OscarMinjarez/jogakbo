//! The one in the middle stays up while the others go down around it; then all of them in a chain.
use super::super::{all, around, Cue};
use super::poses::*;

const CROUCHING: Pose = Pose { height: -4, ..side_left(BESIDE) };
/// Looking at the one in the middle.
const INWARDS: Pose = Pose { height: -4, ..to_right(BESIDE) };
const HEART: Paws = [DOWN, (-5, 0)];
/// They hold each other's arms.
const CHAIN_BELOW: Pose = kneeling([(9, -1), (9, -1)]);

const fn reaching(lean: i32, paws: Paws) -> Pose {
    Pose { height: -4, lean, head: (1, lean), ..side_left(paws) }
}

const fn inwards(paws: Paws) -> Pose {
    Pose { paws, ..INWARDS }
}

/// With the other knee on the ground.
const fn leg_ahead(lean: i32, paws: Paws) -> Pose {
    Pose { feet: [2, 0], ..reaching(lean, paws) }
}

pub const REACHING: &[Cue] = &[
    around(447.5, still(LOW), side_left([(7, -2), (4, 2)])),
    around(448.0, still([(3, 0), (3, 0)]), side_left([(7, -8), (9, -5)])),
    around(449.0, still(AT_CHIN), side_left([(6, -9), (7, -7)])),
    around(449.5, still(AT_CHIN), bent(side_left([(7, -8), (8, -6)]))),
    around(450.0, bent(still(AT_CHIN)), reaching(0, [(7, -8), (8, -6)])),
    around(451.0, still(AT_CHIN), reaching(0, [(8, -4), (8, -2)])),
    around(452.0, bent(still(AT_CHIN)), reaching(0, [(9, 0), (8, 1)])),
    around(453.0, still(AT_CHIN), reaching(0, [(7, 4), (6, 4)])),
    around(454.0, still([(5, 0), (3, -1)]), CROUCHING),
    around(454.5, still([DOWN, (-3, -1)]).happy(), CROUCHING),
    around(455.0, still(HEART).happy(), bent(side_left(BESIDE))),
    around(456.0, bent(still(HEART)).happy(), leg_ahead(0, BESIDE)),
    around(457.0, still(HEART).happy(), leg_ahead(0, BESIDE)),
    around(458.0, tilted(1, still(HEART)).happy(), leg_ahead(1, [(6, -1), (-3, 4)])),
    around(458.5, still(HEART).happy(), leg_ahead(4, [(8, 3), (-2, 4)])),
    around(459.5, tilted(-1, still(HEART)).happy(), leg_ahead(6, [(9, 4), (4, 4)])),
    around(460.0, still([DOWN, (1, -1)]), leg_ahead(6, [(9, 4), (4, 4)])),
    around(461.0, still([DOWN, (8, 2)]), kneeling([(5, 4), (3, 4)])),
    around(461.5, still(HIDDEN), kneeling(LOW).turned(Turn::Right)),
    around(462.5, bent(still(HIDDEN)), INWARDS),
    around(463.5, still(HIDDEN), INWARDS),
    around(464.5, still([(4, -7), (4, -7)]), inwards([(8, -3), (-3, 4)])),
    around(465.0, still([(1, -10), (1, -10)]).happy(), inwards([(4, -11), (-3, 4)])),
    around(466.0, still(OPEN).happy(), Pose { faces_us: true, ..inwards([(6, -4), (-3, 3)]) }),
    around(466.5, still([(4, 0), (4, 0)]), inwards([(6, -1), (4, 1)])),
    around(467.0, still(AT_CHIN), inwards([(6, -4), (5, -2)])),
    around(468.0, still([(3, -3), (3, -3)]).happy(), inwards([(8, -5), (7, -3)])),
    around(468.5, bent(still([(-1, -4), (1, -4)])), inwards([(6, -4), (6, -2)])),
    around(469.5, still([(1, -3), (2, -5)]).happy(), sitting(to_right([(8, -5), (7, -3)]))),
    around(470.0, bent(still(FISTS)), bent(to_right([(7, -4), (6, -2)]))),
    around(471.0, still([(2, -4), (2, -4)]).happy(), to_right([(8, -5), (7, -3)])),
    around(471.5, bent(still(FISTS)), to_right([(7, -4), (6, -2)])),
];

pub const CHAIN: &[Cue] = &[
    around(472.0, still([(7, 3), (3, 3)]).feet(0, 2), side_right(BESIDE).feet(2, 0)),
    around(473.0, still(LOW).feet(2, 0), side_right(BESIDE).feet(0, 3)),
    around(473.5, still(LOW).feet(0, 3), still(LOW).feet(2, 0)),
    around(474.5, still(LOW).feet(2, 0), still(LOW).feet(0, 2)),
    around(475.0, still(LOW).feet(0, 2), still(LOW).feet(2, 0)),
    all(475.5, still([(5, 4), (5, 4)])),
    all(476.5, still([(6, -2), (6, -2)])),
    all(477.0, still([(-3, -1), (-3, -1)])),
    all(478.0, still([(8, -1), (8, -1)])),
    all(478.5, still(OPEN)),
    all(480.0, bent(still(OPEN))),
    all(481.0, still(OPEN)),
    all(482.0, bent(still(OPEN))),
    all(483.0, still(OPEN)),
    all(484.0, bent(still(OPEN))),
    around(484.5, still([(4, 1), (4, 1)]), pose(0, -3, (0, 0), OPEN)),
    around(485.5, still([(-3, 4), (-3, 4)]), CHAIN_BELOW),
    around(486.5, still(LOW), kneeling([(8, 2), (8, 2)])),
    around(487.0, still(LOW).feet(0, 2), kneeling(LOW)),
    around(488.0, still(LOW).feet(4, 0), kneeling(LOW)),
    around(489.0, still(LOW).feet(0, 2), kneeling(LOW)),
    around(490.0, still([(5, 4), (5, 4)]).feet(2, 0), kneeling(LOW)),
    around(490.5, still([(-3, 3), (-2, 4)]), kneeling([(5, 3), (5, 3)])),
    around(491.0, still([(0, -1), (1, 0)]), CHAIN_BELOW),
    around(492.0, still([(5, 5), (5, 5)]), CHAIN_BELOW),
    around(493.0, lean(1, [(5, 5), (5, 5)]).happy(), tilted(1, CHAIN_BELOW)),
    around(494.0, bent(lean(-1, [(5, 5), (5, 5)])).happy(), tilted(2, CHAIN_BELOW)),
    around(495.0, lean(1, [(5, 5), (5, 5)]).happy(), tilted(1, CHAIN_BELOW)),
    around(495.5, still([(4, 4), (4, 4)]), kneeling([(6, 3), (6, 3)])),
    around(496.5, bent(still([(1, -6), (3, -7)])), kneeling([(4, 0), DOWN])),
    around(497.0, still([(1, -10), (1, -10)]).happy(), kneeling([(3, -9), DOWN])),
    around(497.5, still([(8, -5), (8, -5)]).happy(), kneeling([(9, -2), DOWN])),
    around(498.5, still([(5, -5), (5, -5)]), kneeling([(6, 1), DOWN])),
    around(499.0, still([(-4, -2), (-4, -2)]), kneeling(AT_CHIN)),
    around(500.0, still([(5, -5), (5, -5)]).happy(), kneeling([(2, -3), (2, -3)])),
    around(500.5, bent(still(FISTS)).happy(), pose(0, -3, (0, 0), FISTS)),
    around(501.5, still(PALMS).happy(), bent(still(PALMS))),
    around(502.5, bent(still(FISTS)).happy(), still(FISTS)),
    around(503.5, still(PALMS).happy(), still(PALMS)),
    around(504.0, lean(1, [(0, -3), (1, -4)]).happy(), side_left([(8, 1), (6, 2)]).feet(0, 4)),
    around(505.0, bent(still(PALMS)).happy(), side_left(AHEAD).leaning(5)),
    around(505.5, still(FISTS).happy(), side_left(AHEAD).leaning(1)),
    around(506.0, still([(-2, -4), (-2, -4)]).happy(), side_left(AHEAD)),
    around(507.0, bent(still(PALMS)).happy(), side_left(AHEAD).leaning(5)),
    around(507.5, still([(-2, -2), (-2, -2)]), side_left([(9, 1), (7, 2)])),
    around(508.5, bent(lean(-1, LOW)).turned(Turn::Left).feet(0, 2), side_left(BESIDE).feet(0, 3)),
    around(509.0, still(LOW).turned(Turn::Left), side_left(BESIDE).feet(2, 0)),
    all(509.5, still(LOW).feet(2, 0).happy()),
    all(510.5, still(LOW).feet(0, 2)),
    all(511.0, still([(3, 4), (3, 4)]).feet(2, 0)),
];
