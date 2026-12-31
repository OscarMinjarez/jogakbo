//! Fits an image of one size in a screen of another, keeping its proportions.
use super::{are_same, Pixel, BLACK};
use std::ops::Range;

/// A bit of a pixel: the weights are whole numbers.
const ONE: u64 = 256;
/// If it is this close to a whole number of times, it is made exact, which looks sharper.
const NEARLY: f64 = 0.04;

/// Up to here nobody notices that it is a bit wider or higher, and it is better than an empty strip.
const STRETCH: f64 = 1.15;

pub struct Scaler {
    pub from: (usize, usize),
    pub to: (usize, usize),
    /// For each column and row of the result, the ones of the image it covers, with how much.
    columns: Vec<Vec<(usize, u64)>>,
    rows: Vec<Vec<(usize, u64)>>,
}

impl Scaler {
    /// As big as possible inside of this space.
    pub fn new(from: (usize, usize), space: (usize, usize)) -> Scaler {
        let times = (space.0 as f64 / from.0 as f64).min(space.1 as f64 / from.1 as f64);
        let whole = times.floor();
        let times = if whole >= 1.0 && times - whole < NEARLY { whole } else { times };
        let side = |length: usize| ((length as f64 * times) as usize).max(1);
        Scaler::exact(from, (side(from.0), side(from.1)))
    }

    /// The same, but without leaving strips around if they would be narrow.
    pub fn filling(from: (usize, usize), space: (usize, usize)) -> Scaler {
        let (across, down) = (space.0 as f64 / from.0 as f64, space.1 as f64 / from.1 as f64);
        if from == space || across.max(down) > across.min(down) * STRETCH {
            return Scaler::new(from, space);
        }
        Scaler::exact(from, space)
    }

    fn exact(from: (usize, usize), to: (usize, usize)) -> Scaler {
        Scaler { from, to, columns: covered(from.0, to.0), rows: covered(from.1, to.1) }
    }

    /// Updates the rectangle of the result where a rectangle of the image is seen. Returns it, as
    /// columns and rows.
    pub fn update(
        &self,
        image: &[Pixel],
        columns: Range<usize>,
        rows: Range<usize>,
        result: &mut [Pixel],
    ) -> (Range<usize>, Range<usize>) {
        let across = touched(&columns, self.from.0, self.to.0);
        let down = touched(&rows, self.from.1, self.to.1);
        for y in down.clone() {
            if y > down.start && self.is_like_the_one_above(image, y, &across) {
                let above = (y - 1) * self.to.0;
                result.copy_within(above + across.start..above + across.end, y * self.to.0 + across.start);
                continue;
            }
            for x in across.clone() {
                result[y * self.to.0 + x] = self.pixel(image, x, y);
            }
        }
        (across, down)
    }

    /// Whether a row of the result covers the same as the one before it: with fat pixels, most of them do.
    fn is_like_the_one_above(&self, image: &[Pixel], y: usize, across: &Range<usize>) -> bool {
        let covered = |covers: &[(usize, u64)]| Some((covers.first()?.0, covers.last()?.0));
        let (Some((left, _)), Some((_, right)), Some((top, _)), Some((_, bottom))) = (
            covered(&self.columns[across.start]),
            covered(&self.columns[across.end - 1]),
            covered(&self.rows[y - 1]),
            covered(&self.rows[y]),
        ) else {
            return false;
        };
        let part = |row: usize| &image[row * self.from.0 + left..=row * self.from.0 + right];
        (top..bottom).all(|row| are_same(part(row), part(row + 1)))
    }

    /// The average of what it covers: when it is made larger, only the edges are mixed.
    fn pixel(&self, image: &[Pixel], x: usize, y: usize) -> Pixel {
        let (columns, rows) = (&self.columns[x], &self.rows[y]);
        if let ([(column, _)], [(row, _)]) = (&columns[..], &rows[..]) {
            return image[row * self.from.0 + column];
        }
        let (mut sums, mut total) = ([0; 3], 0);
        for (row, height) in rows {
            for (column, width) in columns {
                let (pixel, weight) = (image[row * self.from.0 + column], width * height);
                for (sum, shift) in sums.iter_mut().zip([16, 8, 0]) {
                    *sum += (pixel >> shift & 255) as u64 * weight;
                }
                total += weight;
            }
        }
        let [red, green, blue] = sums.map(|sum| ((sum + total / 2) / total) as u32);
        BLACK | red << 16 | green << 8 | blue
    }

    /// Point of the image under a point of the result.
    pub fn point(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let convert = |position: i32, from: usize, to: usize| {
            ((position as i64 * 2 + 1) * from as i64).div_euclid(to as i64 * 2) as i32
        };
        (convert(x, self.from.0, self.to.0), convert(y, self.from.1, self.to.1))
    }

    /// Where a column of the image is in the result.
    pub fn x(&self, x: usize) -> usize {
        x * self.to.0 / self.from.0
    }

    pub fn y(&self, y: usize) -> usize {
        y * self.to.1 / self.from.1
    }
}

/// For each place of the result, the ones of the image it covers.
fn covered(from: usize, to: usize) -> Vec<Vec<(usize, u64)>> {
    let (from, to) = (from as u64, to as u64);
    let place = |i: u64| {
        let (start, end) = (i * from * ONE / to, (i + 1) * from * ONE / to);
        let end = end.max(start + 1);
        let all = start / ONE..=(end - 1) / ONE;
        all.map(|j| (j as usize, end.min((j + 1) * ONE) - start.max(j * ONE))).collect()
    };
    (0..to).map(place).collect()
}

/// The part of the result that has something of a part of the image.
fn touched(part: &Range<usize>, from: usize, to: usize) -> Range<usize> {
    (part.start * to / from).saturating_sub(1)..((part.end * to).div_ceil(from) + 1).min(to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::rgb;

    fn image(width: usize, height: usize) -> Vec<Pixel> {
        (0..width * height).map(|i| rgb((i as u32).wrapping_mul(2654435761) >> 8)).collect()
    }

    #[test]
    fn proportions() {
        let to = |space| Scaler::new((1280, 800), space).to;
        assert_eq!(to((1280, 860)), (1280, 800));
        assert_eq!(to((1300, 900)), (1280, 800));
        assert_eq!(to((2560, 1600)), (2560, 1600));
        assert_eq!(to((640, 4000)), (640, 400));
        assert_eq!(to((1920, 1080)), (1728, 1080));
        let filling = |space| Scaler::filling((1280, 800), space).to;
        assert_eq!(filling((1272, 700)), (1272, 700));
        assert_eq!(filling((640, 4000)), (640, 400));
    }

    #[test]
    fn whole_times_are_exact() {
        let source = image(7, 5);
        let scaler = Scaler::new((7, 5), (21, 15));
        let mut result = vec![0; 21 * 15];
        scaler.update(&source, 0..7, 0..5, &mut result);
        for (i, pixel) in result.iter().enumerate() {
            assert_eq!(*pixel, source[i / 21 / 3 * 7 + i % 21 / 3]);
        }
    }

    /// Changing only a part gives the same as doing everything again.
    #[test]
    fn a_part_is_like_everything() {
        for space in [(50, 50), (97, 61), (150, 200), (33, 20)] {
            let scaler = Scaler::new((60, 40), space);
            let mut source = image(60, 40);
            let mut result = vec![0; scaler.to.0 * scaler.to.1];
            scaler.update(&source, 0..60, 0..40, &mut result);
            for y in 11..19 {
                source[y * 60 + 23..y * 60 + 31].fill(rgb(0x123456));
            }
            scaler.update(&source, 23..31, 11..19, &mut result);
            let mut again = vec![0; result.len()];
            scaler.update(&source, 0..60, 0..40, &mut again);
            assert!(result == again, "{space:?}");
        }
    }

    #[test]
    fn rows_that_repeat() {
        let lines = image(60, 10);
        let source: Vec<Pixel> = (0..60 * 40).map(|i| lines[i / 60 / 4 * 60 + i % 60]).collect();
        let scaler = Scaler::new((60, 40), (83, 56));
        let (width, height) = scaler.to;
        let mut result = vec![0; width * height];
        scaler.update(&source, 0..60, 0..40, &mut result);
        for (i, pixel) in result.iter().enumerate() {
            assert_eq!(*pixel, scaler.pixel(&source, i % width, i / width));
        }
    }

    #[test]
    fn points() {
        let scaler = Scaler::new((60, 40), (90, 60));
        assert_eq!((scaler.point((0, 0)), scaler.point((89, 59))), ((0, 0), (59, 39)));
        assert_eq!(scaler.point((-3, 60)), (-2, 40));
    }
}
