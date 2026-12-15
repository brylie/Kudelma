use super::*;
use loom_picture::{Fit, Level, LevelTile, Link, LinkKind};
use loom_style::{DARK, SignalRole};
use loom_ui_core::{Point, Rect, Size};

/// Two tiles named `name`, joined one way by modulation.
fn drawing(name: &str) -> Drawing {
    let tiles = (0..2).map(|id| LevelTile {
        id,
        name: name.to_string(),
        number: None,
        icon: Some("notes_and_pitch"),
        bounds: Rect::new(Point::new(id as f32 * 300.0, 0.0), Size::new(240.0, 160.0)),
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
    Drawing::new(&level, &DARK, Fit::SITE)
}

/// A name written by someone else stays text: it cannot add to the file.
#[test]
fn names_are_escaped() {
    let file = svg(&drawing("<script>&\"\u{1}"), &DARK, "</title><script>", "a & b");
    assert!(!file.contains("<script"), "{file}");
    assert!(!file.contains('\u{1}'), "{file}");
    assert!(file.contains("&lt;/title&gt;") && file.contains("a &amp; b"), "{file}");
}

/// The file holds a box, a name, and an icon per tile, over the lines, with
/// the style's colours, and the lines again, faintly, inside the boxes but
/// under the names.
#[test]
fn the_file_draws_tiles_over_dashed_lines() {
    let file = svg(&drawing("MIDI Note"), &DARK, "Title", "Words");
    assert_eq!(file.matches("<title>MIDI Note</title>").count(), 2);
    assert_eq!(file.matches(">MIDI Note</text>").count(), 2);
    assert_eq!(file.matches("fill-rule=\"evenodd\"").count(), 2);
    let line = file.find("stroke=\"#E86AC8\"").unwrap();
    let again = file.find("<use href=\"#lines\" opacity=\"0.35\"/>").unwrap();
    let boxes = file.find("<title>MIDI Note").unwrap();
    assert!(
        line < boxes && boxes < again && again < file.find("<text").unwrap(),
        "{file}"
    );
    assert!(file[line..].contains("stroke-dasharray=\"4.0\""), "{file}");
}
