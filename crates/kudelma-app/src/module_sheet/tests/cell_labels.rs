//! What each cell of a sheet holds, against what its label says.

use super::*;

/// What one cell must hold: its label, zoom, vision, and the module's values.
type Held<'a> = (&'a str, f32, Vision, &'a [f32]);

/// Checks every cell of a sheet, in order.
fn holds(sheet: &Sheet, cells: &[Held<'_>]) {
    let labels: Vec<&str> = sheet.cells.iter().map(|cell| cell.label.as_str()).collect();
    let wanted: Vec<&str> = cells.iter().map(|cell| cell.0).collect();
    assert_eq!(labels, wanted);
    for (cell, &(label, zoom, vision, values)) in sheet.cells.iter().zip(cells) {
        assert!((cell.zoom - zoom).abs() < 1e-4, "{label}: zoom {}", cell.zoom);
        assert_eq!(cell.vision, vision, "{label}");
        let held = params(sheet, cell);
        let same = held
            .iter()
            .zip(values)
            .all(|(a, b)| (a - b).abs() < 1e-3 * b.abs().max(1e-3));
        assert!(same && held.len() == values.len(), "{label}: {held:?}, not {values:?}");
    }
}

/// Every cell of the Multimode Filter's sheet, written out, so a cell that shows other values,
/// another zoom, or another vision than its label says fails. It has knobs
/// alone, so no widest text cell.
#[test]
fn each_cell_holds_what_its_label_says() {
    use Vision::{Deuteranopia, Normal, Protanopia, Tritanopia};
    let edges = kudelma_style::DARK.detail_zooms();
    let (wide, reduced, far, names) = (
        kudelma_canvas::DEFAULT_ZOOM,
        kudelma_canvas::READABLE_ZOOM,
        edges.far,
        edges.names,
    );
    // Cutoff, Resonance, Key track, and its amount.
    let plain: &[f32] = &[1_000.0, 0.2, 0.0, 1.0];
    let tracking: &[f32] = &[1_000.0, 0.2, 1.0, 1.0];
    holds(
        &sheet(filter::SVF.id, SHORT),
        &[
            ("Close, 180%", 1.8, Normal, plain),
            ("100%", 1.0, Normal, plain),
            ("Default zoom, 82%", wide, Normal, plain),
            ("Reduced, 54%", reduced, Normal, plain),
            ("Reduced, 34%", far, Normal, plain),
            ("Icon and name, 22%", names, Normal, plain),
            ("Cutoff hover text", 1.0, Normal, plain),
            // The first of the longest texts, where every letter is as wide.
            (
                "Cutoff focused, widest text 10.2 kHz",
                1.0,
                Normal,
                &[10_187.4, 0.2, 0.0, 1.0],
            ),
            ("In port focused", 1.0, Normal, plain),
            ("Selected and focused", 1.0, Normal, plain),
            ("Every control at minimum", 1.0, Normal, &[20.0, 0.0, 0.0, 0.0]),
            ("Every control at maximum", 1.0, Normal, &[20_000.0, 1.0, 1.0, 2.0]),
            ("Every control modulated", 1.0, Normal, plain),
            ("Key track off, E5 in Pitch, 100%", 1.0, Normal, plain),
            ("Key track on, E5 in Pitch, 100%", 1.0, Normal, tracking),
            ("Key track off, 82%", 0.82, Normal, plain),
            ("Key track on, E5 in Pitch, 82%", 0.82, Normal, tracking),
            ("Driven", 1.0, Normal, plain),
            ("Driven, with reduced motion", 1.0, Normal, plain),
            ("Driven, with increased contrast", 1.0, Normal, plain),
            ("Driven, seen with protanopia", 1.0, Protanopia, plain),
            ("Driven, seen with deuteranopia", 1.0, Deuteranopia, plain),
            ("Driven, seen with tritanopia", 1.0, Tritanopia, plain),
        ],
    );
}

/// As [`each_cell_holds_what_its_label_says`], for Euclid, which has number boxes.
#[test]
fn each_cell_with_number_boxes_holds_what_its_label_says() {
    use Vision::{Deuteranopia, Normal, Protanopia, Tritanopia};
    let edges = kudelma_style::DARK.detail_zooms();
    let (wide, reduced, far, names) = (
        kudelma_canvas::DEFAULT_ZOOM,
        kudelma_canvas::READABLE_ZOOM,
        edges.far,
        edges.names,
    );
    let plain: &[f32] = &[0.0, 16.0, 4.0, 0.0, 1.0];
    let widest: &[f32] = &[0.0, 10.0, 10.0, 10.0, 0.996_132_8];
    holds(
        &sheet(gate::EUCLID.id, SHORT),
        &[
            ("Close, 133%", 4.0 / 3.0, Normal, plain),
            ("100%", 1.0, Normal, plain),
            ("Default zoom, 82%", wide, Normal, plain),
            ("Reduced, 54%", reduced, Normal, plain),
            ("Reduced, 34%", far, Normal, plain),
            ("Icon and name, 22%", names, Normal, plain),
            ("Source hover text", 1.0, Normal, plain),
            // The first value that reads 100%, where every letter is as wide.
            (
                "Length focused, widest text 100%",
                1.0,
                Normal,
                &[0.0, 16.0, 4.0, 0.0, 0.996_132_8],
            ),
            ("Phase port focused", 1.0, Normal, plain),
            ("Selected and focused", 1.0, Normal, plain),
            ("Every control at minimum", 1.0, Normal, &[0.0, 1.0, 0.0, 0.0, 0.01]),
            ("Every control at maximum", 1.0, Normal, &[0.0, 32.0, 32.0, 31.0, 1.0]),
            ("Source: Phase (default)", 1.0, Normal, plain),
            ("Source: Clock", 1.0, Normal, &[1.0, 16.0, 4.0, 0.0, 1.0]),
            ("Every control at its widest text: Steps 10", 1.0, Normal, widest),
            ("Every control modulated", 1.0, Normal, plain),
            (
                "Clock, before the first clock",
                1.0,
                Normal,
                &[1.0, 16.0, 4.0, 0.0, 1.0],
            ),
            ("Driven", 1.0, Normal, plain),
            ("Driven, with reduced motion", 1.0, Normal, plain),
            ("Driven, with increased contrast", 1.0, Normal, plain),
            ("Driven, seen with protanopia", 1.0, Protanopia, plain),
            ("Driven, seen with deuteranopia", 1.0, Deuteranopia, plain),
            ("Driven, seen with tritanopia", 1.0, Tritanopia, plain),
        ],
    );
}
