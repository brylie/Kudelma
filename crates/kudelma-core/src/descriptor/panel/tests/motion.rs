//! The registry's checks of a response curve that moves by itself
//! (module-faces.md, A curve that moves by itself).

use super::*;
use crate::{DisplayRange, DisplaySpec, MotionForm, ResponseMotion};

/// The panel check of a module whose curve opens by `param`, with faint
/// curves at `faint` and `reads` display values.
fn check(param: &'static str, faint: &'static [f32], reads: &'static [&'static str]) -> Result<(), String> {
    let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
        handles: &[],
        shows: &[],
        reads,
        draws: FaceDraw::ResponseCurve {
            responses: &["low"],
            shapes: &[],
            magnitude: flat,
            axis: crate::ResponseAxis::Level([-48.0, 24.0]),
            every_response: false,
            peaks: None,
            turns: None,
            whole: None,
            follows_scale: false,
            motion: Some(ResponseMotion {
                param,
                at: |_, reading| reading,
                faint,
                form: MotionForm::Opening { hz: |_, _| 1_000.0 },
            }),
            ring: None,
            line: None,
        },
        ..FACE
    }));
    let widgets: &'static [Widget] =
        Box::leak(Box::new([Widget::face(0, 0, 9, 4, face), Widget::knob(0, 4, "cutoff")]));
    /// How far the test's module is open.
    static DISPLAYS: [DisplaySpec; 1] = [DisplaySpec {
        name: "open_now",
        label: "Open now",
        description: "How far it is open.",
        kind: DisplayKind::Level,
        range: DisplayRange::UNIT,
        text: None,
    }];
    let module = ModuleDescriptor {
        panel: Panel::new(9, 7, widgets),
        displays: &DISPLAYS,
        ..NAMED
    };
    module.check_panel()
}

/// The registry takes a curve that opens with one reading, and
/// refuses each part that is wrong, by name.
#[test]
fn the_registry_refuses_each_bad_moving_curve() {
    const READS: &[&str] = &["open_now"];
    assert_eq!(check("cutoff", &[0.5], READS), Ok(()));
    let refused = |result: Result<(), String>, why: &str| {
        let error = result.unwrap_err();
        assert!(error.contains(why), "{error}");
    };
    refused(check("nothing", &[0.5], READS), "`nothing`: no such parameter");
    refused(check("cutoff", &[1.5], READS), "lie from 0 to 1");
    refused(check("cutoff", &[0.5], &[]), "reads 1 display values, not 0");
}
