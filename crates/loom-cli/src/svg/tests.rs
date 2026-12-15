use super::*;
use loom_picture::{Level, LevelTile, Link, LinkKind, SITE_WIDTH, TileIcon};
use loom_style::{DARK, SignalRole};

/// Two tiles named `name`, joined one way by modulation.
fn drawing(name: &str) -> Drawing {
    let tiles = (0..2).map(|id| LevelTile {
        id,
        name: name.to_string(),
        number: None,
        icon: TileIcon::Module {
            id: "test.no-drawing",
            family: "notes_and_pitch",
        },
        sink: false,
        sub_patch: false,
    });
    let level = Level {
        tiles: tiles.collect(),
        links: vec![Link {
            from: 0,
            to: 1,
            kind: LinkKind::Modulation { enabled: true },
            signal: SignalRole::Modulation,
        }],
    };
    Drawing::new(&level, &DARK, SITE_WIDTH)
}

/// A name written by someone else stays text: it cannot add to the file.
#[test]
fn names_are_escaped() {
    let file = svg(&drawing("<script>&\"\u{1}"), &DARK, "</title><script>", "a & b");
    assert!(!file.contains("<script"), "{file}");
    assert!(!file.contains('\u{1}'), "{file}");
    assert!(file.contains("&lt;/title&gt;") && file.contains("a &amp; b"), "{file}");
}

/// The file holds a square, a name, and an icon per tile, over the lines,
/// with the style's colours.
#[test]
fn the_file_draws_tiles_over_dashed_lines() {
    let file = svg(&drawing("Note"), &DARK, "Title", "Words");
    assert_eq!(file.matches("<title>Note</title>").count(), 2);
    assert_eq!(file.matches(">Note</text>").count(), 2);
    assert_eq!(file.matches("fill-rule=\"evenodd\"").count(), 2);
    let line = file.find("stroke=\"#E86AC8\"").unwrap();
    let squares = file.find("<title>Note").unwrap();
    assert!(line < squares && squares < file.find("<text").unwrap(), "{file}");
    assert!(file[line..].contains("stroke-dasharray=\"4.0\""), "{file}");
}

/// An empty slot is a dashed outline.
#[test]
fn an_empty_slot_is_an_outline() {
    let outlines = |file: &str| file.matches("fill=\"none\" stroke-dasharray=\"4\"/>").count();
    let mut level = drawing("Filter");
    assert_eq!(outlines(&svg(&level, &DARK, "", "")), 0);
    level.tiles[0].icon = None;
    assert_eq!(outlines(&svg(&level, &DARK, "", "")), 1);
}
