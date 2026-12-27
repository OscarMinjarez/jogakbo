//! Curves instead of squares, for the smooth themes.
use super::palette::{Pixel, BLACK, CLEAR};
use super::Image;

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

/// How much of each pixel is inside of a triangle that points to the right, from 0 to 255.
pub fn triangle(width: i32, height: i32, mut draw: impl FnMut(i32, i32, u32)) {
    const PARTS: i32 = 4;
    let slope = height as f64 / 2.0 / width as f64;
    let is_inside = |x: f64, y: f64| (y - height as f64 / 2.0).abs() <= (width as f64 - x) * slope;
    for (x, y) in (0..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
        let part = |at: i32, i: i32| at as f64 + (i as f64 + 0.5) / PARTS as f64;
        let count = square(PARTS).filter(|&(i, j)| is_inside(part(x, i), part(y, j))).count();
        draw(x, y, count as u32 * 255 / (PARTS * PARTS) as u32);
    }
}

/// Enlarges a drawing made of fat pixels following its shapes: it is doubled a few times rounding
/// its steps, and then reduced to the size it needs, which softens the edges.
pub fn enlarge(image: &Image, scale: usize) -> Image {
    let mut large = double(&double(image));
    let mut times = 4;
    if scale > 4 {
        large = double(&large);
        times = 8;
    }
    // how many parts of each pixel of the result are in each pixel of the large one
    let weights: Vec<Vec<(usize, u32)>> = (0..scale)
        .map(|i| {
            let (start, end) = (i * times, (i + 1) * times);
            (start / scale..end.div_ceil(scale))
                .map(|at| (at, (end.min((at + 1) * scale) - start.max(at * scale)) as u32))
                .collect()
        })
        .collect();
    let mut result = Image::new(image.width * scale, image.height * scale, CLEAR);
    for (y, line) in result.pixels.chunks_mut(image.width * scale).enumerate() {
        let (top, down) = (y / scale * times, &weights[y % scale]);
        for (x, pixel) in line.iter_mut().enumerate() {
            let (left, across) = (x / scale * times, &weights[x % scale]);
            *pixel = average(&large, (left, top), across, down);
        }
    }
    result
}

fn average(
    image: &Image,
    (left, top): (usize, usize),
    across: &[(usize, u32)],
    down: &[(usize, u32)],
) -> Pixel {
    let first = image.pixels[(top + down[0].0) * image.width + left + across[0].0];
    let (mut sums, mut opacity, mut total, mut is_plain) = ([0; 3], 0, 0, true);
    for &(row, height) in down {
        let line = &image.pixels[(top + row) * image.width + left..];
        for &(column, width) in across {
            let (pixel, weight) = (line[column], width * height);
            is_plain &= pixel == first;
            total += weight;
            if pixel != CLEAR {
                opacity += weight;
                for (sum, shift) in sums.iter_mut().zip([16, 8, 0]) {
                    *sum += (pixel >> shift & 255) * weight;
                }
            }
        }
    }
    if is_plain || opacity == 0 {
        return first;
    }
    let [red, green, blue] = sums.map(|sum| (sum + opacity / 2) / opacity);
    (opacity * 255 / total) << 24 | red << 16 | green << 8 | blue
}

/// The algorithm "Scale2x": a pixel between two equal ones takes their color in its corner.
fn double(image: &Image) -> Image {
    let (width, height) = (image.width, image.height);
    let mut pixels = vec![CLEAR; 4 * width * height];
    // a scene goes on out of its edges, but there is nothing around a figure
    let outside = image.pixels.contains(&CLEAR).then(|| vec![CLEAR; width]);
    for y in 0..height {
        let row = image.row(y);
        let above = if y > 0 { image.row(y - 1) } else { outside.as_deref().unwrap_or(row) };
        let below = if y + 1 < height { image.row(y + 1) } else { outside.as_deref().unwrap_or(row) };
        let (first, second) = pixels[4 * width * y..][..4 * width].split_at_mut(2 * width);
        for x in 0..width {
            let (up, down, middle) = (above[x], below[x], row[x]);
            let edge = if outside.is_some() { CLEAR } else { middle };
            let left = if x > 0 { row[x - 1] } else { edge };
            let right = if x + 1 < width { row[x + 1] } else { edge };
            let mut corners = [middle; 4];
            if up != down && left != right {
                for (corner, (a, b)) in
                    corners.iter_mut().zip([(left, up), (up, right), (left, down), (down, right)])
                {
                    if a == b {
                        *corner = a;
                    }
                }
            }
            [first[2 * x], first[2 * x + 1], second[2 * x], second[2 * x + 1]] = corners;
        }
    }
    Image { width: 2 * width, height: 2 * height, pixels }
}

/// Enlarges a photo without seeing its pixels.
pub fn soften(image: &Image, scale: usize) -> Image {
    const ONE: usize = 256;
    // the two that are mixed, and how much of the second one
    let near = |at: usize, length: usize| {
        let place = ((2 * at + 1) * ONE / (2 * scale)).saturating_sub(ONE / 2);
        let first = (place / ONE).min(length - 1);
        (first, (first + 1).min(length - 1), (place % ONE) as u32)
    };
    let columns: Vec<_> = (0..image.width * scale).map(|x| near(x, image.width)).collect();
    let mut result = Image::new(image.width * scale, image.height * scale, BLACK);
    for (y, line) in result.pixels.chunks_mut(image.width * scale).enumerate() {
        let (top, bottom, down) = near(y, image.height);
        let (top, bottom) = (image.row(top), image.row(bottom));
        for (pixel, &(left, right, across)) in line.iter_mut().zip(&columns) {
            for shift in [16, 8, 0] {
                let value = |pixel: Pixel| pixel >> shift & 255;
                let above = value(top[left]) * (256 - across) + value(top[right]) * across;
                let below = value(bottom[left]) * (256 - across) + value(bottom[right]) * across;
                *pixel |= ((above * (256 - down) + below * down) >> 16) << shift;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{RED, WHITE};

    #[test]
    fn plain_shapes_stay_as_they_are() {
        let mut image = Image::new(6, 6, WHITE);
        image.rect(0, 0, 3, 6, RED);
        for scale in 3..9 {
            assert!(enlarge(&image, scale) == image.upscale(scale), "{scale}");
        }
        let plain = Image::new(4, 3, WHITE);
        assert!(soften(&plain, 6) == plain.upscale(6));
    }

    #[test]
    fn steps_become_a_line() {
        let mut image = Image::new(8, 8, CLEAR);
        (0..8).for_each(|i| image.rect(0, i, i + 1, 1, RED));
        let large = enlarge(&image, 3);
        // some pixels of the edge are half transparent, and always red
        let edge: Vec<_> = large.pixels.iter().filter(|pixel| !matches!(*pixel >> 24, 0 | 255)).collect();
        assert!(!edge.is_empty() && edge.iter().all(|pixel| *pixel & 0xff_ffff == RED & 0xff_ffff));
    }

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
