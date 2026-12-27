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

/// The registry takes a track with one handle along it and a band with one
/// that moves up and down, and refuses a display value the module lacks or
/// the face does not read, and a handle on the wrong axis.
#[test]
fn the_registry_refuses_each_bad_stereo_field_face() {
    const PLACE: FieldDraw = FieldDraw::Place {
        now: "now",
        sides: ["left", "right"],
    };
    const WIDE: FieldDraw = FieldDraw::Wide {
        mid: "left",
        side: "right",
    };
    const ALONG: &[Handle] = &[Handle::along("place")];
    const LEVEL: &[Handle] = &[Handle::level("place")];
    const READS: &[&str] = &["now", "left", "right"];
    assert_eq!(check(PLACE, ALONG, READS), Ok(()));
    assert_eq!(check(WIDE, LEVEL, &["left", "right"]), Ok(()));
    let refused = |draw, handles, reads, expected: &str| {
        let error = check(draw, handles, reads).unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    };
    let missing = FieldDraw::Wide {
        mid: "left",
        side: "nothing",
    };
    refused(missing, LEVEL, &["left"], "no display value `nothing`");
    refused(PLACE, ALONG, &["now", "left"], "`right` is not in its reads");
    refused(PLACE, LEVEL, READS, "moves along");
    refused(WIDE, ALONG, &["left", "right"], "moves up and down");
}
