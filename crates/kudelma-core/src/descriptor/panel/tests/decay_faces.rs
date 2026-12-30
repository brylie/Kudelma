//! The registry's checks of a decay face: what it takes, and each bad one it
//! refuses (module-faces.md, The decay face).

use super::*;
use crate::{DecayDraw, DecayPicture, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec};

/// The display values of the module under test: its light.
static DISPLAYS: [DisplaySpec; 1] = [DisplaySpec {
    name: "edge",
    label: "Light",
    description: "The light.",
    kind: DisplayKind::Level,
    range: DisplayRange {
        min: 0.0,
        max: 1.0,
        unit: "",
        format: DisplayFormat::Number { decimals: 2 },
    },
    text: None,
}];

/// Its parameters: two times, and one that is no time.
static PARAMS: [ParamSpec; 3] = [
    param("gap", 0.0, 0.25, 0.0, "s"),
    param("decay", 0.1, 60.0, 1.0, "s"),
    param("size", 0.0, 1.0, 0.5, ""),
];

/// A good decay draw, which each case changes.
const DRAW: DecayDraw = DecayDraw {
    picture: |_, _| DecayPicture::default(),
    outline: |_, _| Vec::new(),
    light: |_, share| share,
    line: |_| String::new(),
    times: ["gap", "decay"],
    leaves_out: &[],
    edge: "edge",
};

/// The panel check of a module whose face draws `draw` with `handles`, and
/// reads `reads`.
fn check(draw: DecayDraw, handles: &'static [Handle], reads: &'static [&'static str]) -> Result<(), String> {
    let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
        kind: FaceKind::Decay,
        handles,
        shows: &[],
        reads,
        mode: None,
        draws: FaceDraw::Decay(draw),
    }));
    let widgets: &'static [Widget] = Box::leak(Box::new([
        Widget::face(0, 0, 9, 3, face),
        Widget::knob(0, 3, "gap"),
        Widget::knob(3, 3, "decay"),
        Widget::knob(6, 3, "size"),
    ]));
    let module = ModuleDescriptor {
        params: &PARAMS,
        displays: &DISPLAYS,
        panel: Panel::new(9, 6, widgets),
        ..NAMED
    };
    module.check_panel()
}

/// The registry takes a decay face with its light and its two times, and
/// refuses a light the module lacks or the face does not read, a time that is
/// missing or is no time, and a handle.
#[test]
fn the_registry_refuses_each_bad_decay_face() {
    const READS: &[&str] = &["edge"];
    assert_eq!(check(DRAW, &[], READS), Ok(()));
    let refused = |draw, handles, reads, expected: &str| {
        let error = check(draw, handles, reads).unwrap_err();
        assert!(error.contains(expected), "{error}");
    };
    refused(
        DecayDraw { edge: "gone", ..DRAW },
        &[],
        READS,
        "no display value `gone`",
    );
    refused(DRAW, &[], &[], "is not in its reads");
    let missing = DecayDraw {
        times: ["gap", "gone"],
        ..DRAW
    };
    refused(missing, &[], READS, "no parameter `gone` in seconds");
    let untimed = DecayDraw {
        times: ["size", "decay"],
        ..DRAW
    };
    refused(untimed, &[], READS, "no parameter `size` in seconds");
    const ALONG: &[Handle] = &[Handle::along("decay")];
    refused(DRAW, ALONG, READS, "no handle");
}
