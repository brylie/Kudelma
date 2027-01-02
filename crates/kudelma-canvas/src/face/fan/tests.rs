//! Tests for the voice fan's drawing (module-faces.md, The voice fan).

use super::*;
use crate::face::{Archetype, FaceView, WELL_PADDING};

/// Voice Spread's face: 12 by 4 grid units.
fn layout() -> FaceLayout {
    let view = FaceView {
        archetype: Archetype::Fan,
        width: 12,
        height: 4,
        bars_below: 0,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(10.0, 40.0), Size::new(240.0, 80.0)), &view)
}

/// A fan with a dot at each of `dots`.
fn fan(dots: &[f32]) -> FanPicture {
    FanPicture {
        zero: 0.5,
        reach: [0.0, 1.0],
        amount: 1.0,
        dots: dots.to_vec(),
        readout: "+0.0003".to_string(),
        span: "±0.0005".to_string(),
        ..FanPicture::default()
    }
}

/// The tick, the dots, and the readout each have a row, and
/// none meets the next.
#[test]
fn each_row_has_its_room() {
    let layout = layout();
    assert!(layout.fits);
    let axis = layout.at(0.5, LEVEL).y;
    let half = DARK.faces.fan.dot * 0.5;
    let top = axis - DARK.faces.fan.tick * 0.5;
    assert!(top >= layout.area.y + WELL_PADDING, "the tick is inside the well");
    let words = labels(&layout, &fan(&[0.5]));
    let size = crate::tile_text::LABEL_SIZE;
    let [(_, readout, _), (_, span, _)] = &words[..] else {
        panic!("the readout, and the axis's end: {words:?}");
    };
    assert_eq!(readout.y, span.y);
    assert!(readout.y - size * 0.5 >= axis + half);
}

/// The longest amount and the axis's end share their row, whole and apart.
#[test]
fn the_readout_and_the_axis_end_stand_apart() {
    let layout = layout();
    let size = crate::tile_text::LABEL_SIZE;
    let picture = FanPicture {
        readout: "\u{2212}10.0000".to_string(),
        span: "±10.0000".to_string(),
        ..fan(&[])
    };
    let [(left, from, Side::Start), (right, to, Side::End)] = &labels(&layout, &picture)[..] else {
        panic!("the two texts of the row");
    };
    let clear = (to.x - crate::text_width(right, size)) - (from.x + crate::text_width(left, size));
    assert!(clear >= DARK.chrome.space.gap, "{clear}");
}

/// Bands that meet are one, whatever order the voices stand in, so no place is
/// painted twice and gets brighter; bands apart stay apart.
#[test]
fn bands_that_meet_join() {
    assert_eq!(joined(&[[0.5, 0.7], [0.1, 0.3], [0.6, 0.9]]), [[0.1, 0.3], [0.5, 0.9]]);
    assert_eq!(joined(&[[0.1, 0.9], [0.2, 0.3]]), [[0.1, 0.9]]);
    assert!(joined(&[]).is_empty());
}
