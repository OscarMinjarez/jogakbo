//! Curves for the corners and the bars of the smooth themes.

/// How much of each pixel of a corner is inside of a circle, from 0 to 255.
pub fn corner(radius: i32, mut draw: impl FnMut(i32, i32, u32)) {
    for (i, j) in square(radius) {
        draw(i, j, covered(radius, radius, i, j));
    }
}

/// The same for the line around it.
pub fn arc(radius: i32, thickness: i32, mut draw: impl FnMut(i32, i32, u32)) {
    for (i, j) in square(radius) {
        let inside = covered(radius, (radius - thickness).max(0), i, j);
        draw(i, j, covered(radius, radius, i, j) - inside);
    }
}

fn square(side: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..side).flat_map(move |j| (0..side).map(move |i| (i, j)))
}

/// center: distance from the corner to the middle of the circle, in both directions.
fn covered(center: i32, radius: i32, i: i32, j: i32) -> u32 {
    let (x, y) = ((center - i) as f64 - 0.5, (center - j) as f64 - 0.5);
    let distance = (x * x + y * y).sqrt();
    ((radius as f64 - distance + 0.5).clamp(0.0, 1.0) * 255.0) as u32
}

#[cfg(test)]
mod tests {
    use crate::graphics::{Image, RED, WHITE};

    #[test]
    fn round_corners() {
        let mut image = Image::new(20, 20, RED);
        image.round(8, WHITE);
        assert_eq!((image.row(0)[0], image.row(19)[19], image.row(10)[0]), (WHITE, WHITE, RED));
        let mut other = Image::new(20, 20, WHITE);
        other.rounded(0, 0, 20, 20, 8, RED);
        assert_eq!((other.row(0)[0], other.row(0)[10], other.row(10)[10]), (WHITE, RED, RED));
    }
}
