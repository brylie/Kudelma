//! The registry's checks of a response curve that moves by itself
//! (module-faces.md, A curve that moves by itself).

use super::*;
use crate::{DisplayRange, DisplaySpec, HandleStand, MotionForm, ResponseMotion};

/// Where the test's handle stands: at 1 kHz.
fn at_one(_: &[f32], _: &crate::ResponseContext<'_>, _: Option<usize>) -> Option<(usize, f32)> {
    Some((0, 1_000.0))
}

/// The panel check of a module whose curve opens by `param`, with faint
/// curves at `faint`, `reads` display values, and a handle that stands on it
/// or not.
fn check(
    param: &'static str,
    faint: &'static [f32],
    reads: &'static [&'static str],
    stands: bool,
) -> Result<(), String> {
    /// The one handle of the test's face.
    static HANDLES: [Handle; 1] = [Handle::along("cutoff")];
    let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
        handles: &HANDLES,
        reads,
        draws: FaceDraw::ResponseCurve {
            responses: &["low"],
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
                form: MotionForm::Opening,
            }),
            ring: None,
            stand: stands.then_some(HandleStand {
                param: "cutoff",
                at: at_one,
            }),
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

/// The registry takes a curve that opens with one reading and a handle that
/// stands on it, and refuses each part that is wrong, by name.
#[test]
fn the_registry_refuses_each_bad_moving_curve() {
    const READS: &[&str] = &["open_now"];
    assert_eq!(check("cutoff", &[0.5], READS, true), Ok(()));
    let refused = |result: Result<(), String>, why: &str| {
        let error = result.unwrap_err();
        assert!(error.contains(why), "{error}");
    };
    refused(check("nothing", &[0.5], READS, true), "`nothing`: no such parameter");
    refused(check("cutoff", &[1.5], READS, true), "lie from 0 to 1");
    refused(check("cutoff", &[0.5], &[], true), "reads 1 display values, not 0");
    refused(check("cutoff", &[0.5], READS, false), "no handle stands on the curve");
}
