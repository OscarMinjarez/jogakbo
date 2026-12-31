//! The vocabulary of this dance. Left and right are those of whoever looks at it.
pub use super::super::super::pose::*;

pub type Paws = [Paw; 2];

pub const LOW: Paws = [(2, 4), (2, 4)];
pub const HIPS: Paws = [HIP, HIP];
/// Hands behind the back.
pub const HIDDEN: Paws = [(0, 4), (0, 4)];
pub const FOLDED: Paws = [(-5, 2), (-5, 3)];
pub const HUG: Paws = [(-6, 0), (-6, 2)];
pub const CROSSED_LOW: Paws = [(-3, 5), (-3, 5)];
pub const OPEN: Paws = [(10, -1), (10, -1)];
pub const OPEN_LOW: Paws = [(7, 4), (7, 4)];
pub const ARMS_UP: Paws = [(4, -9), (4, -9)];
/// Together over the head.
pub const ARCH: Paws = [(1, -9), (1, -9)];
pub const FISTS: Paws = [(1, -2), (1, -2)];
pub const PALMS: Paws = [(1, -4), (1, -4)];
pub const AT_CHIN: Paws = [(-3, -2), (-3, -2)];
/// The face leans on a paw, and the other one holds that elbow.
pub const ON_LEFT_PAW: Paws = [CHEEK, (-5, 2)];
pub const ON_RIGHT_PAW: Paws = [(-5, 2), CHEEK];

// in profile, both go forwards from the middle of the body
pub const AHEAD: Paws = [(11, -1), (11, 0)];
pub const BELLY: Paws = [(5, 2), (-2, 4)];
pub const CLAP: Paws = [(8, -8), (9, -6)];
pub const BESIDE: Paws = [(-3, 4), (-3, 4)];

pub const fn still(paws: Paws) -> Pose {
    pose(0, 0, (0, 0), paws)
}

/// The shoulders go to one side and the hips to the other one: to the left if it is negative.
pub const fn lean(to: i32, paws: Paws) -> Pose {
    pose(-to / 2, 0, (to / 2, 0), paws).leaning(to)
}

/// With the legs open.
pub const fn wide(to: i32, paws: Paws) -> Pose {
    lean(to, paws).spread(5, 5)
}

/// With the knees bent.
pub const fn bent(pose: Pose) -> Pose {
    Pose { height: pose.height - 2, ..pose }
}

pub const fn kneeling(paws: Paws) -> Pose {
    pose(0, -4, (0, 3), paws)
}

/// In the air, with both feet.
pub const fn jumping(pose: Pose) -> Pose {
    Pose { height: 2, feet: [2, 2], ..pose }
}

// in profile
pub const fn to_left(paws: Paws) -> Pose {
    still(paws).turned(Turn::ProfileLeft)
}

pub const fn to_right(paws: Paws) -> Pose {
    still(paws).turned(Turn::ProfileRight)
}

/// In profile, but looking at the audience.
pub const fn side_left(paws: Paws) -> Pose {
    Pose { faces_us: true, ..to_left(paws) }
}

pub const fn side_right(paws: Paws) -> Pose {
    Pose { faces_us: true, ..to_right(paws) }
}

/// In profile, with the hips behind as if it were going to sit down.
pub const fn sitting(pose: Pose) -> Pose {
    Pose { height: -3, lean: 2, ..pose }
}

/// In profile, with the back almost horizontal.
pub const fn bowing(pose: Pose) -> Pose {
    Pose { height: -1, lean: 6, head: (3, 6), ..pose }
}

pub const fn from_behind(paws: Paws) -> Pose {
    still(paws).turned(Turn::Back)
}

/// With the head to one side.
pub const fn tilted(to: i32, pose: Pose) -> Pose {
    Pose { head: (pose.head.0 + to, pose.head.1 + 1), ..pose }
}
