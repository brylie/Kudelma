//! The registry's checks of a stereo field face: what it takes, and each bad
//! one it refuses (module-faces.md, The stereo field face).

use super::*;
use crate::{DisplayFormat, DisplayKind, DisplayRange, DisplaySpec, FieldDraw};

/// A display value called `name`.
const fn display(name: &'static str) -> DisplaySpec {
    DisplaySpec {
        name,
        label: "Level",
        description: "A level.",
        kind: DisplayKind::Level,
        range: DisplayRange {
            min: 0.0,
            max: 1.0,
            unit: "",
            format: DisplayFormat::Number { decimals: 2 },
        },
        text: None,
    }
}

/// The display values of the module under test.
static DISPLAYS: [DisplaySpec; 3] = [display("now"), display("left"), display("right")];

/// Its one parameter.
static PARAMS: [ParamSpec; 1] = [param("place", -1.0, 1.0, 0.0, "")];

/// The panel check of a module whose face draws `draw` with `handles`, and
/// reads `reads`.
fn check(draw: FieldDraw, handles: &'static [Handle], reads: &'static [&'static str]) -> Result<(), String> {
    let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
        kind: FaceKind::Field,
        handles,
        shows: &[],
        reads,
        mode: None,
        draws: FaceDraw::Field(draw),
    }));
    let widgets: &'static [Widget] = Box::leak(Box::new([Widget::face(0, 0, 9, 3, face), Widget::knob(3, 3, "place")]));
    let module = ModuleDescriptor {
        params: &PARAMS,
        displays: &DISPLAYS,
        panel: Panel::new(9, 6, widgets),
        ..NAMED
    };
    module.check_panel()
}

/// The registry takes a track and a band with no handle, and refuses a
/// display value the module lacks or the face does not read, a parameter the
/// module lacks, and a handle.
#[test]
fn the_registry_refuses_each_bad_stereo_field_face() {
    const PLACE: FieldDraw = FieldDraw::Place {
        param: "place",
        now: "now",
        sides: ["left", "right"],
    };
    const WIDE: FieldDraw = FieldDraw::Wide {
        param: "place",
        mid: "left",
        side: "right",
    };
    const ALONG: &[Handle] = &[Handle::along("place")];
    const READS: &[&str] = &["now", "left", "right"];
    assert_eq!(check(PLACE, &[], READS), Ok(()));
    assert_eq!(check(WIDE, &[], &["left", "right"]), Ok(()));
    let refused = |draw, handles, reads, expected: &str| {
        let error = check(draw, handles, reads).unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    };
    let missing = FieldDraw::Wide {
        param: "place",
        mid: "left",
        side: "nothing",
    };
    let unset = FieldDraw::Wide {
        param: "nothing",
        mid: "left",
        side: "right",
    };
    refused(missing, &[], &["left"], "no display value `nothing`");
    refused(PLACE, &[], &["now", "left"], "`right` is not in its reads");
    refused(unset, &[], &["left", "right"], "no parameter `nothing`");
    refused(PLACE, ALONG, READS, "has no handle");
    refused(WIDE, ALONG, &["left", "right"], "has no handle");
}
