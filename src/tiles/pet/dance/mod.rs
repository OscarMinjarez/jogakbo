//! How the cat dances each style of music: its steps, its clothes and where it is.
mod acts;
mod choreography;
mod dancer;
mod moves;
mod outfits;
mod pose;
mod profile;
mod shows;
mod sign;
mod signatures;
mod torso;
mod troupe;

pub use acts::Act;
pub use dancer::draw;
pub use pose::Turn;
pub use shows::Show;
pub use sign::draw as draw_sign;
pub use signatures::{choreography, costume};
pub use troupe::troupe;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::music::{Energy, Moment, Part, Signature, Style, Voice};

    /// The arms do not grow when they are raised.
    #[test]
    fn arms_are_always_short() {
        const LONGEST: i32 = 8;
        let usual = [None].into_iter().chain(Style::ALL.map(Some)).map(Show::new);
        let famous = Signature::all()
            .map(|signature| Show::new(None).with_signature(signature, Part::Hook(None), &Moment::default()));
        for show in usual.chain(famous) {
            for i in 0..1200 {
                let energy = [Energy::Calm, Energy::Normal, Energy::Wild][i % 3];
                let moment = Moment {
                    beats: i as f64 * 0.17,
                    seconds_per_beat: 0.5,
                    energy,
                    voice: Voice::Unknown,
                    line: 0,
                };
                let pose = show.pose(&moment, None, 0);
                // in profile, they start in the middle of the body
                let longest = if pose.is_profile() { LONGEST + 3 } else { LONGEST };
                for (away, down) in pose.paws {
                    assert!(away * away + down * down < longest * longest, "{away}, {down}");
                }
            }
        }
    }
}
