//! The registry's checks of a taps face: what it takes, and each bad taps
//! face it refuses (module-faces.md, The taps face).

use super::*;

/// A taps face's time for the registry tests: one second, never held.
fn one_second(_: &[f32], _: crate::Tempo, _: f64) -> (f64, bool) {
    (1.0, false)
}

/// A taps face's picture for the registry tests: nothing.
fn no_stems(_: &[f32], _: crate::Tempo, _: f64) -> crate::TapsPicture {
    crate::TapsPicture::default()
}

/// A taps face's line for the registry tests.
fn no_words(_: &PanelRead<'_>) -> String {
    String::new()
}

/// The parameters of a module with a taps face: a time, a choice of note,
/// and a level.
static TAPS_PARAMS: [ParamSpec; 3] = [
    param("time", 0.001, 2.0, 0.5, "s"),
    param("note", 0.0, 1.0, 0.0, "").integer().choices(&["1/4", "1/8"]),
    param("feedback", 0.0, 100.0, 50.0, "%"),
];

/// The display a taps face reads: the time the module uses now.
static TIME_NOW: [DisplaySpec; 1] = [DisplaySpec {
    name: "time_now",
    label: "Time now",
    description: "The time read now.",
    kind: DisplayKind::Level,
    range: DisplayRange::UNIT,
    text: None,
}];

/// A taps face that says a time, a note, and a level.
static TAPS: FaceSpec = FaceSpec {
    kind: FaceKind::Taps,
    handles: &[],
    shows: &["time", "note", "feedback"],
    reads: &["time_now"],
    mode: None,
    draws: FaceDraw::Taps {
        time: one_second,
        stems: no_stems,
        line: no_words,
        axis: [0.001, 10.0],
        follows_tempo: false,
        beats: false,
        signed: false,
        direct: None,
        sweep: None,
    },
};

/// A taps face says its values with no handle on any of them, and each
/// keeps its knob or its list (module-faces.md, The taps face).
#[test]
fn a_taps_face_says_its_values_and_has_no_handle() {
    static PANEL: [Widget; 4] = [
        Widget::face(0, 0, 9, 5, &TAPS),
        Widget::knob(0, 5, "time"),
        Widget::select(3, 5, "note"),
        Widget::knob(0, 8, "feedback"),
    ];
    let module = ModuleDescriptor {
        params: &TAPS_PARAMS,
        displays: &TIME_NOW,
        panel: Panel::new(9, 11, &PANEL),
        ..NAMED
    };
    assert!(module.check_panel().is_ok(), "{:?}", module.check_panel());
    assert_eq!(FaceKind::Taps.words(), "taps");
}

/// The registry refuses each kind of bad taps face, with a message that
/// names it (module-faces.md, The registry checks it).
#[test]
fn the_registry_refuses_each_bad_taps_face() {
    let refused = |face: &'static FaceSpec, displays: &'static [DisplaySpec], expected: &str| {
        // One panel per face: the widgets borrow it for 'static.
        let widgets: &'static [Widget] = Box::leak(Box::new([
            Widget::face(0, 0, 9, 5, face),
            Widget::knob(0, 5, "time"),
            Widget::select(3, 5, "note"),
            Widget::knob(0, 8, "feedback"),
        ]));
        let module = ModuleDescriptor {
            params: &TAPS_PARAMS,
            displays,
            panel: Panel::new(9, 11, widgets),
            ..NAMED
        };
        let error = module.check_panel().unwrap_err();
        assert!(error.contains("panel widget `face` (taps)"), "{error}");
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    };
    // An axis with its ends swapped, one at zero, and one not finite.
    for axis in [[10.0, 0.001], [0.0, 10.0], [0.001, f32::INFINITY]] {
        let face: &'static FaceSpec = Box::leak(Box::new(FaceSpec {
            draws: FaceDraw::Taps {
                time: one_second,
                stems: no_stems,
                line: no_words,
                axis,
                follows_tempo: false,
                beats: false,
                signed: false,
                direct: None,
                sweep: None,
            },
            ..TAPS
        }));
        refused(face, &TIME_NOW, "two positive ends");
    }
    // Beat ticks on a face that does not follow the tempo.
    static STILL_TICKS: FaceSpec = FaceSpec {
        draws: FaceDraw::Taps {
            time: one_second,
            stems: no_stems,
            line: no_words,
            axis: [0.001, 10.0],
            follows_tempo: false,
            beats: true,
            signed: false,
            direct: None,
            sweep: None,
        },
        ..TAPS
    };
    refused(&STILL_TICKS, &TIME_NOW, "does not follow the tempo");
    // No `time_now` read.
    static NO_READ: FaceSpec = FaceSpec { reads: &[], ..TAPS };
    refused(&NO_READ, &TIME_NOW, "reads `time_now`");
    // A handle.
    static HANDLED: FaceSpec = FaceSpec {
        handles: &[Handle::along("time")],
        shows: &["note", "feedback"],
        ..TAPS
    };
    refused(&HANDLED, &TIME_NOW, "a taps face has no handles");
}
