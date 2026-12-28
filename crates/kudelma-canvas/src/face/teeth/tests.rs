//! Tests for the band where a curve's teeth crowd.

use super::*;
use kudelma_style::DARK;

/// Three columns: one from a quarter to three quarters of the plot, one the
/// line covers by itself, and one that goes past both edges.
const COLUMNS: [[f32; 4]; 3] = [[0.0, 0.1, 0.25, 0.75], [0.1, 0.2, 0.5, 0.5], [0.2, 0.3, -0.5, 1.5]];

/// A plain graph.
fn layout() -> FaceLayout {
    FaceLayout::curve(Rect::new(Point::ORIGIN, Size::new(260.0, 120.0)), 1)
}

/// A column is filled from its lowest to its highest level, cut to the plot,
/// in its colour, and one the line covers by itself has no fill
/// (module-faces.md, A curve with many teeth).
#[test]
fn a_crowded_column_is_filled_between_its_levels() {
    let layout = layout();
    let shapes = fill(&layout, &COLUMNS, DARK.face_teeth(), &DARK);
    assert_eq!(shapes.len(), 2, "the flat column has none");
    let plot = layout.plot;
    for (shape, [x, top, tall]) in shapes.iter().zip([[0.0, 0.25, 0.5], [0.2, 0.0, 1.0]]) {
        let [left, up, _, height] = shape.rect();
        assert!((left - (plot.x + x * plot.width)).abs() < 1e-3, "{shape:?}");
        assert!((up - (plot.y + top * plot.height)).abs() < 1e-3, "{shape:?}");
        assert!((height - tall * plot.height).abs() < 1e-3, "{shape:?}");
        assert_eq!(shape.fill(), kudelma_ui::paint::packed(DARK.face_teeth()));
    }
}

/// A band's foot has a line where the band is drawn: none under a column the
/// line of the peaks covers, and none along the graph's edge where the floors
/// go past it.
#[test]
fn a_bands_foot_is_a_line_at_its_floors() {
    let layout = layout();
    let pieces = foot(&layout, &COLUMNS, 1.0, &DARK);
    let drawn: Vec<_> = pieces.iter().filter(|piece| piece.2).collect();
    assert_eq!(drawn.len(), 1, "{pieces:?}");
    assert_eq!((drawn[0].0, drawn[0].1), (layout.at(0.0, 0.25), layout.at(0.1, 0.25)));
}
