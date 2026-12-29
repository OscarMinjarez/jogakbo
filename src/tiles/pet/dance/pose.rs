//! How the cat is in one moment of a dance, in fat pixels.

#[derive(Clone, Copy, PartialEq)]
pub enum Turn {
    Front,
    Left,
    Back,
    Right,
}

/// Where a paw goes from its shoulder: away from the body, and down.
pub type Paw = (i32, i32);

// raised, they go beside the head: they are too short to go over it
pub const UP: Paw = (3, -5);
pub const HIGH: Paw = (4, -6);
pub const OUT: Paw = (6, -1);
pub const WAVE: Paw = (5, -4);
pub const DOWN: Paw = (2, 3);
/// Over the body.
pub const HIP: Paw = (1, 5);
pub const CHEST: Paw = (-3, 3);
pub const CROSSED: Paw = (-6, 1);
pub const MOUTH: Paw = (-2, -2);
pub const CHEEK: Paw = (-1, -4);
/// Where both paws meet.
pub const HEART: Paw = (-4, 1);

#[derive(Clone, Copy)]
pub struct Pose {
    /// To the right of its place.
    pub across: i32,
    /// Over the ground; under 0, with its legs bent.
    pub height: i32,
    pub head: (i32, i32),
    pub paws: [Paw; 2],
    /// How much each foot is raised.
    pub feet: [i32; 2],
    pub turn: Turn,
    pub has_eyes_open: bool,
}

/// With its feet on the ground and its eyes open.
pub const fn pose(across: i32, height: i32, head: (i32, i32), paws: [Paw; 2]) -> Pose {
    Pose { across, height, head, paws, feet: [0, 0], turn: Turn::Front, has_eyes_open: true }
}

impl Pose {
    pub const fn feet(self, left: i32, right: i32) -> Pose {
        Pose { feet: [left, right], ..self }
    }

    pub const fn turned(self, turn: Turn) -> Pose {
        Pose { turn, ..self }
    }

    pub const fn blind(self) -> Pose {
        Pose { has_eyes_open: false, ..self }
    }
}
