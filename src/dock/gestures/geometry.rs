//! Which side of a tile is touched, and which cells it takes after stretching it.
use crate::dock::canvas::Rect;
use crate::dock::layout::{Cell, Place};
use crate::graphics::{Grid, Span, GAP, TILE_HEIGHT, TILE_WIDTH};

pub type Point = (i32, i32);

/// A side can be taken from this far, inside and outside of the tile.
const HANDLE_INSIDE: i32 = 40;
const HANDLE_OUTSIDE: i32 = 24;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sides {
    left: bool,
    right: bool,
    top: bool,
    bottom: bool,
}

pub fn contains(rect: &Rect, (x, y): Point) -> bool {
    let (left, top) = (rect.x as i32, rect.y as i32);
    (left..left + rect.width as i32).contains(&x) && (top..top + rect.height as i32).contains(&y)
}

/// The sides that are close to a point; two of them in the corners.
pub fn sides_at(rect: &Rect, (x, y): Point) -> Option<Sides> {
    let (left, top) = (rect.x as i32, rect.y as i32);
    let (right, bottom) = (left + rect.width as i32, top + rect.height as i32);
    let near = |inside: i32| (-HANDLE_OUTSIDE..HANDLE_INSIDE).contains(&inside);
    let is_around = x > left - HANDLE_OUTSIDE
        && x < right + HANDLE_OUTSIDE
        && y > top - HANDLE_OUTSIDE
        && y < bottom + HANDLE_OUTSIDE;
    let sides =
        Sides { left: near(x - left), right: near(right - x), top: near(y - top), bottom: near(bottom - y) };
    let is_any = sides.left || sides.right || sides.top || sides.bottom;
    (is_around && is_any).then_some(sides)
}

/// Moves some sides of a rectangle, without leaving the grid or getting smaller than a tile.
pub fn stretched(rect: &Rect, sides: Sides, (moved_x, moved_y): Point, grid: &Grid) -> Rect {
    let smallest = Span::new(1, 1);
    let largest = Span::new(grid.columns, grid.rows);
    let (x, width) = stretched_side(
        (rect.x, rect.width),
        (sides.left, sides.right),
        moved_x,
        smallest.width(),
        (grid.margin_x, largest.width()),
    );
    let (y, height) = stretched_side(
        (rect.y, rect.height),
        (sides.top, sides.bottom),
        moved_y,
        smallest.height(),
        (grid.margin_y, largest.height()),
    );
    Rect { x, y, width, height }
}

/// The same in one direction; everything is start and length.
fn stretched_side(
    (start, length): (usize, usize),
    (moves_start, moves_end): (bool, bool),
    moved: i32,
    shortest: usize,
    (limit, limit_length): (usize, usize),
) -> (usize, usize) {
    let (start, end) = (start as i32, (start + length) as i32);
    let shortest = shortest as i32;
    if moves_end {
        let new_end = (end + moved).clamp(start + shortest, (limit + limit_length) as i32);
        (start as usize, (new_end - start) as usize)
    } else if moves_start {
        let new_start = (start + moved).clamp(limit as i32, end - shortest);
        (new_start as usize, (end - new_start) as usize)
    } else {
        (start as usize, length)
    }
}

/// The cells that a rectangle covers, more or less.
pub fn nearest_place(rect: &Rect, grid: &Grid) -> Place {
    let left = nearest_line(rect.x, grid.margin_x, TILE_WIDTH);
    let right = nearest_line(rect.x + rect.width + GAP, grid.margin_x, TILE_WIDTH);
    let top = nearest_line(rect.y, grid.margin_y, TILE_HEIGHT);
    let bottom = nearest_line(rect.y + rect.height + GAP, grid.margin_y, TILE_HEIGHT);
    let cell = Cell(left.min(grid.columns - 1), top.min(grid.rows - 1));
    let columns = right.min(grid.columns).saturating_sub(cell.0).max(1);
    let rows = bottom.min(grid.rows).saturating_sub(cell.1).max(1);
    Place { cell, span: Span::new(columns, rows) }
}

/// Column or row whose start is closest to a position.
pub fn nearest_line(position: usize, margin: usize, tile: usize) -> usize {
    let step = tile + GAP;
    (position + step / 2).saturating_sub(margin) / step
}
