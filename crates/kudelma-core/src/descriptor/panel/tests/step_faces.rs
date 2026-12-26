//! The registry's checks of a time trace that shows the answer to one step
//! while its input has no cable (module-faces.md, The step answer).

use super::*;
use crate::{StepDraw, TraceDraw, TraceLine};

/// The parameters of a module with a step answer.
static PARAMS: [ParamSpec; 3] = [
    param("rise", 0.001, 10.0, 0.05, "s"),
    param("fall", 0.001, 10.0, 0.05, "s"),
    param("depth", 0.0, 1.0, 0.5, ""),
];

/// The good step answer.
const STEP: StepDraw = StepDraw {
    input: "in",
    times: ["rise", "fall"],
};

/// The panel check of a module whose time trace has `step` and `handles`.
fn check(step: Option<StepDraw>, handles: &'static [Handle]) -> Result<(), String> {
    let lines: &'static [TraceLine] = Box::leak(Box::new([TraceLine::output("out")]));
    let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
        kind: FaceKind::TimeTrace,
        handles,
        reads: &[],
        mode: None,
        draws: FaceDraw::TimeTrace(TraceDraw {
            lines,
            range: None,
            marks: crate::no_marks,
            step,
        }),
    }));
    let widgets: &'static [Widget] = Box::leak(Box::new([
        Widget::face(0, 0, 11, 5, face),
        Widget::knob(0, 5, "rise"),
        Widget::knob(3, 5, "fall"),
        Widget::knob(6, 5, "depth"),
    ]));
    let (mut input, mut output) = (NAMED.outputs[0], NAMED.outputs[0]);
    (input.name, output.name) = ("in", "out");
    let module = ModuleDescriptor {
        params: &PARAMS,
        inputs: Box::leak(Box::new([input])),
        outputs: Box::leak(Box::new([output])),
        panel: Panel::new(11, 8, widgets),
        ..NAMED
    };
    module.check_panel()
}

/// The registry takes a step answer with one handle along each of its times,
/// and refuses a bad input, time, or handle, and a handle on a plain trace.
#[test]
fn the_registry_refuses_each_bad_step_answer() {
    const BOTH: &[Handle] = &[Handle::along("rise"), Handle::along("fall")];
    assert_eq!(check(Some(STEP), BOTH), Ok(()));
    let refused = |step: Option<StepDraw>, handles: &'static [Handle], expected: &str| {
        let error = check(step, handles).unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    };
    refused(Some(StepDraw { input: "key", ..STEP }), BOTH, "a step answer to `key`");
    let times = ["rise", "depth"];
    refused(Some(StepDraw { times, ..STEP }), BOTH, "a step answer takes `depth`");
    refused(Some(STEP), const { &[Handle::along("rise")] }, "one handle along each");
    refused(
        Some(STEP),
        const { &[Handle::level("rise"), Handle::level("fall")] },
        "one handle along each",
    );
    refused(None, BOTH, "handles only on a step answer");
}
