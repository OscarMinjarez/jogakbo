use super::*;
use crate::config::Config;
use crate::graphics::theme;
use std::path::Path;

fn dock() -> Dock {
    let mut dock = Dock::new(
        (Path::new("/nonexistent"), Path::new("/nonexistent")),
        1280,
        800,
        None,
        &Config::default(),
    );
    dock.paint(0.0).unwrap();
    dock.paint(0.0).unwrap();
    dock
}

/// Whether this is what has to be saved. It starts again after asking.
fn has_changed(dock: &mut Dock, name: &str, value: &str) -> bool {
    std::mem::take(&mut dock.changes).contains(&(name.into(), value.into()))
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
        assert!(has_changed(&mut dock, "claude", "5,3"));
        assert_eq!(cell(&dock, Tile::Claude), Cell(4, 2));
        assert!(dock.gestures.selected.is_none());
        assert_eq!(dock.poked(Tile::Claude), None);
    }
}

#[test]
fn dropping_it_where_it_was_changes_nothing() {
    let mut dock = dock();
    touch(&mut dock, 0.0, &[(1180, 100), (1140, 120)]);
    assert!(dock.changes.is_empty());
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
    assert!(dock.changes.is_empty());

    // from its left side, two more columns: 1096 is its edge
    touch(&mut dock, 0.0, &[(1100, 100), (900, 100), (750, 100)]);
    let place = dock.layout.place(Tile::Claude).unwrap();
    assert_eq!(place, Place { cell: Cell(4, 0), span: Span::new(3, 1) });
    assert!(has_changed(&mut dock, "claude", "5,1 3x1"));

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
            dock.set_layout(Layout::from_config(&Config::from_text(&config), &[], &dock.grid, false));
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
        let mut dock = Dock::new(
            (Path::new("/nonexistent"), Path::new("/nonexistent")),
            width,
            height,
            None,
            &Config::default(),
        );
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
        let mut dock = Dock::new((&run, &run), 1280, 800, None, &Config::default());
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

/// Holding a tile shows an X that removes it; its empty place opens the menu, that puts it back.
#[test]
fn removing_and_adding() {
    let mut dock = dock();
    touch(&mut dock, 0.6, &[(1180, 100)]); // Claude
    let x = (1096 + 168 - 20, 36);
    touch(&mut dock, 0.0, &[x, (x.0 - 60, x.1 + 40)]); // the finger left: nothing happens
    assert!(dock.layout.place(Tile::Claude).is_some());
    touch(&mut dock, 0.0, &[x]);
    assert_eq!(dock.layout.place(Tile::Claude), None);
    assert!(has_changed(&mut dock, "claude", "no"));

    let empty = dock.canvas.shown.clone();
    touch(&mut dock, 0.0, &[(1180, 100), (1100, 100)]); // not a tap
    assert!(!dock.is_writing());
    touch(&mut dock, 0.0, &[(1180, 100)]);
    assert!(dock.is_writing() && dock.canvas.shown != empty);
    dock.input(Input::Key(Key::Enter), 0.0); // the first one is the one that is missing
    assert!(!dock.is_writing());
    assert_eq!(cell(&dock, Tile::Claude), Cell(6, 0));
    assert!(has_changed(&mut dock, "claude", "7,1"));
}

/// The menu leaves no trace when it is closed.
#[test]
fn closing_the_menu() {
    let mut dock = dock();
    dock.is_stale = true;
    dock.paint_touched(0.0).unwrap();
    let before = dock.canvas.shown.clone();
    dock.input(Input::Key(Key::Add), 0.0);
    dock.paint_touched(0.0).unwrap();
    assert!(dock.canvas.shown != before);
    dock.input(Input::Key(Key::Escape), 0.0);
    dock.paint_touched(0.0).unwrap();
    assert!(dock.canvas.shown == before);
}

#[test]
fn tiles_of_the_person() {
    let dir = std::env::temp_dir().join(format!("jogakbo-tiles-{}", std::process::id()));
    let run = Path::new("/nonexistent");
    let new = || Dock::new((run, &dir), 1280, 800, None, &Config::default());
    let mut dock = new();
    dock.can_run_scripts = true;
    dock.input(Input::Key(Key::Add), 0.0);
    dock.paint(0.0).unwrap();
    for key in [Key::Less, Key::Less, Key::Less, Key::Less, Key::Less, Key::Enter] {
        dock.input(Input::Key(key), 0.0); // the timer is before the disk, the button, the script and the dock
    }
    assert!(!dock.is_writing() && dock.gestures.selected.is_some());
    dock.input(Input::Key(Key::Escape), 0.0);
    dock.paint(0.0).unwrap();
    let timer = Tile::custom("timer");
    let place = dock.layout.place(timer).unwrap();
    assert!(dock.changes.iter().any(|(name, _)| name == "tile.timer"));

    // a tap starts it; it can be drawn in every size
    let rect = place_rect(&dock.grid, place);
    let middle = (rect.x as i32 + 80, rect.y as i32 + 90);
    let ready = dock.canvas.copy(rect);
    touch(&mut dock, 0.0, &[middle]);
    dock.paint(100.0).unwrap();
    assert!(dock.canvas.copy(rect) != ready);
    for span in [Span::new(1, 2), Span::new(3, 1), Span::new(7, 4)] {
        let definition = dock.custom.find("timer").unwrap().clone();
        let image = dock.custom.render(span, 0, 0.0, &definition, &dock.pc);
        assert_eq!((image.width, image.height), (span.width(), span.height()));
    }

    // its pencil opens its options, and there it can be deleted
    touch(&mut dock, 0.6, &[middle]);
    touch(&mut dock, 0.0, &[(rect.x as i32 + 10, rect.y as i32 + 10)]);
    assert!(dock.is_writing());
    for key in [Key::Up, Key::Enter, Key::Enter] {
        dock.input(Input::Key(key), 0.0);
    }
    assert!(dock.layout.place(timer).is_none() && !dir.join("tiles/timer.conf").exists());

    // written by hand while the dock is open
    std::fs::write(dir.join("tiles/mine.conf"), "source = script ./a.sh\n").unwrap();
    for _ in 0..11 {
        dock.paint(0.0).unwrap();
    }
    assert!(dock.layout.place(Tile::custom("mine")).is_some());
    assert_eq!(dock.jobs().len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn choosing_how_many_tiles() {
    let mut dock = dock();
    touch(&mut dock, 0.6, &[(1180, 100)]);
    touch(&mut dock, 0.0, &[(1096 + 20, 16 + 183 - 20)]); // the grid of its corner
    assert!(dock.is_writing());
    for key in [Key::Less, Key::Down, Key::Down, Key::Enter] {
        dock.input(Input::Key(key), 0.0);
    }
    assert!(!dock.is_writing());
    assert!(dock.is_outdated && has_changed(&mut dock, "grid", "6x4"));
}

#[test]
fn showing_and_hiding_the_lyrics() {
    let mut dock = dock();
    dock.input(Input::Char('l').shortcut().unwrap(), 0.0);
    assert!(dock.is_outdated && has_changed(&mut dock, "lyrics", "yes"));

    let config = Config::from_text("lyrics = yes");
    let mut dock =
        Dock::new((Path::new("/nonexistent"), Path::new("/nonexistent")), 1280, 800, None, &config);
    dock.input(Input::Key(Key::Size), 0.0);
    for key in [Key::Up, Key::Enter] {
        dock.input(Input::Key(key), 0.0); // the last row
    }
    assert!(!dock.is_writing() && has_changed(&mut dock, "lyrics", "no"));
}

#[test]
fn asking_for_the_style_of_the_songs() {
    for (before, after) in [("no", "yes"), ("yes", "no")] {
        let config = Config::from_text(&format!("style_search = {before}"));
        let nowhere = Path::new("/nonexistent");
        let mut dock = Dock::new((nowhere, nowhere), 1280, 800, None, &config);
        dock.input(Input::Key(Key::Size), 0.0);
        for key in [Key::Up, Key::Up, Key::Enter] {
            dock.input(Input::Key(key), 0.0); // the last but one
        }
        assert!(has_changed(&mut dock, "style_search", after));
    }
}

/// Only where the dock controls the light of the screen.
#[test]
fn saving_battery_from_the_menu() {
    for (now, next) in [(Some(false), "yes"), (Some(true), "no")] {
        let mut dock = dock();
        dock.saves_power = now;
        dock.input(Input::Key(Key::Size), 0.0);
        for key in [Key::Up, Key::Enter] {
            dock.input(Input::Key(key), 0.0); // the last row
        }
        assert!(dock.is_outdated && has_changed(&mut dock, "power_saving", next));
    }
}

/// Nobody has it, and no song is searched, until it is added from the menu.
#[test]
fn the_tile_of_the_lyrics_has_to_be_added() {
    let mut dock = dock();
    assert_eq!(dock.layout.place(Tile::Lyrics), None);
    dock.input(Input::Key(Key::Add), 0.0);
    dock.input(Input::Key(Key::Enter), 0.0); // the only one of the program that is not shown
    assert!(dock.layout.place(Tile::Lyrics).is_some() && !dock.has_lyrics);
    let changes = std::mem::take(&mut dock.changes);
    assert!(changes.iter().any(|(name, place)| name == "lyrics_tile" && place != "no"));
}

#[test]
fn moving_the_lyrics_in_time() {
    let config = Config::from_text("lyrics_tile = 3,3 3x1\nlyrics_offset = 0.5");
    let mut dock =
        Dock::new((Path::new("/nonexistent"), Path::new("/nonexistent")), 1280, 800, None, &config);
    dock.paint(0.0).unwrap();
    let place = dock.layout.place(Tile::Lyrics).unwrap();
    let rect = place_rect(&dock.grid, place);
    let sooner = ((rect.x + 40) as i32, (rect.y + rect.height - 20) as i32);
    let before = dock.canvas.shown.clone();
    touch(&mut dock, 0.1, &[sooner]);
    assert!(dock.changes.is_empty() && dock.canvas.shown != before);
    touch(&mut dock, 0.1, &[sooner]);
    assert!(!dock.is_outdated && has_changed(&mut dock, "lyrics_offset", "0.75"));
}

/// The key is only for those over the cover.
#[test]
fn the_tile_of_the_lyrics_is_apart() {
    let config = Config::from_text("lyrics_tile = 3,3 3x1\nlyrics = yes");
    let mut dock =
        Dock::new((Path::new("/nonexistent"), Path::new("/nonexistent")), 1280, 800, None, &config);
    assert!(dock.has_lyrics);
    dock.input(Input::Char('l').shortcut().unwrap(), 0.0);
    assert_eq!(std::mem::take(&mut dock.changes), [("lyrics".into(), "no".into())]);
    dock.remove(Tile::Lyrics);
    let changes = std::mem::take(&mut dock.changes);
    assert!(changes.contains(&("lyrics_tile".into(), "no".into())));
    assert!(changes.iter().all(|(name, _)| name != "lyrics"));
}

/// From the finger to what the PC has to do, and back.
#[test]
fn a_button_of_the_person() {
    let dir = std::env::temp_dir().join(format!("jogakbo-button-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("tiles")).unwrap();
    let write = |tap: &str| {
        let text = format!("title =\nsource = button\nimage = icon star\ntap = {tap}\n");
        std::fs::write(dir.join("tiles/one.conf"), text).unwrap();
    };
    let new = || {
        let config = Config::from_text("tile.one = 5,3");
        let mut dock = Dock::new((Path::new("/nonexistent"), &dir), 1280, 800, None, &config);
        dock.paint(0.0).unwrap();
        dock
    };
    let middle = (820, 500);
    write("run ls");
    let mut dock = new();
    dock.can_run_scripts = true;
    let still = dock.canvas.shown.clone();
    dock.input(Input::Press(middle.0, middle.1), 0.0);
    dock.paint_touched(0.0).unwrap();
    assert!(dock.canvas.shown != still); // it sinks at once
    dock.input(Input::Release(middle.0, middle.1), 0.0);
    assert_eq!(dock.launches.len(), 1);
    dock.finish("one", true, 0.0);

    // where nothing can be run, nothing is
    let mut dock = new();
    touch(&mut dock, 0.0, &[middle]);
    assert!(dock.launches.is_empty());
    write("music next");
    assert_eq!(touch(&mut new(), 0.0, &[middle]), [Command::Media("next")]);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// One thing after another: the second waits until the PC says that the first one ended.
#[test]
fn several_actions_and_a_theme() {
    let dir = std::env::temp_dir().join(format!("jogakbo-several-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("tiles")).unwrap();
    let text = "source = button\nimage = icon star\ntap = music next\ntap2 = run ls\ntap3 = theme nord\n";
    std::fs::write(dir.join("tiles/one.conf"), text).unwrap();
    let config = Config::from_text("tile.one = 5,3");
    let mut dock = Dock::new((Path::new("/nonexistent"), &dir), 1280, 800, None, &config);
    dock.can_run_scripts = true;
    dock.paint(0.0).unwrap();
    assert_eq!(touch(&mut dock, 0.0, &[(820, 500)]), [Command::Media("next")]);
    assert!(dock.launches.len() == 1 && dock.changes.is_empty());
    dock.finish("one", true, 0.0);
    assert!(dock.is_outdated && has_changed(&mut dock, "theme", "nord"));

    // the same tiles in the next dock, with the other colors
    let config = Config::from_text("tile.one = 5,3\ntheme = nord");
    let mut next = Dock::new((Path::new("/nonexistent"), &dir), 1280, 800, None, &config);
    next.keep(dock.custom);
    next.paint(0.0).unwrap();
    next.paint(0.0).unwrap();
    assert!(!next.is_outdated && next.canvas.shown.pixels[0] == theme().page);
    // what was running when the theme changed also ends here
    std::fs::write(
        dir.join("tiles/one.conf"),
        "source = button\ntap = theme candy\ntap2 = run ls\ntap3 = mic\n",
    )
    .unwrap();
    next.can_run_scripts = true;
    next.custom.reload();
    touch(&mut next, 0.0, &[(820, 500)]);
    assert!(next.is_outdated && next.launches.len() == 1);
    let config = Config::from_text("tile.one = 5,3\ntheme = candy");
    let mut last = Dock::new((Path::new("/nonexistent"), &dir), 1280, 800, None, &config);
    last.keep(next.custom);
    let next = last.custom.finish("one", true, 0);
    assert_eq!(next, Some(crate::tiles::custom::Effect::Microphone));
    theme::set(last.custom.kit.themes.find(theme::USUAL));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// From the key to a theme of the person, that is changed by hand later.
#[test]
fn a_theme_of_the_person() {
    let dir = std::env::temp_dir().join(format!("jogakbo-theme-{}", std::process::id()));
    let new = |config: &Config| {
        let mut dock = Dock::new((Path::new("/nonexistent"), &dir), 1280, 800, None, config);
        dock.paint(0.0).unwrap();
        dock
    };
    let mut dock = new(&Config::default());
    // the last card makes a new one, and the last button saves it
    for key in [Key::Theme, Key::Less, Key::Enter, Key::Up, Key::Enter] {
        dock.input(Input::Key(key), 0.0);
        dock.paint_touched(0.0).unwrap();
    }
    let file = dir.join("themes/theme.conf");
    assert!(file.exists() && dock.is_outdated && has_changed(&mut dock, "theme", "theme"));

    let mut dock = new(&Config::from_text("theme = theme"));
    let steps = |dock: &mut Dock| (0..11).for_each(|_| dock.paint(0.0).unwrap());
    steps(&mut dock);
    assert!(!dock.is_outdated);
    std::fs::write(&file, "style = smooth\npage = #123456\n").unwrap();
    steps(&mut dock);
    assert!(dock.is_outdated);
    theme::set(dock.custom.kit.themes.find(theme::USUAL));
    std::fs::remove_dir_all(&dir).unwrap();
}
