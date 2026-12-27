//! Tests for the circle face in the app: its words, and what it shows now.

use super::*;
use kudelma_modules::filter::hilbert::HILBERT;

/// The pair's face for the display values `level` and `turn`, with motion
/// `reduced` or not.
fn at(level: f32, turn: f32, reduced: bool) -> CircleLive {
    let (widget, face) = HILBERT.face().unwrap();
    let FaceDraw::Circle(draw) = face.draws else {
        panic!("a circle face");
    };
    let mut readings = FaceReadings {
        reduced,
        ..FaceReadings::default()
    };
    for (index, read) in [level, turn].into_iter().enumerate() {
        readings.reads.insert((7, widget, index), read);
    }
    live(ModuleId(7), widget, face, draw, &readings)
}

/// The face names its two axes and the circle's size after the outputs, and
/// has no handle.
#[test]
fn the_circle_names_its_outputs() {
    let (controller, id) = crate::faces::tests::one(&HILBERT);
    let node = controller.graph().node(id).unwrap();
    let value = value(&HILBERT, HILBERT.face().unwrap().1, node);
    assert_eq!(
        value.line,
        "Quarter-Cycle Pair circle. 0° goes across and 90° goes up. The circle's size is Envelope."
    );
    assert!(value.handles.is_empty());
}

/// The circle follows the level and the dot follows the turn; with reduced
/// motion the dot holds still and the circle still follows.
#[test]
fn reduced_motion_holds_the_dot_and_not_the_circle() {
    let moving = at(0.5, 0.7, false);
    assert_eq!((moving.level, moving.turn), (0.5, 0.7));
    let still = at(0.5, 0.7, true);
    assert_eq!((still.level, still.turn), (0.5, STILL_TURN));
}

/// Silence has no circle and says so; a sound says its level.
#[test]
fn silence_has_no_circle() {
    assert_eq!(at(0.0, 0.3, false).level, 0.0);
    assert_eq!(live_words(&at(0.0, 0.3, false)), "No input.");
    assert_eq!(live_words(&at(0.5, 0.3, false)), "Level 50%.");
}
