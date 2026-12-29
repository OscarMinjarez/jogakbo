//! How the cat dances each style of music: its steps, its clothes and where it is.
mod dancer;
mod moves;
mod pose;
mod shows;

pub use dancer::draw;
pub use pose::Turn;
pub use shows::Show;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::music::Style;

    /// The arms do not grow when they are raised.
    #[test]
    fn arms_are_always_short() {
        const LONGEST: i32 = 8;
        for style in [None].into_iter().chain(Style::ALL.map(Some)) {
            let show = Show::new(style);
            for (away, down) in (0..200).flat_map(|step| show.pose(step).paws) {
                assert!(away * away + down * down < LONGEST * LONGEST, "{away}, {down}");
            }
        }
    }
}
