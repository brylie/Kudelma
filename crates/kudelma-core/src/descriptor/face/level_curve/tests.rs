//! Registry checks for the level curve (module-faces.md, The level curve in
//! a port row).

use crate::descriptor::fixtures::*;
use crate::descriptor::*;

/// A level display of this kind.
const fn level(kind: DisplayKind) -> DisplaySpec {
    DisplaySpec {
        name: "level",
        label: "Level",
        description: "The level each voice has.",
        kind,
        range: DisplayRange::UNIT,
        text: None,
    }
}

/// A level from each voice.
static VOICES: [DisplaySpec; 1] = [level(DisplayKind::Voices)];

/// A level from voice 1 alone.
static ONE: [DisplaySpec; 1] = [level(DisplayKind::Level)];

/// A curve beside `in`, a straight line times nothing.
const DRAW: LevelCurveDraw = LevelCurveDraw {
    port: "in",
    curve: |_, level| level,
    top: 2.0,
    gain: "gain",
    level: "level",
};

/// A face with this drawing and these reads.
const fn face(draw: LevelCurveDraw, reads: &'static [&'static str]) -> FaceSpec {
    FaceSpec {
        kind: FaceKind::LevelCurve,
        handles: &[],
        shows: &[],
        reads,
        mode: None,
        draws: FaceDraw::LevelCurve(draw),
    }
}

/// Checks a module with this face, at this size, and these displays.
fn check(face: &'static FaceSpec, size: u8, displays: &'static [DisplaySpec]) -> Result<(), String> {
    static PARAMS: [ParamSpec; 1] = [GAIN];
    let widgets: &'static [Widget] = Box::leak(Box::new([Widget::face(0, 0, size, size, face)]));
    ModuleDescriptor {
        displays,
        params: &PARAMS,
        panel: Panel::new(4, 4, widgets),
        ..NAMED
    }
    .check_panel()
}

/// A level curve beside an input, with a level from each voice, passes with
/// no size of its own, and is refused with one.
#[test]
fn a_level_curve_stands_on_its_ports_row() {
    static FACE: FaceSpec = face(DRAW, &["level"]);
    assert_eq!(check(&FACE, 0, &VOICES), Ok(()));
    let error = check(&FACE, 3, &VOICES).unwrap_err();
    assert!(error.contains("on their ports' rows"), "{error}");
}

/// What it names must be there, and its level must come from each voice.
#[test]
fn a_level_curve_refuses_what_it_cannot_draw() {
    static NO_INPUT: FaceSpec = face(LevelCurveDraw { port: "gate", ..DRAW }, &["level"]);
    static NO_GAIN: FaceSpec = face(LevelCurveDraw { gain: "loud", ..DRAW }, &["level"]);
    static NO_TOP: FaceSpec = face(LevelCurveDraw { top: 0.0, ..DRAW }, &["level"]);
    static NOT_READ: FaceSpec = face(DRAW, &[]);
    static FACE: FaceSpec = face(DRAW, &["level"]);
    for (face, displays, words) in [
        (&NO_INPUT, &VOICES, "no such input"),
        (&NO_GAIN, &VOICES, "no such parameter"),
        (&NO_TOP, &VOICES, "a factor above 0"),
        (&NOT_READ, &VOICES, "must read it"),
        (&FACE, &ONE, "for each voice"),
    ] {
        let error = check(face, 0, displays).unwrap_err();
        assert!(error.contains(words), "{words}: {error}");
    }
}

/// Two level curves are the same drawing when all but their function agree.
#[test]
fn level_curves_compare_by_what_they_name() {
    let draw = |draw| FaceDraw::LevelCurve(draw);
    assert_eq!(draw(DRAW), draw(DRAW));
    assert_ne!(draw(DRAW), draw(LevelCurveDraw { top: 1.0, ..DRAW }));
}
