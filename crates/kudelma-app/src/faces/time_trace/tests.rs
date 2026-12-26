use super::*;
use kudelma_modules::{level, logic};

/// The face's draw of a module's first time trace.
fn draw(d: &ModuleDescriptor) -> kudelma_core::TraceDraw {
    d.panel
        .widgets
        .iter()
        .find_map(|w| w.face_spec().and_then(|face| face.time_trace()))
        .expect("the module has a time trace")
}

/// Compare's words name A and the level, B plus Threshold, on the plot, and its gate under them.
#[test]
fn compare_names_its_inputs_and_its_gate() {
    let words = lines_words(&logic::COMPARE, draw(&logic::COMPARE).lines);
    assert_eq!(words, ["A and Level over the last 2 seconds.", "Gate under them."]);
}

/// Slew has no lane, so its words are one sentence.
#[test]
fn slew_names_its_input_and_output() {
    let words = lines_words(&level::SLEW, draw(&level::SLEW).lines);
    assert_eq!(words, ["In and Out over the last 2 seconds."]);
}

/// No lines say nothing, and a port not found reads by its name.
#[test]
fn no_lines_say_nothing_and_a_lost_port_reads_by_name() {
    assert!(lines_words(&logic::COMPARE, &[]).is_empty());
    let lost = [TraceLine::output("ghost")];
    assert_eq!(lines_words(&logic::COMPARE, &lost), ["ghost over the last 2 seconds."]);
}

/// Compare says A and B now, then whether its gate is high and how many
/// times it rose in the window.
#[test]
fn compare_says_its_values_and_its_gate() {
    let now = [
        LineNow {
            value: Some(0.5),
            peak: Some(0.5),
            rises: 0,
        },
        LineNow {
            value: Some(-0.25),
            peak: Some(0.25),
            rises: 0,
        },
        LineNow {
            value: Some(1.0),
            peak: Some(1.0),
            rises: 3,
        },
    ];
    let words = live_words(&logic::COMPARE, draw(&logic::COMPARE).lines, &now, &[]);
    assert_eq!(
        words,
        [
            "A 0.50, Level minus 0.25.",
            "Gate high, rose 3 times in the last 2 seconds."
        ]
    );
}

/// An audio line says its peak in the window, not a value that changes on
/// every sample; a line with no reading yet says nothing.
#[test]
fn audio_says_its_peak_and_an_empty_line_says_nothing() {
    let d = &kudelma_modules::math::MUL;
    let now = [
        LineNow {
            value: Some(-0.1),
            peak: Some(0.85),
            rises: 0,
        },
        LineNow::default(),
        LineNow {
            value: Some(0.2),
            peak: Some(0.34),
            rises: 0,
        },
    ];
    let words = live_words(d, draw(d).lines, &now, &[]);
    assert_eq!(words, ["A peak 0.85, Out peak 0.34."]);
}

/// A gate that rose once says "once".
#[test]
fn one_rise_says_once() {
    let d = &kudelma_modules::rand::SAMPLE_HOLD;
    let now = [
        LineNow::default(),
        LineNow::default(),
        LineNow {
            value: Some(0.0),
            peak: Some(1.0),
            rises: 1,
        },
    ];
    let words = live_words(d, draw(d).lines, &now, &[]);
    assert_eq!(words, ["Trigger low, rose once in the last 2 seconds."]);
}

/// A gate that never rose says so plainly, not "rose 0 times".
#[test]
fn no_rise_says_it_did_not_rise() {
    let now = [
        LineNow::default(),
        LineNow::default(),
        LineNow {
            value: Some(0.0),
            peak: Some(0.0),
            rises: 0,
        },
    ];
    let words = live_words(&logic::COMPARE, draw(&logic::COMPARE).lines, &now, &[]);
    assert_eq!(words, ["Gate low, did not rise in the last 2 seconds."]);
}

/// With a cable in B, Compare's level also says what Threshold adds to
/// B, so a listener hears both parts of the level.
#[test]
fn compares_level_says_what_threshold_adds_to_a_cable() {
    let now = [
        LineNow {
            value: Some(0.3),
            peak: Some(0.3),
            rises: 0,
        },
        LineNow {
            value: Some(0.8),
            peak: Some(0.8),
            rises: 0,
        },
        LineNow {
            value: Some(0.0),
            peak: Some(0.0),
            rises: 0,
        },
    ];
    let words = live_words(
        &logic::COMPARE,
        draw(&logic::COMPARE).lines,
        &now,
        &[None, Some(0.5), None],
    );
    assert_eq!(words[0], "A 0.30, Level 0.80, B plus Threshold 0.50.");
}

/// Compare with `params` set.
fn compare(params: &[(&str, f32)]) -> Node {
    let (controller, id) = crate::faces::tests::one(&logic::COMPARE);
    let mut node = controller.graph().node(id).unwrap().clone();
    for &(name, value) in params {
        node.params[logic::COMPARE.param_index(name).unwrap()] = value;
    }
    node
}

/// Compare's face for `node` with these inputs patched, on an axis that goes
/// `side` to each side of 0.
fn face_of(node: &Node, patched: &[bool], side: f32) -> FaceValue {
    let (_, face) = logic::COMPARE.face().unwrap();
    let cable = |port: Port<'_>| {
        let inputs = logic::COMPARE.inputs.iter().zip(patched);
        inputs
            .into_iter()
            .any(|(input, &patched)| patched && port == Port::In(input.name))
    };
    value(&logic::COMPARE, face, node, &cable, Some(side))
}

/// The value that handle `index` stands on, on an axis of `side`.
fn stands_on(value: &FaceValue, index: usize, side: f32) -> f32 {
    value.handles[index].y * 2.0 * side - side
}

const THRESHOLD: usize = 0;
const WIDTH: usize = 1;
const HYSTERESIS: usize = 2;

/// Threshold's handle is on the level, Width's on the window's upper edge, and
/// Hysteresis's on the hold zone's outer edge, in each mode and on two axes.
/// (module-faces.md, Handles on a time trace).
#[test]
fn compares_handles_stand_on_its_level_and_its_bands() {
    // The modes by their place, and how far from the level the zone ends.
    let edges = [-0.1, 0.1, 0.1, 0.3, -0.1, 0.1];
    for (mode, edge) in edges.into_iter().enumerate() {
        for side in [1.0, 2.0] {
            let node = compare(&[
                ("mode", mode as f32),
                ("threshold", 0.25),
                ("width", 0.2),
                ("hysteresis", 0.1),
            ]);
            let shown = face_of(&node, &[true, false], side);
            assert!((stands_on(&shown, THRESHOLD, side) - 0.25).abs() < 1e-5, "mode {mode}");
            assert!((stands_on(&shown, WIDTH, side) - 0.45).abs() < 1e-5, "mode {mode}");
            assert!(
                (stands_on(&shown, HYSTERESIS, side) - (0.25 + edge)).abs() < 1e-5,
                "mode {mode}"
            );
            assert_eq!(shown.falls, [false, false, edge < 0.0], "mode {mode}");
        }
    }
}

/// Width's handle shows in Window alone, as its knob does; the others show in
/// every mode.
#[test]
fn width_has_a_handle_in_window_only() {
    const WINDOW: usize = 3;
    for mode in 0..6 {
        let shown = face_of(&compare(&[("mode", mode as f32)]), &[false, false], 1.0);
        let shows: Vec<bool> = shown.handles.iter().map(|handle| handle.shown).collect();
        assert_eq!(shows, [true, mode == WINDOW, true], "mode {mode}");
    }
}

/// A cable in B moves the level by itself, so no handle shows; one in A
/// changes nothing.
#[test]
fn a_cable_in_b_takes_the_handles_away() {
    let node = compare(&[("mode", 3.0)]);
    assert!(face_of(&node, &[true, true], 1.0).handles.iter().all(|h| !h.shown));
    assert!(face_of(&node, &[true, false], 1.0).handles.iter().all(|h| h.shown));
}

/// A cable in B is a new picture, so a kept one never leaves its handles
/// there.
#[test]
fn a_cable_in_b_gives_a_new_key() {
    let node = compare(&[]);
    let key =
        |cable: bool| crate::faces::value_key(&logic::COMPARE, &node, 48_000.0, &|port| cable && port == Port::In("b"));
    assert_ne!(key(true), key(false));
}

/// The row under the picture says each handle's value in its knob's words, and
/// with a cable in B, that Threshold is added to it.
#[test]
fn the_row_says_what_threshold_is_added_to() {
    let node = compare(&[("threshold", 0.5)]);
    let row = |patched: &[bool]| face_of(&node, patched, 1.0).readouts[THRESHOLD].clone();
    let (name, alone) = row(&[true, false]);
    assert_eq!(name, "Threshold");
    assert_eq!(alone, "+0.50");
    assert!(!alone.contains("over"));
    assert_eq!(row(&[true, true]).1, "+0.50 over B");
}

/// The values at the plot's ends that a drag moves between are the axis's
/// own: the level at its foot and its top is minus and plus the side.
#[test]
fn a_drag_runs_over_the_whole_axis() {
    let node = compare(&[("threshold", 0.5), ("hysteresis", 0.1)]);
    let d = &logic::COMPARE;
    let shown = face_of(&node, &[false, false], 2.0);
    let value_at = |name: &str, position: f32| {
        let spec = node.control_spec(d.param_index(name).unwrap()).unwrap();
        spec.min + position * (spec.max - spec.min)
    };
    let [foot, top] = shown.travel[THRESHOLD].unwrap().map(|p| value_at("threshold", p));
    assert!((foot + 2.0).abs() < 1e-4 && (top - 2.0).abs() < 1e-4, "{foot} to {top}");
    // Hysteresis falls: 0.1 at a level of 0.4, so -1.5 at the top and 2.5 at
    // the foot, the other way round.
    let [top, foot] = shown.travel[HYSTERESIS].unwrap().map(|p| value_at("hysteresis", p));
    assert!((foot - 2.5).abs() < 1e-4 && (top + 1.5).abs() < 1e-4, "{top} to {foot}");
}

/// Before a trace has come, the axis is the least step that holds the set
/// level and its bands.
#[test]
fn the_first_axis_holds_the_set_levels() {
    let draw = draw(&logic::COMPARE);
    assert_eq!(first_side(&draw, &compare(&[])), 1.0);
    assert_eq!(
        first_side(&draw, &compare(&[("threshold", -1.0), ("hysteresis", 0.5)])),
        2.0
    );
}
