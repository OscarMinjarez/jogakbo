//! How the cat is in one moment of a dance, in fat pixels.
pub use super::super::face::Eyes;
use crate::tiles::music::Voice;

#[derive(Clone, Copy, PartialEq)]
pub enum Turn {
    Front,
    Left,
    Back,
    Right,
    /// Completely: then both paws go forwards from the middle of the body, and the second foot is behind.
    ProfileLeft,
    ProfileRight,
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
pub const CLASPED: Paw = (-4, 0);

/// Between two positions, an arm that goes up or down more than this passes beside the body.
const LONG_WAY: i32 = 6;
/// How far it goes in the calm parts of a song.
const CALM_ACROSS: i32 = 3;
const CALM_HEIGHT: i32 = 1;
/// How much higher it jumps when the song is at its loudest.
const EXTRA_HEIGHT: i32 = 2;

#[derive(Clone, Copy)]
pub struct Pose {
    /// To the right of its place.
    pub across: i32,
    /// Over the ground; under 0, with its legs bent.
    pub height: i32,
    /// How far the shoulders are from being over the hips: to the right or, in profile, forwards.
    pub lean: i32,
    pub head: (i32, i32),
    pub paws: [Paw; 2],
    /// How much each foot is raised.
    pub feet: [i32; 2],
    /// How far apart each foot is from its place.
    pub spread: [i32; 2],
    pub turn: Turn,
    /// In profile, with its face to the audience.
    pub faces_us: bool,
    pub eyes: Eyes,
}

/// With its feet on the ground and its eyes open.
pub const fn pose(across: i32, height: i32, head: (i32, i32), paws: [Paw; 2]) -> Pose {
    Pose {
        across,
        height,
        lean: 0,
        head,
        paws,
        feet: [0, 0],
        spread: [0, 0],
        turn: Turn::Front,
        faces_us: false,
        eyes: Eyes::Open,
    }
}

impl Pose {
    pub const fn feet(self, left: i32, right: i32) -> Pose {
        Pose { feet: [left, right], ..self }
    }

    pub const fn spread(self, left: i32, right: i32) -> Pose {
        Pose { spread: [left, right], ..self }
    }

    pub const fn leaning(self, lean: i32) -> Pose {
        Pose { lean, ..self }
    }

    pub const fn turned(self, turn: Turn) -> Pose {
        Pose { turn, ..self }
    }

    pub const fn happy(self) -> Pose {
        Pose { eyes: Eyes::Happy, ..self }
    }

    pub const fn closed(self) -> Pose {
        Pose { eyes: Eyes::Closed, ..self }
    }

    pub const fn winking(self) -> Pose {
        Pose { eyes: Eyes::Wink, ..self }
    }

    pub const fn is_profile(&self) -> bool {
        matches!(self.turn, Turn::ProfileLeft | Turn::ProfileRight)
    }

    /// As it is seen in a mirror.
    pub const fn mirrored(self) -> Pose {
        let turn = match self.turn {
            Turn::Left => Turn::Right,
            Turn::Right => Turn::Left,
            Turn::ProfileLeft => Turn::ProfileRight,
            Turn::ProfileRight => Turn::ProfileLeft,
            turn => turn,
        };
        let across = -self.across;
        // in profile, the rest is counted forwards
        if self.is_profile() {
            return Pose { across, turn, ..self };
        }
        let ([left, right], [left_foot, right_foot]) = (self.paws, self.feet);
        Pose {
            across,
            turn,
            lean: -self.lean,
            head: (-self.head.0, self.head.1),
            paws: [right, left],
            feet: [right_foot, left_foot],
            spread: [self.spread[1], self.spread[0]],
            ..self
        }
    }

    /// With the head a little lower.
    pub fn nodding(self, is_down: bool) -> Pose {
        Pose { head: (self.head.0, self.head.1 + i32::from(is_down)), ..self }
    }

    /// The same, without big movements.
    pub fn calmed(self) -> Pose {
        Pose {
            across: self.across.clamp(-CALM_ACROSS, CALM_ACROSS),
            height: self.height.clamp(-CALM_HEIGHT, CALM_HEIGHT),
            feet: self.feet.map(|raised| raised.min(CALM_HEIGHT)),
            ..self
        }
    }

    /// The same, with higher jumps.
    pub fn livened(self) -> Pose {
        if self.height <= 0 {
            return self;
        }
        let higher = |raised: i32| if raised > 0 { raised + EXTRA_HEIGHT } else { 0 };
        Pose { height: self.height + EXTRA_HEIGHT, feet: self.feet.map(higher), ..self }
    }

    /// Giving all in a long note, with its head back.
    pub fn holding(self) -> Pose {
        if self.is_profile() {
            return self.closed();
        }
        Pose { height: self.height.min(0), head: (0, -2), feet: [0, 0], ..self }.closed()
    }

    /// With the microphone where it has to be: it sings to the audience, and turns around between two
    /// lines. A paw that is in the air stays there.
    pub fn with_microphone(self, voice: Voice) -> Pose {
        let [left, right] = self.paws;
        let singing = if right.1 >= OUT.1 { MOUTH } else { right };
        match voice {
            Voice::Singing(_) | Voice::Holding(_) => {
                Pose { paws: [left, singing], turn: Turn::Front, ..self }
            }
            Voice::Quiet if right == MOUTH => Pose { paws: [left, CHEST], eyes: Eyes::Open, ..self },
            _ => self,
        }
    }

    /// With what it blows where it has to be: away from the mouth to sing, and in it when nobody does.
    pub fn with_wind_instrument(self, voice: Voice) -> Pose {
        let [left, right] = self.paws;
        let lowered = |paw: Paw| if paw == MOUTH { CHEST } else { paw };
        match voice {
            Voice::Singing(_) | Voice::Holding(_) => Pose { paws: [lowered(left), lowered(right)], ..self },
            Voice::Quiet if right == HIP => Pose { paws: [left, MOUTH], ..self },
            _ => self,
        }
    }

    /// How much it has to move to become another one.
    pub fn distance(&self, other: &Pose) -> i32 {
        let between = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs() + (a.1 - b.1).abs();
        between((self.across, self.height), (other.across, other.height))
            + between(self.head, other.head)
            + between(self.paws[0], other.paws[0])
            + between(self.paws[1], other.paws[1])
            + between(self.feet.into(), other.feet.into())
    }

    /// On its way to the next one.
    pub fn halfway(self, next: Pose) -> Pose {
        // the paws do not mean the same
        if self.is_profile() != next.is_profile() || self.is_profile() && self.turn != next.turn {
            return next;
        }
        let both = |from: (i32, i32), to: (i32, i32)| (middle(from.0, to.0), middle(from.1, to.1));
        let paw = |i: usize| {
            let (from, to) = (self.paws[i], next.paws[i]);
            let (away, down) = both(from, to);
            if (from.1 - to.1).abs() > LONG_WAY {
                (from.0.max(to.0) + 1, down)
            } else {
                (away, down)
            }
        };
        Pose {
            across: middle(self.across, next.across),
            height: middle(self.height, next.height),
            lean: middle(self.lean, next.lean),
            head: both(self.head, next.head),
            paws: [paw(0), paw(1)],
            feet: [0, 1].map(|i| middle(self.feet[i], next.feet[i])),
            spread: [0, 1].map(|i| middle(self.spread[i], next.spread[i])),
            ..next
        }
    }
}

fn middle(from: i32, to: i32) -> i32 {
    (from + to) / 2
}

#[test]
fn arms_go_around_the_body() {
    let (low, high) = (pose(0, 0, (0, 0), [HIP, HIP]), pose(4, 2, (2, 0), [HIGH, HIP]).happy());
    let halfway = low.halfway(high);
    assert_eq!((halfway.across, halfway.height, halfway.head), (2, 1, (1, 0)));
    assert_eq!(halfway.paws, [(5, 0), HIP]);
    assert!(halfway.eyes == Eyes::Happy);
}

#[test]
fn what_it_holds_follows_the_voice() {
    use crate::tiles::music::Mouth;
    let sings = Voice::Singing(Mouth::Wide);
    let turning = pose(0, 0, (0, 0), [OUT, OUT]).turned(Turn::Back).with_microphone(sings);
    assert!(turning.turn == Turn::Front && turning.paws == [OUT, MOUTH]);
    assert_eq!(pose(0, 0, (0, 0), [HIP, HIGH]).with_microphone(sings).paws, [HIP, HIGH]);
    let singer = pose(0, 0, (0, 0), [OUT, MOUTH]).closed();
    assert_eq!(singer.with_microphone(Voice::Quiet).paws, [OUT, CHEST]);
    assert_eq!(singer.with_microphone(Voice::Unknown).paws, [OUT, MOUTH]);
    let player = pose(0, 0, (0, 0), [HIP, MOUTH]);
    assert_eq!(player.with_wind_instrument(sings).paws, [HIP, CHEST]);
    assert_eq!(player.with_wind_instrument(Voice::Quiet).paws, [HIP, MOUTH]);
}
