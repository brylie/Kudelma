//! The registry's checks of a blend face: what it takes, and each bad blend
//! face it refuses (module-faces.md, The blend face).

use super::*;
use crate::BlendDraw;

/// The parameters of a module with a blend face.
static PARAMS: [ParamSpec; 3] = [
    param("mix", 0.0, 1.0, 0.5, ""),
    ParamSpec {
        options: ParamOptions {
            choices: &["Equal power", "Linear"],
            integer: true,
            ..ParamOptions::DEFAULT
        },
        ..param("law", 0.0, 1.0, 0.0, "")
    },
    param("wide", 0.0, 2.0, 1.0, ""),
];

/// What the good face draws.
const DRAW: BlendDraw = BlendDraw {
    gains: |_, mix| [1.0 - mix, mix],
    inputs: ["a", "b"],
    mix: "mix",
    law: "law",
};

/// The panel check of a module whose face draws `draw` with `handles`.
fn check(draw: BlendDraw, handles: &'static [Handle]) -> Result<(), String> {
    let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
        kind: FaceKind::Blend,
        handles,
        shows: &[],
        reads: &[],
        mode: None,
        draws: FaceDraw::Blend(draw),
    }));
    let widgets: &'static [Widget] = Box::leak(Box::new([
        Widget::face(0, 0, 11, 5, face),
        Widget::knob(0, 5, "mix"),
        Widget::knob(3, 5, "law"),
        Widget::knob(6, 5, "wide"),
    ]));
    let (mut a, mut b) = (NAMED.outputs[0], NAMED.outputs[0]);
    (a.name, b.name) = ("a", "b");
    let module = ModuleDescriptor {
        params: &PARAMS,
        inputs: Box::leak(Box::new([a, b])),
        panel: Panel::new(11, 8, widgets),
        ..NAMED
    };
    module.check_panel()
}

/// The registry takes a blend face with no handle, and refuses a bad input,
/// control, or law, and any handle, each by name.
#[test]
fn the_registry_refuses_each_bad_blend_face() {
    assert_eq!(check(DRAW, &[]), Ok(()));
    let refused = |draw: BlendDraw, handles: &'static [Handle], expected: &str| {
        let error = check(draw, handles).unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    };
    let inputs = ["a", "c"];
    refused(BlendDraw { inputs, ..DRAW }, &[], "a blend of `c`");
    refused(BlendDraw { mix: "wide", ..DRAW }, &[], "a blend by `wide`");
    refused(BlendDraw { law: "wide", ..DRAW }, &[], "a blend's law `wide`");
    refused(DRAW, const { &[Handle::along("mix")] }, "no handles");
}
