use super::*;
use crate::config::Config;
use crate::graphics::Span;
use std::path::Path;

fn dock() -> Dock {
    let mut dock = Dock::new(Path::new("/nonexistent"), 1280, 800, None, &Config::default());
    dock.paint(0.0).unwrap();
    dock.paint(0.0).unwrap();
    dock
}

fn cell(dock: &Dock, tile: Tile) -> Cell {
    dock.layout.place(tile).unwrap().cell
}

/// Presses at the first point, waits, goes through the rest and releases.
fn touch(dock: &mut Dock, wait: f64, points: &[Point]) -> Vec<Command> {
    dock.input(Input::Press(points[0].0, points[0].1), 0.0);
    dock.paint(wait).unwrap();
    for &(x, y) in &points[1..] {
        dock.input(Input::Drag(x, y), wait);
        dock.paint_touched(wait).unwrap();
    }
    let (x, y) = points[points.len() - 1];
    dock.input(Input::Release(x, y), wait);
    dock.paint_touched(wait).unwrap();
    std::mem::take(&mut dock.commands)
}

#[test]
fn taps() {
    let mut dock = dock();
    assert_eq!(touch(&mut dock, 0.1, &[(190, 200)]), [Command::Media("play")]);
    assert_eq!(touch(&mut dock, 0.1, &[(1180, 700), (1182, 705)]), [Command::Open("tasks")]);
    assert_eq!(touch(&mut dock, 0.1, &[(1180, 500)]), []); // there are no messages
    assert_eq!(touch(&mut dock, 0.1, &[(600, 600)]), []); // nothing there
    assert_eq!(dock.poked(Tile::Pet), None);
    touch(&mut dock, 0.1, &[(500, 100)]);
    assert!(dock.poked(Tile::Pet).is_some());
    for _ in 0..REACTION_STEPS_AND_MORE {
        dock.paint(0.2).unwrap();
    }
    assert_eq!(dock.poked(Tile::Pet), None);
}
const REACTION_STEPS_AND_MORE: i32 = crate::tiles::REACTION_STEPS + 1;

/// Without waiting, or after a long press.
#[test]
fn dragging_carries() {
    for wait in [0.0, 0.6] {
        let mut dock = dock();
        assert_eq!(touch(&mut dock, wait, &[(1180, 100), (1000, 100), (820, 480)]), []);
        assert!(dock.new_places.take().unwrap().contains(&("claude", "5,3".to_string())));
        assert_eq!(cell(&dock, Tile::Claude), Cell(4, 2));
        assert!(dock.gestures.selected.is_none());
        assert_eq!(dock.poked(Tile::Claude), None);
    }
}

#[test]
fn dropping_it_where_it_was_changes_nothing() {
    let mut dock = dock();
    touch(&mut dock, 0.0, &[(1180, 100), (1140, 120)]);
    assert_eq!(dock.new_places, None);
    assert!(dock.gestures.selected.is_none());
}

/// Moving a tile and bringing it back must leave the image as it was.
#[test]
fn there_and_back() {
    let mut dock = dock();
    dock.is_stale = true;
    dock.paint_touched(0.6).unwrap();
    touch(&mut dock, 0.6, &[(100, 100), (300, 300), (480, 300)]); // two columns to the right
    assert_eq!(cell(&dock, Tile::Music), Cell(2, 1));
    touch(&mut dock, 0.6, &[(480, 300), (300, 300), (100, 100)]);
    assert_eq!(cell(&dock, Tile::Music), Cell(0, 0));
    let moved = dock.canvas.shown.clone();
    dock.set_layout(dock.layout.clone());
    dock.paint_touched(0.6).unwrap();
    assert!(dock.canvas.shown == moved);
}

#[test]
fn stretching() {
    let mut dock = dock();
    touch(&mut dock, 0.6, &[(1180, 100)]); // Claude, without moving it
    assert!(dock.gestures.selected.is_some());
    assert_eq!(dock.new_places, None);

    // from its left side, two more columns: 1096 is its edge
    touch(&mut dock, 0.0, &[(1100, 100), (900, 100), (750, 100)]);
    let place = dock.layout.place(Tile::Claude).unwrap();
    assert_eq!(place, Place { cell: Cell(4, 0), span: Span::new(3, 1) });
    assert!(dock.new_places.take().unwrap().contains(&("claude", "5,1 3x1".to_string())));

    // from the corner, one row more and one column less: it was at the right edge
    touch(&mut dock, 0.0, &[(1255, 190), (1080, 390)]);
    let place = dock.layout.place(Tile::Claude).unwrap();
    assert_eq!(place, Place { cell: Cell(4, 0), span: Span::new(2, 2) });
    assert!(dock.gestures.selected.is_some());

    // a touch outside only ends it
    assert_eq!(touch(&mut dock, 0.0, &[(100, 100)]), []);
    assert!(dock.gestures.selected.is_none());
}

#[test]
fn the_border_goes_away() {
    let mut dock = dock();
    touch(&mut dock, 0.6, &[(1180, 100)]);
    dock.paint(SELECTION_SECONDS).unwrap();
    assert!(dock.gestures.selected.is_some());
    dock.paint(SELECTION_SECONDS + 0.7).unwrap();
    assert!(dock.gestures.selected.is_none());
}

/// Every tile must be able to draw itself in every size.
#[test]
fn all_sizes() {
    let mut dock = dock();
    for tile in Tile::ALL {
        for (columns, rows) in (1..=7).flat_map(|columns| (1..=4).map(move |rows| (columns, rows))) {
            let config = Tile::ALL.map(|other| format!("{} = no", other.name())).join("\n");
            let config = format!("{config}\n{} = 1,1 {columns}x{rows}", tile.name());
            dock.set_layout(Layout::from_config(&Config::from_text(&config), &dock.grid, false));
            assert_eq!(dock.layout.place(tile).unwrap().span, Span::new(columns, rows));
            dock.poke(tile);
            for _ in 0..3 {
                dock.paint(0.0).unwrap();
            }
        }
    }
}

/// In any screen: it must fit above the tiles.
#[test]
fn the_notice_of_a_new_version() {
    for (width, height) in [(1280, 800), (480, 320), (540, 1170), (200, 215)] {
        let mut dock = Dock::new(Path::new("/nonexistent"), width, height, None, &Config::default());
        dock.notice = Some("New version 9.9.9: jogakbo update".into());
        dock.set_layout(dock.layout.clone());
        dock.paint(0.0).unwrap();
        let above = &dock.image().pixels[..width * dock.grid.margin_y];
        assert!(above.contains(&crate::graphics::ORANGE), "{width}x{height}");
    }
}

/// With data in a folder of its own.
#[test]
fn buttons_and_programs() {
    let run = std::env::temp_dir().join(format!("jogakbo-buttons-{}", std::process::id()));
    std::fs::create_dir_all(&run).unwrap();
    let now = crate::tiles::seconds(std::time::SystemTime::now());
    let write = |name: &str, text: &str| std::fs::write(run.join(name), text).unwrap();
    write(
        ".messages",
        r#"{"apps":[{"app":"discord","count":1}],"last":{"app":"discord","from":"Ana","age":5}}"#,
    );

    write(".mic", r#"{"muted":true,"in_use":true}"#);

    for (app, on_cover) in [("Spotify", Command::Open("spotify")), ("Browser", Command::Media("play"))] {
        write(
            ".music",
            &format!(r#"{{"state":"playing","app":"{app}","title":"a","artist":"b","pos":1,"dur":9}}"#),
        );
        let mut dock = Dock::new(&run, 1280, 800, None, &Config::default());
        dock.paint(now).unwrap();
        // the row of buttons is at the bottom of the tile, which ends at 394
        for (x, action) in [(60, "previous"), (190, "play"), (320, "next")] {
            assert_eq!(touch(&mut dock, 0.0, &[(x, 360)]), [Command::Media(action)]);
        }
        assert_eq!(touch(&mut dock, 0.0, &[(60, 100)]), [on_cover]);
        assert_eq!(touch(&mut dock, 0.0, &[(1180, 500)]), [Command::Open("discord")]);
        assert_eq!(touch(&mut dock, 0.0, &[(1000, 100)]), [Command::Microphone { muted: false }]);
    }
    std::fs::remove_dir_all(&run).unwrap();
}
