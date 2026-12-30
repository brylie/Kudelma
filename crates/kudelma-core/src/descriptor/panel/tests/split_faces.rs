//! The registry's checks of a split face: what it takes, and each bad split
//! face it refuses (module-faces.md, The split face).

use super::*;
use crate::SplitDraw;

/// Levels for the registry tests: the tone alone.
fn levels(_: &[f32]) -> [f32; 2] {
    [1.0, 0.0]
}

/// The parameters of a module with a split face.
static PARAMS: [ParamSpec; 2] = [
    param("frequency", 0.1, 20_000.0, 100.0, "Hz"),
    param("mix", 0.0, 1.0, 1.0, ""),
];

/// What the good face draws.
const DRAW: SplitDraw = SplitDraw {
    tone: 440.0,
    spacing: "frequency",
    levels,
    replaced_by: "in",
};

/// What the good face says and follows.
const SHOWS: &[&str] = &["frequency", "mix"];

/// The panel check of a module whose face draws `draw` with `handles`, and
/// shows the parameters `handles` does not edit.
fn check(draw: SplitDraw, handles: &'static [Handle]) -> Result<(), String> {
    check_showing(draw, handles, if handles.is_empty() { SHOWS } else { &[] })
}

/// [`check`] for a face that shows the parameters `shows`.
fn check_showing(draw: SplitDraw, handles: &'static [Handle], shows: &'static [&'static str]) -> Result<(), String> {
    let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
        kind: FaceKind::Split,
        handles,
        shows,
        reads: &[],
        mode: None,
        draws: FaceDraw::Split(draw),
    }));
    let widgets: &'static [Widget] = Box::leak(Box::new([
        Widget::face(0, 0, 11, 5, face),
        Widget::knob(0, 5, "frequency"),
        Widget::knob(4, 5, "mix"),
    ]));
    let module = ModuleDescriptor {
        params: &PARAMS,
        panel: Panel::new(11, 8, widgets),
        ..NAMED
    };
    module.check_panel()
}

/// The registry takes a split face with no handle, and refuses a bad tone,
/// spacing, mix, or input, and a handle, each by name.
#[test]
fn the_registry_refuses_each_bad_split_face() {
    assert_eq!(check(DRAW, &[]), Ok(()));
    let refused = |draw: SplitDraw, handles: &'static [Handle], expected: &str| {
        let error = check(draw, handles).unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    };
    refused(SplitDraw { tone: 0.0, ..DRAW }, &[], "a frequency above 0");
    refused(SplitDraw { spacing: "mix", ..DRAW }, &[], "no such parameter in Hz");
    let replaced_by = "nothing";
    refused(SplitDraw { replaced_by, ..DRAW }, &[], "no such input");
    const BOTH: &[Handle] = &[Handle::both("frequency", "mix")];
    refused(DRAW, BOTH, "the face shows it");
}

/// The registry refuses a face that shows a parameter it has not, one
/// twice, or one that its own handle edits.
#[test]
fn the_registry_refuses_each_bad_shown_parameter() {
    const ALONG: &[Handle] = &[Handle::along("frequency")];
    let refused = |handles, shows, expected: &str| {
        let error = check_showing(DRAW, handles, shows).unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    };
    refused(&[], &["frequency", "nothing"], "no such parameter");
    refused(&[], &["frequency", "frequency"], "twice");
    refused(ALONG, &["mix", "frequency"], "its handle shows it already");
    refused(&[], &["mix"], "the face shows it");
    refused(ALONG, &["mix"], "the face shows it");
}

/// A face says and follows what its handles edit, then what it only shows, so
/// a parameter whose handle goes keeps both.
#[test]
fn a_face_says_and_follows_what_it_shows() {
    let mut face = FaceSpec {
        kind: FaceKind::Split,
        handles: &[],
        shows: SHOWS,
        reads: &[],
        mode: None,
        draws: FaceDraw::Split(DRAW),
    };
    assert_eq!(face.handle_params().count(), 0);
    assert_eq!(face.said_params().collect::<Vec<_>>(), SHOWS);
    assert_eq!(face.followed_params().collect::<Vec<_>>(), SHOWS);
    face.draws = FaceDraw::Measured { output: "out" };
    const BOTH: &[Handle] = &[Handle::both("frequency", "gain")];
    face.handles = BOTH;
    face.shows = &["mix"];
    assert_eq!(face.said_params().collect::<Vec<_>>(), ["frequency", "gain", "mix"]);
    assert_eq!(face.followed_params().collect::<Vec<_>>(), SHOWS, "only along its axis");
}
