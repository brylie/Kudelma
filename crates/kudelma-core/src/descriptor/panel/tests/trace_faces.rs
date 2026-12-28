//! The registry's checks of a time trace's levels, scale, and range
//! (module-faces.md, The time trace).

use super::*;
use crate::{TraceDraw, TraceLine, TraceScale, no_marks};

/// The parameter whose value is a level on the plot.
static PARAMS: [ParamSpec; 1] = [param("threshold", 0.0, 1.0, 0.5, "")];

/// What comes out.
static OUTPUT: [PortSpec; 1] = [PortSpec {
    name: "out",
    ..NAMED.inputs[0]
}];

/// What the good face draws.
const DRAW: TraceDraw = TraceDraw {
    lines: &[TraceLine::input("in"), TraceLine::output("out")],
    range: None,
    marks: no_marks,
    levels: &["threshold"],
    scale: TraceScale::Even,
    step: None,
    gap: None,
};

/// The panel check of a module whose face draws `draw`.
fn check(draw: TraceDraw) -> Result<(), String> {
    let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
        kind: FaceKind::TimeTrace,
        handles: &[],
        shows: &[],
        reads: &[],
        mode: None,
        draws: FaceDraw::TimeTrace(draw),
    }));
    let widgets: &'static [Widget] = Box::leak(Box::new([
        Widget::face(0, 0, 11, 6, face),
        Widget::knob(4, 6, "threshold"),
    ]));
    let module = ModuleDescriptor {
        outputs: &OUTPUT,
        params: &PARAMS,
        panel: Panel::new(11, 9, widgets),
        ..NAMED
    };
    module.check_panel()
}

/// The registry takes a trace with a level, and refuses a level that is no
/// parameter, a scale with no level, a level beside a range, a sound that is
/// not on a dB scale, and a second row above.
#[test]
fn the_registry_refuses_each_bad_scale() {
    assert_eq!(check(DRAW), Ok(()));
    let refused = |draw: TraceDraw, expected: &str| {
        let error = check(draw).unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    };
    let levels = &["none"];
    refused(TraceDraw { levels, ..DRAW }, "no such parameter");
    let scale = TraceScale::Decibels;
    refused(
        TraceDraw {
            levels: &[],
            scale,
            ..DRAW
        },
        "it has none",
    );
    let range: Option<crate::TraceRange> = Some(|_| [0.0, 1.0]);
    refused(TraceDraw { range, ..DRAW }, "not both");
    assert_eq!(
        check(TraceDraw {
            range,
            levels: &[],
            ..DRAW
        }),
        Ok(())
    );
    let lines = const { &[TraceLine::sound("in"), TraceLine::output("out")] };
    refused(TraceDraw { lines, ..DRAW }, "only on a dB scale");
    assert_eq!(check(TraceDraw { lines, scale, ..DRAW }), Ok(()));
    let lines = const { &[TraceLine::above("in"), TraceLine::above("in"), TraceLine::output("out")] };
    refused(TraceDraw { lines, ..DRAW }, "one row over its plot");
}
