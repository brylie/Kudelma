//! Tests for the chord keyboard on the canvas: where its keys lie, which
//! are lit, and where R stands (module-faces.md, The chord keyboard).

use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_style::DARK;
use kudelma_ui::paint::packed;

/// A keys area 336 px wide, as on Chord's 18-unit face.
fn area() -> Rect {
    Rect::new(Point::new(10.0, 20.0), Size::new(336.0, 60.0))
}

/// Chord's face view: 18 by 5 grid units, with one readout row.
fn layout() -> FaceLayout {
    let view = FaceView {
        archetype: Archetype::ChordKeys,
        width: 18,
        height: 5,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: "Chord".to_string(),
    };
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), Size::new(360.0, 100.0)), &view)
}

/// Each octave takes an even share of the width: on two octaves, the
/// second C starts half way, a key gap's half after it.
#[test]
fn octaves_share_the_width() {
    let gap = DARK.canvas.controls.key_gap;
    let second_c = key_rect(area(), 2, 12, &DARK);
    assert!((second_c.x - (10.0 + 168.0 + gap * 0.5)).abs() < 1e-4, "{second_c:?}");
    let last_b = key_rect(area(), 2, 23, &DARK);
    assert!(
        (last_b.x + last_b.width - (10.0 + 336.0 - gap * 0.5)).abs() < 1e-4,
        "{last_b:?}"
    );
}

/// A black key scales with the white keys: on six octaves a white key's
/// pitch is 336 / 42 = 8 px, so C# is 0.6 × 8 = 4.8 px wide, centred on the
/// join between C and D.
#[test]
fn a_black_key_scales_with_the_octave() {
    let c_sharp = key_rect(area(), 6, 1, &DARK);
    let share = DARK.faces.keys.chord_black_width;
    assert!((c_sharp.width - 8.0 * share).abs() < 1e-4, "{c_sharp:?}");
    assert!((c_sharp.x + c_sharp.width * 0.5 - 18.0).abs() < 1e-4, "{c_sharp:?}");
    let tall = DARK.faces.keys.chord_black_height;
    assert!((c_sharp.height - 60.0 * tall).abs() < 1e-4);
}

/// A key past the last octave stays on the face, in the last octave.
#[test]
fn a_key_past_the_end_stays_on_the_face() {
    let far = key_rect(area(), 2, 40, &DARK);
    assert!(far.x + far.width <= 10.0 + 336.0 + 1e-4, "{far:?}");
}

/// The lit keys are pitch orange and the rest their key's colour, with the
/// black keys drawn after the white keys, so they stand on top.
#[test]
fn lit_keys_are_pitch_orange() {
    let picture = ChordKeysPicture {
        octaves: 2,
        first: -12,
        lit: vec![0, 4, 7],
        root: Some(0),
        c_names: Vec::new(),
    };
    let mut shapes = Vec::new();
    build(&layout(), &picture, &DARK, &mut shapes);
    assert_eq!(shapes.len(), 24);
    let orange = packed(DARK.signal(SignalRole::Pitch));
    let lit = shapes.iter().filter(|shape| shape.fill() == orange).count();
    assert_eq!(lit, 3);
    let black = packed(DARK.surfaces.slot);
    let first_black = shapes.iter().position(|shape| shape.fill() == black).unwrap();
    assert_eq!(first_black, 14, "every white key comes first");
}

/// R stands over the root's key, in the row above the keys, and a face
/// with no root on it has no R.
#[test]
fn r_stands_over_the_root() {
    let layout = layout();
    let picture = ChordKeysPicture {
        octaves: 2,
        first: -12,
        lit: vec![14],
        root: Some(14),
        c_names: c_names(-12, 2),
    };
    let words = labels(&layout, &DARK, &picture);
    let area = keys_area(&layout, &DARK);
    let key = key_rect(area, 2, 14, &DARK);
    assert_eq!(words.len(), 3);
    assert_eq!(words[0].0, "R");
    assert!((words[0].1.x - (key.x + key.width * 0.5)).abs() < 1e-4);
    // Drawn centred on its point, R sits in the middle of its own row.
    let row = area.y - layout.plot.y;
    assert!((words[0].1.y - (layout.plot.y + row * 0.5)).abs() < 1e-4);
    let none = ChordKeysPicture { root: None, ..picture };
    assert_eq!(labels(&layout, &DARK, &none).len(), 2);
}

/// Each C is named with its octave, "C3" for the C under middle C, and the
/// names stand in the middle of the row under the keys: the first from the keys' left
/// end, the next centred under its key.
#[test]
fn the_c_names_stand_under_the_keys() {
    assert_eq!(c_names(-12, 3), ["C3", "C4", "C5"]);
    assert_eq!(c_names(-24, 2), ["C2", "C3"]);
    // The octave under C0 takes a true minus, as every shown negative.
    assert_eq!(c_names(-60, 2), ["C\u{2212}1", "C0"]);
    let layout = layout();
    let picture = ChordKeysPicture {
        octaves: 2,
        first: -12,
        lit: Vec::new(),
        root: None,
        c_names: c_names(-12, 2),
    };
    let area = keys_area(&layout, &DARK);
    let words = labels(&layout, &DARK, &picture);
    // Drawn centred on its point, each name sits in the middle of the
    // row under the keys, clear of them.
    let row = area.y - layout.plot.y;
    let middle = area.y + area.height + row * 0.5;
    assert_eq!(words[0], ("C3", Point::new(area.x, middle), Side::Start));
    let c4 = key_rect(area, 2, 12, &DARK);
    assert_eq!(words[1].0, "C4");
    assert!((words[1].1.x - (c4.x + c4.width * 0.5)).abs() < 1e-4);
    assert_eq!(words[1].2, Side::Centre);
}
