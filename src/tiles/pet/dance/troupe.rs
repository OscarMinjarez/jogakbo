//! Those that dance together: where each one is, the color of its fur, and when it sings.
use super::super::face::{FUR, LIGHT, SHADE, STRIPE};
use crate::graphics::{rgb, Image, Pixel};
use crate::tiles::music::{Company, Mouth, Voice};

/// The narrowest drawing where three can dance, in fat pixels.
const ROOM_FOR_THREE: usize = 110;
/// They fit under one spotlight.
const DUET_ACROSS: i32 = 13;

/// The fur, its shade, its stripes and the lightest part.
type Coat = [Pixel; 4];

const GRAY: Coat = [FUR, SHADE, STRIPE, LIGHT];
const ORANGE: Coat = [rgb(0xe8a860), rgb(0xcc8a48), rgb(0xa8642c), rgb(0xfbead2)];
const BROWN: Coat = [rgb(0x9a7a66), rgb(0x7f6252), rgb(0x54402f), rgb(0xe9d9c6)];

pub struct Member {
    /// To the right of the middle, and towards the back.
    pub across: i32,
    pub behind: i32,
    /// In whose turn it sings.
    pub number: usize,
    coat: Coat,
}

const fn member(across: i32, behind: i32, number: usize, coat: Coat) -> Member {
    Member { across, behind, number, coat }
}

/// The last one is in front of the others.
pub fn troupe(company: Company, width: usize) -> Vec<Member> {
    match company {
        Company::Group if width >= ROOM_FOR_THREE => {
            vec![member(-33, 2, 1, ORANGE), member(33, 2, 2, BROWN), member(0, 0, 0, GRAY)]
        }
        Company::Alone | Company::Group => vec![member(0, 0, 0, GRAY)],
        Company::Duet => vec![member(DUET_ACROSS, 0, 1, ORANGE), member(-DUET_ACROSS, 0, 0, GRAY)],
    }
}

impl Member {
    /// They take turns, one line each, and then one all together.
    pub fn voice(&self, voice: Voice, line: usize, members: usize) -> Voice {
        let turn = line % (members + 1);
        match voice {
            Voice::Singing(_) | Voice::Holding(_)
                if members > 1 && turn != members && turn != self.number =>
            {
                Voice::Quiet
            }
            // without lyrics, only the first one
            Voice::Unknown if self.number > 0 => Voice::Singing(Mouth::Closed),
            voice => voice,
        }
    }

    /// Changes the color of the cat that was drawn over this image.
    pub fn dye(&self, image: &mut Image, before: &Image) {
        if self.coat == GRAY {
            return;
        }
        for (pixel, before) in image.pixels.iter_mut().zip(&before.pixels) {
            let shade = GRAY.iter().position(|color| color == pixel).filter(|_| pixel != before);
            if let Some(shade) = shade {
                *pixel = self.coat[shade];
            }
        }
    }
}

#[test]
fn they_take_turns() {
    let sings = Voice::Singing(Mouth::Wide);
    let members = troupe(Company::Duet, 116);
    let singing = |line: usize| {
        members.iter().filter(|member| member.voice(sings, line, members.len()) == sings).count()
    };
    assert_eq!([0, 1, 2, 3].map(singing), [1, 1, 2, 1]);
    assert_eq!(troupe(Company::Group, 116).len(), 3);
    assert_eq!(troupe(Company::Group, 56).len(), 1);
}
