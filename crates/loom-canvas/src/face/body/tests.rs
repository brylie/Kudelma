//! The body form's picture (module-faces.md, The body form).

use super::*;
use crate::face::Archetype;

/// A body face's layout, 200 by 100 px with one row of readouts.
fn layout() -> FaceLayout {
    let face = crate::face::FaceView {
        archetype: Archetype::Body,
        width: 16,
        height: 7,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(10.0, 20.0), Size::new(200.0, 100.0)), &face)
}

/// The overlay's shapes of `shape` at `swing`.
fn drawn(shape: BodyShape, swing: f32, full: bool) -> Vec<Shape> {
    let value = FaceValue {
        picture: FacePicture::Body(BodyPicture {
            shape,
            corner: String::new(),
        }),
        ..FaceValue::default()
    };
    marks(&layout(), &value, BodyLive { swing }, full, &loom_style::DARK)
}

/// Every body.
const SHAPES: [BodyShape; 4] = [BodyShape::Bar, BodyShape::Tube, BodyShape::Bowl, BodyShape::Tine];

/// A free bar stands still at its cords, and both modes are 1 at a free end.
#[test]
fn the_modes_stand_still_where_they_are_held() {
    assert!(free_bar(CORD).abs() < 2e-3);
    assert!(free_bar(1.0 - CORD).abs() < 2e-3);
    assert!((free_bar(0.0) - 1.0).abs() < 1e-6);
    assert!((free_bar(1.0).abs() - 1.0).abs() < 2e-3);
    assert_eq!(held_bar(0.0), 0.0);
    assert!((held_bar(1.0) - 1.0).abs() < 2e-3);
}

/// At rest there is no band, and a swing adds one.
#[test]
fn a_band_shows_only_while_it_swings() {
    for shape in SHAPES {
        assert!(drawn(shape, 0.0, true).is_empty(), "{shape:?}");
        assert!(drawn(shape, f32::NAN, true).is_empty(), "{shape:?}");
        let swings = drawn(shape, 0.5, true);
        let reduced = drawn(shape, 0.5, false);
        assert!(reduced.len() < swings.len() && reduced.len() > PIECES, "{shape:?}");
    }
}

/// The widest swing, and one past it, stay inside the well.
#[test]
fn a_swing_stays_in_the_well() {
    let layout = layout();
    let (well, plot) = (layout.area, layout.plot);
    for shape in SHAPES {
        for station in stations(plot, shape) {
            for side in [-1.0, 1.0] {
                let at = moved(&station, side * widest(plot, shape) * station.share);
                assert!(at.x >= well.x && at.x <= well.x + well.width, "{shape:?}: {at:?}");
                assert!(
                    at.y >= plot.y - 2.0 && at.y <= plot.y + plot.height + 2.0,
                    "{shape:?}: {at:?}"
                );
            }
        }
        let shown = |swing| format!("{:?}", drawn(shape, swing, true));
        assert_eq!(shown(1.0), shown(3.0));
    }
}

/// Position goes from the bar's end to its middle.
#[test]
fn position_is_a_place_on_half_the_bar() {
    let layout = layout();
    let x = |position| layout.handle_centre(handle_place(position, true)).x;
    assert_eq!(x(0.0), layout.plot.x);
    assert_eq!(x(1.0), layout.plot.x + layout.plot.width * 0.5);
}
