//! Which tiles there are and in which cell of the grid each one goes.
use crate::config::Config;
use crate::graphics::{Grid, Span};
use crate::lang::fill;
use std::collections::HashSet;

/// Column and row, from 0.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Cell(pub usize, pub usize);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Music,
    Claude,
    Weather,
    Messages,
    Pc,
    Pet,
    Volume,
    Mic,
}

impl Tile {
    /// In the order in which they take their place.
    pub const ALL: [Tile; 8] = [
        Tile::Music,
        Tile::Claude,
        Tile::Weather,
        Tile::Messages,
        Tile::Pc,
        Tile::Pet,
        Tile::Volume,
        Tile::Mic,
    ];

    /// Name in jogakbo.conf.
    pub fn name(self) -> &'static str {
        match self {
            Tile::Music => "music",
            Tile::Claude => "claude",
            Tile::Weather => "weather",
            Tile::Messages => "messages",
            Tile::Pc => "pc",
            Tile::Pet => "pet",
            Tile::Volume => "volume",
            Tile::Mic => "mic",
        }
    }

    /// Its size unless it is stretched.
    pub fn usual_span(self) -> Span {
        match self {
            Tile::Music => Span::new(2, 2),
            Tile::Pet | Tile::Volume => Span::new(2, 1),
            _ => Span::new(1, 1),
        }
    }
}

/// The cells that a tile takes: the first one and how many.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    pub cell: Cell,
    pub span: Span,
}

impl Place {
    pub fn cells(self) -> impl Iterator<Item = Cell> {
        let (Cell(column, row), Span { columns, rows }) = (self.cell, self.span);
        (0..columns * rows).map(move |i| Cell(column + i % columns, row + i / columns))
    }

    fn fits(self, grid: &Grid) -> bool {
        self.cell.0 + self.span.columns <= grid.columns && self.cell.1 + self.span.rows <= grid.rows
    }

    /// "column,row", from 1, and the size if it is not the usual one: "1,3 2x1".
    fn parse(text: &str, usual_span: Span) -> Option<Place> {
        let number = |text: &str| text.trim().parse().ok().filter(|number| (1..1000).contains(number));
        let (cell, span) = match text.rsplit_once(' ') {
            Some((cell, span)) if span.contains('x') => {
                let (columns, rows) = span.split_once('x')?;
                (cell, Span::new(number(columns)?, number(rows)?))
            }
            _ => (text, usual_span),
        };
        let (column, row) = cell.split_once(',')?;
        Some(Place { cell: Cell(number(column)? - 1, number(row)? - 1), span })
    }

    fn to_text(self, usual_span: Span) -> String {
        let cell = format!("{},{}", self.cell.0 + 1, self.cell.1 + 1);
        if self.span == usual_span {
            cell
        } else {
            format!("{cell} {}x{}", self.span.columns, self.span.rows)
        }
    }
}

/// The place of each tile; the ones that are not shown have none.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Layout([Option<Place>; Tile::ALL.len()]);

impl Layout {
    /// The configured places and, for the rest, the first free one where each tile fits.
    pub fn from_config(config: &Config, grid: &Grid, warn: bool) -> Layout {
        let mut layout = Layout::default();
        let mut automatic = vec![];
        for tile in Tile::ALL {
            let value = config.get(tile.name()).unwrap_or("auto");
            if value == "no" {
                continue;
            }
            if Place::parse(value, tile.usual_span()).is_some_and(|place| layout.put(tile, place, grid)) {
                continue;
            }
            if warn && value != "auto" {
                let values: [&dyn std::fmt::Display; 4] = [&tile.name(), &value, &grid.columns, &grid.rows];
                eprintln!("{}", fill("jogakbo.conf: {} = {} does not fit in {}x{}; using auto", &values));
            }
            automatic.push(tile);
        }
        for tile in automatic {
            let mut cells = all_cells(grid);
            layout.sort_by_preference(tile, grid, &mut cells);
            layout.put_in_first(tile, tile.usual_span(), &cells, grid);
        }
        layout
    }

    pub fn place(&self, tile: Tile) -> Option<Place> {
        self.0[tile as usize]
    }

    /// The tiles that are shown, with their places.
    pub fn tiles(&self) -> impl Iterator<Item = (Tile, Place)> + '_ {
        Tile::ALL.into_iter().filter_map(|tile| Some((tile, self.place(tile)?)))
    }

    /// The layout as values of jogakbo.conf.
    pub fn to_config(&self) -> Vec<(&'static str, String)> {
        self.tiles().map(|(tile, place)| (tile.name(), place.to_text(tile.usual_span()))).collect()
    }

    /// The layout after moving or stretching a tile. Those in the way go to the place it leaves
    /// or, if they do not fit there, to the nearest free one. None if there is no room.
    pub fn with(&self, grid: &Grid, tile: Tile, place: Place) -> Option<Layout> {
        let mut layout = Layout::default();
        if !layout.put(tile, place, grid) {
            return None;
        }
        let mut displaced = vec![];
        for (other, old) in self.tiles().filter(|(other, _)| *other != tile) {
            if !layout.put(other, old, grid) {
                displaced.push((other, old));
            }
        }
        let vacated: HashSet<Cell> = self.place(tile).into_iter().flat_map(Place::cells).collect();
        for (other, old) in displaced {
            let mut cells = all_cells(grid);
            cells.sort_by_key(|&cell| {
                let outside = Place { cell, ..old }.cells().filter(|cell| !vacated.contains(cell)).count();
                (outside, cell.0.abs_diff(old.cell.0) + cell.1.abs_diff(old.cell.1), cell)
            });
            // if it does not fit as it is, it goes back to its usual size
            let fits = layout.put_in_first(other, old.span, &cells, grid)
                || layout.put_in_first(other, other.usual_span(), &cells, grid);
            if !fits {
                return None;
            }
        }
        Some(layout)
    }

    /// Music at the top left with the pet beside it and the volume below; the rest go down the
    /// right side.
    fn sort_by_preference(&self, tile: Tile, grid: &Grid, cells: &mut [Cell]) {
        let narrow = self.place(Tile::Music).is_some() && grid.columns <= 2;
        match tile {
            Tile::Music | Tile::Volume => {} // by columns, from the left
            Tile::Pet => cells.sort_by_key(|&Cell(column, row)| (row, column)),
            _ if narrow => cells.sort_by_key(|&Cell(column, row)| (row, column)),
            _ => cells.sort_by_key(|&Cell(column, row)| (grid.columns - column, row)),
        }
    }

    fn put_in_first(&mut self, tile: Tile, span: Span, cells: &[Cell], grid: &Grid) -> bool {
        cells.iter().any(|&cell| self.put(tile, Place { cell, span }, grid))
    }

    /// False if it does not fit or something is there.
    fn put(&mut self, tile: Tile, place: Place, grid: &Grid) -> bool {
        let taken: HashSet<Cell> = self.tiles().flat_map(|(_, other)| other.cells()).collect();
        if !place.fits(grid) || place.cells().any(|cell| taken.contains(&cell)) {
            return false;
        }
        self.0[tile as usize] = Some(place);
        true
    }
}

/// By columns, from the left.
fn all_cells(grid: &Grid) -> Vec<Cell> {
    let rows = grid.rows;
    (0..grid.columns).flat_map(|column| (0..rows).map(move |row| Cell(column, row))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(config: &str, width: usize, height: usize) -> Layout {
        Layout::from_config(&Config::from_text(config), &Grid::new(width, height), false)
    }

    /// In the order of Tile::ALL.
    fn cells(config: &str, width: usize, height: usize) -> [Option<(usize, usize)>; Tile::ALL.len()] {
        layout(config, width, height).0.map(|place| place.map(|place| (place.cell.0, place.cell.1)))
    }

    fn moved(layout: &Layout, grid: &Grid, tile: Tile, cell: Cell) -> Option<Layout> {
        layout.with(grid, tile, Place { cell, span: layout.place(tile).unwrap().span })
    }

    fn assert_nothing_overlaps(layout: &Layout, grid: &Grid) {
        let mut seen = HashSet::new();
        for cell in layout.tiles().flat_map(|(_, place)| place.cells()) {
            assert!(cell.0 < grid.columns && cell.1 < grid.rows && seen.insert(cell), "{layout:?}");
        }
    }

    #[test]
    fn automatic_places() {
        assert_eq!(
            cells("", 1280, 800),
            [(0, 0), (6, 0), (6, 1), (6, 2), (6, 3), (2, 0), (0, 2), (5, 0)].map(Some)
        );
        let phone = cells("", 540, 1170);
        assert_eq!(phone[..6], [(0, 0), (0, 2), (1, 2), (0, 3), (1, 3), (0, 4)].map(Some));
        assert_eq!(phone[6], None);
        assert_eq!(cells("", 480, 320), [None, Some((1, 0)), Some((0, 0)), None, None, None, None, None]);
        assert_eq!(cells("", 128, 64), [None; 8]);
    }

    #[test]
    fn configured_places() {
        let config = "music = 3,2 # here\nclaude=no\nweather = 0,9";
        let expected = [
            Some((2, 1)),
            None,
            Some((6, 0)),
            Some((6, 1)),
            Some((6, 2)),
            Some((0, 0)),
            Some((0, 1)),
            Some((6, 3)),
        ];
        assert_eq!(cells(config, 1280, 800), expected);
        let config = "music = 7,1\nweather=99999999999999999999,1\nmessages=7,4";
        let expected = [(0, 0), (6, 0), (6, 1), (6, 3), (6, 2), (2, 0), (0, 2), (5, 0)].map(Some);
        assert_eq!(cells(config, 1280, 800), expected);
    }

    #[test]
    fn configured_sizes() {
        let layout = layout("claude = 3,2 2x3\nmusic = 1,1 3x0", 1280, 800);
        assert_eq!(layout.place(Tile::Claude), Some(Place { cell: Cell(2, 1), span: Span::new(2, 3) }));
        assert_eq!(layout.place(Tile::Music), Some(Place { cell: Cell(0, 0), span: Span::new(2, 2) }));
        let values = layout.to_config();
        assert!(values.contains(&("claude", "3,2 2x3".into())) && values.contains(&("music", "1,1".into())));
    }

    #[test]
    fn moving() {
        let grid = Grid::new(1280, 800);
        let start = layout("", 1280, 800);
        let to_free_place = moved(&start, &grid, Tile::Claude, Cell(5, 3)).unwrap();
        assert_eq!(to_free_place.place(Tile::Claude).unwrap().cell, Cell(5, 3));
        let swapped = moved(&start, &grid, Tile::Claude, Cell(6, 2)).unwrap();
        assert_eq!(swapped.place(Tile::Claude).unwrap().cell, Cell(6, 2));
        assert_eq!(swapped.place(Tile::Messages).unwrap().cell, Cell(6, 0));
        assert_eq!(moved(&start, &grid, Tile::Claude, Cell(6, 0)), Some(start.clone()));
        assert_eq!(moved(&start, &grid, Tile::Music, Cell(6, 0)), None);
    }

    #[test]
    fn moving_and_stretching_keep_every_tile() {
        let grid = Grid::new(1280, 800);
        let start = layout("", 1280, 800);
        for tile in Tile::ALL {
            for cell in all_cells(&grid) {
                for span in [tile.usual_span(), Span::new(1, 1), Span::new(3, 2), Span::new(2, 4)] {
                    let place = Place { cell, span };
                    let Some(layout) = start.with(&grid, tile, place) else { continue };
                    assert_eq!(layout.place(tile), Some(place));
                    assert_eq!(layout.tiles().count(), Tile::ALL.len());
                    assert_nothing_overlaps(&layout, &grid);
                }
            }
        }
    }

    #[test]
    fn moving_in_a_full_grid() {
        let config = "music=no\npc=no\nmessages=no\nvolume=no\nmic=no\nclaude=1,1\nweather=2,1\npet=1,2";
        let grid = Grid::new(384, 410);
        let start = layout(config, 384, 410);
        let layout = moved(&start, &grid, Tile::Pet, Cell(0, 0)).unwrap();
        assert_eq!(layout.place(Tile::Pet).unwrap().cell, Cell(0, 0));
        assert_eq!(layout.place(Tile::Claude).unwrap().cell, Cell(0, 1));
        assert_eq!(layout.place(Tile::Weather).unwrap().cell, Cell(1, 1));
        assert_eq!(start.with(&grid, Tile::Pet, Place { cell: Cell(0, 0), span: Span::new(2, 2) }), None);
    }
}
