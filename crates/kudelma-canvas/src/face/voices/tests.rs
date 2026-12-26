//! Tests for the voice cells' drawing (module-faces.md, The voice cells).

use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_style::DARK;

/// Voice Merge's face: 12 by 5 grid units.
fn layout() -> FaceLayout {
    let view = FaceView {
        archetype: Archetype::Voices,
        width: 12,
        height: 5,
        bars_below: 0,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(10.0, 40.0), Size::new(240.0, 100.0)), &view)
}

/// At every count each voice has a cell a number fits in, no two overlap,
/// and the bars under the last row keep clear of the words.
#[test]
fn every_count_fits_in_two_rows() {
    let layout = layout();
    assert!(layout.fits);
    let words = layout.readouts.expect("a row for the words");
    for count in 0..=MAX_VOICE_CELLS {
        let cells = cells(&layout, &VoicesPicture { count }, &DARK);
        assert_eq!(cells.len(), count);
        for (i, cell) in cells.iter().enumerate() {
            let number = crate::text_width(&(i + 1).to_string(), crate::tile_text::LABEL_SIZE);
            assert!(cell.width >= number + 4.0, "{count} voices: {} px", cell.width);
            assert!(cell.x >= layout.plot.x - 0.01);
            assert!(cell.x + cell.width <= layout.plot.x + layout.plot.width + 0.01);
            let bar = cell.y + cell.height + DARK.faces.voices.bar_gap + DARK.faces.voices.bar;
            assert!(
                bar <= words.y,
                "{count} voices: the bar ends at {bar}, the words start at {}",
                words.y
            );
            for other in &cells[..i] {
                assert!(cell.intersection(*other).is_none(), "{count} voices");
            }
        }
        let rows: std::collections::BTreeSet<i32> = cells.iter().map(|cell| cell.y as i32).collect();
        assert!(rows.len() <= 2, "{count} voices");
    }
}

/// A lone voice's cell is as wide as the plot, and two voices leave room
/// for two more in their row.
#[test]
fn a_lone_voice_has_the_whole_row() {
    let layout = layout();
    let widths = |count| -> Vec<f32> {
        cells(&layout, &VoicesPicture { count }, &DARK)
            .iter()
            .map(|cell| cell.width)
            .collect()
    };
    assert_eq!(widths(1), [layout.plot.width]);
    assert_eq!(widths(2)[..], widths(4)[..2]);
}

/// Held, let go, and unused differ by fill and outline, the bar stands
/// under a carried voice only, and the ring lies wholly outside its cell.
#[test]
fn each_state_has_its_own_marks() {
    let picture = VoicesPicture { count: 4 };
    let layout = layout();
    let mark = |state, new, carried| VoiceMark { state, new, carried };
    let marks_of = |voice: VoiceMark| {
        let mut live = VoicesLive::default();
        live.voices[1] = voice;
        marks(&layout, &picture, &live, &DARK)
    };
    assert!(marks_of(mark(VoiceState::Unused, false, false)).is_empty());
    let held = marks_of(mark(VoiceState::Held, false, false));
    let released = marks_of(mark(VoiceState::Released, false, false));
    assert_eq!((held.len(), released.len()), (1, 1));
    assert_ne!(format!("{held:?}"), format!("{released:?}"));
    assert_eq!(marks_of(mark(VoiceState::Unused, false, true)).len(), 1, "the bar");
    assert_eq!(marks_of(mark(VoiceState::Held, true, true)).len(), 3);
}

/// Each number passes 4.5:1 on its cell, and a held cell differs from an
/// unused one, and an outline from the well, by 3:1 at least.
#[test]
fn numbers_and_states_have_contrast() {
    let (gate, surfaces) = (DARK.roles.gate, DARK.surfaces);
    let ratio = kudelma_style::measure::contrast_ratio;
    assert!(ratio(DARK.faces.voices.text, gate) >= 4.5);
    assert!(ratio(surfaces.text, surfaces.face_well) >= 4.5);
    assert!(ratio(surfaces.text_dim, surfaces.slot) >= 4.5);
    assert!(ratio(gate, surfaces.slot) >= 3.0);
    assert!(ratio(gate, surfaces.face_well) >= 3.0);
    assert!(ratio(surfaces.text, surfaces.face_well) >= 3.0, "the bar");
}

/// Up to 8 voices each cell has its number at the left and its note's name
/// at the right, with room between them. A name too long for both, below
/// 16 Hz, has the cell alone. From 9 voices a cell has its number alone.
#[test]
fn a_name_fits_beside_its_number_up_to_8_voices() {
    let layout = layout();
    let look = &DARK.faces.voices;
    let wide = |text: &str| crate::text_width(text, crate::tile_text::LABEL_SIZE);
    for count in 1..=MAX_VOICE_CELLS {
        for (name, beside) in [
            ("C#4", true),
            ("G#9", true),
            ("\u{2013}", true),
            ("C#\u{2212}1", count == 1),
        ] {
            let picture = VoicesPicture { count };
            let live = VoicesLive {
                names: vec![name.to_string(); count],
                ..VoicesLive::default()
            };
            let names = names(&layout, &picture, Some(&live), &DARK);
            let numbers = numbers(&layout, &picture, Some(&live), &DARK);
            if count > 8 {
                assert_eq!((names.len(), numbers.len()), (0, count));
                continue;
            }
            assert_eq!(names.len(), count);
            assert_eq!(numbers.len(), if beside { count } else { 0 }, "{count} voices, {name}");
            for (cell, (_, right, _)) in cells(&layout, &picture, &DARK).iter().zip(&names) {
                assert!(right.x - wide(name) >= cell.x + 2.0, "{name} stays in its cell");
            }
            for ((_, right, _), (number, left, ..)) in names.iter().zip(&numbers) {
                let gap = (right.x - wide(name)) - (left.x + wide(number));
                assert!(gap >= look.name_gap - 0.01, "{count} voices: {gap} px before {name}");
            }
        }
    }
    let unnamed = VoicesLive::default();
    let picture = VoicesPicture { count: 4 };
    assert!(names(&layout, &picture, Some(&unnamed), &DARK).is_empty());
}
