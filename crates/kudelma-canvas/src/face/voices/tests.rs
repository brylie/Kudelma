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
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(10.0, 40.0), Size::new(240.0, 100.0)), &view)
}

/// At every count each voice has a place its note's name or its number fits
/// in, no two overlap, and the bars under the last row keep clear of the
/// words. A source of notes has eight places at most, and the lowest notes
/// have the longest names.
#[test]
fn every_count_fits_in_two_rows() {
    let layout = layout();
    assert!(layout.fits);
    let words = layout.readouts.expect("a row for the words");
    let wide = |text: &str| crate::text_width(text, crate::tile_text::LABEL_SIZE);
    for count in 0..=MAX_VOICE_CELLS {
        let cells = cells(&layout, &VoicesPicture { count }, &DARK);
        assert_eq!(cells.len(), count);
        for (i, cell) in cells.iter().enumerate() {
            let number = (i + 1).to_string();
            let longest = if count <= 8 { "C#\u{2212}1" } else { &number };
            assert!(cell.width >= wide(longest) + 4.0, "{count} voices: {} px", cell.width);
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

/// A voice with no note draws nothing, and has no name. A held one is a
/// filled cell, with a bar when it goes to the output and a ring when it is
/// new.
#[test]
fn only_a_note_draws() {
    let picture = VoicesPicture { count: 4 };
    let layout = layout();
    let mark = |new, carried| VoiceMark {
        shown: true,
        new,
        carried,
    };
    let live = |voice: VoiceMark| {
        let mut live = VoicesLive {
            names: ["C4", "D4", "E4", "G4"].map(String::from).to_vec(),
            ..VoicesLive::default()
        };
        live.voices[1] = voice;
        live
    };
    let none = live(VoiceMark::default());
    assert!(marks(&layout, &picture, &none, &DARK).is_empty());
    assert!(names(&layout, &picture, &none, &DARK).is_empty());
    for (voice, drawn) in [(mark(false, false), 1), (mark(false, true), 2), (mark(true, true), 3)] {
        let live = live(voice);
        assert_eq!(marks(&layout, &picture, &live, &DARK).len(), drawn, "{voice:?}");
        let middle = cells(&layout, &picture, &DARK)[1].center();
        assert_eq!(names(&layout, &picture, &live, &DARK), [("D4", middle)]);
    }
}

/// A name passes 4.5:1 on its cell, and a cell and its bar differ from the
/// well by 3:1 at least.
#[test]
fn names_and_cells_have_contrast() {
    let (gate, surfaces) = (DARK.roles.gate, DARK.surfaces);
    let ratio = kudelma_style::measure::contrast_ratio;
    assert!(ratio(DARK.faces.voices.text, gate) >= 4.5);
    assert!(ratio(gate, surfaces.face_well) >= 3.0);
    assert!(ratio(surfaces.text, surfaces.face_well) >= 3.0, "the bar");
}
