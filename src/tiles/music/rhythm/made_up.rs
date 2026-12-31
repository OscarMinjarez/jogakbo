//! A drum, for when it is not known how the song sounds.

/// How strong each beat of a measure is.
const ACCENTS: [f64; 4] = [1.0, 0.6, 0.85, 0.65];
/// Between two beats there is a softer one.
const OFFBEAT: f64 = 0.45;
const QUIETEST: f64 = 0.12;
/// Beats that it takes to go from a softer part to a louder one, and back.
const PHRASE: f64 = 32.0;

/// From 0 to 1.
pub fn level(beats: f64) -> f64 {
    let (beat, since_beat) = (beats.floor(), beats.rem_euclid(1.0));
    let strength = ACCENTS[beat.rem_euclid(ACCENTS.len() as f64) as usize] * (0.75 + 0.25 * chance(beat));
    let hit = strength * fade(since_beat);
    let offbeat = if since_beat < 0.5 { 0.0 } else { OFFBEAT * chance(beat + 0.5) * fade(since_beat - 0.5) };
    let phrase = 0.8 + 0.2 * (beats / PHRASE * std::f64::consts::TAU).sin();
    (QUIETEST + (1.0 - QUIETEST) * hit.max(offbeat) * phrase).clamp(0.0, 1.0)
}

/// A drum sounds a lot at first, and less and less.
fn fade(since: f64) -> f64 {
    (1.0 - since).max(0.0).powi(3)
}

/// From 0 to 1, always the same for the same moment.
pub fn chance(moment: f64) -> f64 {
    ((moment * 12.9898).sin() * 43758.5453).rem_euclid(1.0)
}

#[test]
fn beats_are_louder_than_what_is_between_them() {
    for beat in 0..64 {
        let beat = f64::from(beat);
        assert!(level(beat) > level(beat + 0.45) + 0.2, "{beat}");
        assert!((0..10).all(|i| (0.0..=1.0).contains(&level(beat + f64::from(i) / 10.0))));
    }
}
