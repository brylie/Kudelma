//! The registry's checks of a circle face: what it takes, and each bad one it
//! refuses (module-faces.md, The circle face).

use super::*;
use crate::{CircleDraw, DisplayKind, DisplayRange, DisplaySpec};

/// A display value called `name`.
const fn display(name: &'static str) -> DisplaySpec {
    DisplaySpec {
        name,
        label: "Level",
        description: "A level.",
        kind: DisplayKind::Level,
        range: DisplayRange::UNIT,
        text: None,
    }
}

/// The display values of the module under test.
static DISPLAYS: [DisplaySpec; 2] = [display("level"), display("turn")];

/// Its one parameter, which no circle has a use for.
static PARAMS: [ParamSpec; 1] = [param("place", -1.0, 1.0, 0.0, "")];

/// The panel check of a module whose face draws `draw` with `handles`, and
/// reads `reads`.
fn check(draw: CircleDraw, handles: &'static [Handle], reads: &'static [&'static str]) -> Result<(), String> {
    let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
        kind: FaceKind::Circle,
        handles,
        shows: &[],
        reads,
        mode: None,
        draws: FaceDraw::Circle(draw),
    }));
    let widgets: &'static [Widget] = Box::leak(Box::new([Widget::face(0, 0, 9, 6, face), Widget::knob(3, 6, "place")]));
    let module = ModuleDescriptor {
        params: &PARAMS,
        displays: &DISPLAYS,
        panel: Panel::new(9, 9, widgets),
        ..NAMED
    };
    module.check_panel()
}

/// The registry takes a circle that names the module's outputs and reads its
/// two values, and refuses a value the module lacks or the face does not
/// read, a name no output has, and a handle.
#[test]
fn the_registry_refuses_each_bad_circle_face() {
    let label = NAMED.outputs[0].label;
    let good = CircleDraw {
        level: "level",
        turn: "turn",
        names: [label; 3],
    };
    const READS: &[&str] = &["level", "turn"];
    assert_eq!(check(good, &[], READS), Ok(()));
    let refused = |draw, handles, reads, expected: &str| {
        let error = check(draw, handles, reads).unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    };
    let missing = CircleDraw {
        turn: "nothing",
        ..good
    };
    refused(missing, &[], READS, "no display value `nothing`");
    refused(good, &[], &["level"], "`turn` is not in its reads");
    let unnamed = CircleDraw {
        names: [label, label, "nowhere"],
        ..good
    };
    refused(unnamed, &[], READS, "no output is labelled `nowhere`");
    const ALONG: &[Handle] = &[Handle::along("place")];
    refused(good, ALONG, READS, "no handle");
}
