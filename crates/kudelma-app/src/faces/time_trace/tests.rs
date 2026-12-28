use super::*;
use kudelma_modules::{env, level, logic};

/// The face's draw of a module's first time trace.
fn draw(d: &ModuleDescriptor) -> kudelma_core::TraceDraw {
    d.panel
        .widgets
        .iter()
        .find_map(|w| w.face_spec().and_then(|face| face.time_trace()))
        .expect("the module has a time trace")
}

/// The lines and the scale of a module's first time trace.
fn on(d: &ModuleDescriptor) -> (&'static [TraceLine], TraceScale) {
    let draw = draw(d);
    (draw.lines, draw.scale)
}

/// Compare's words name A and the level, B plus Threshold, on the plot, and its gate under them.
#[test]
fn compare_names_its_inputs_and_its_gate() {
    let words = lines_words(&logic::COMPARE, draw(&logic::COMPARE).lines, &[]);
    assert_eq!(words, ["A and Level over the last 2 seconds.", "Gate under them."]);
}

/// Slew has no lane, so its words are one sentence.
#[test]
fn slew_names_its_input_and_output() {
    let words = lines_words(&level::SLEW, draw(&level::SLEW).lines, &[]);
    assert_eq!(words, ["In and Out over the last 2 seconds."]);
}

/// No lines say nothing, and a port not found reads by its name.
#[test]
fn no_lines_say_nothing_and_a_lost_port_reads_by_name() {
    assert!(lines_words(&logic::COMPARE, &[], &[]).is_empty());
    let lost = [TraceLine::output("ghost")];
    assert_eq!(
        lines_words(&logic::COMPARE, &lost, &[]),
        ["ghost over the last 2 seconds."]
    );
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
    let words = live_words(&logic::COMPARE, on(&logic::COMPARE), &now, &[], &[]);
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
    let words = live_words(d, on(d), &now, &[], &[]);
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
    let words = live_words(d, on(d), &now, &[], &[]);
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
    let words = live_words(&logic::COMPARE, on(&logic::COMPARE), &now, &[], &[]);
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
        on(&logic::COMPARE),
        &now,
        &[None, Some(0.5), None],
        &[],
    );
    assert_eq!(words[0], "A 0.30, Level 0.80, B plus Threshold 0.50.");
}

/// Memory's lanes have the names of its jacks, which its mode picks, and it
/// speaks of no plot (module-faces.md, Gates alone).
#[test]
fn the_lanes_of_memory_have_the_jacks_names() {
    let d = &logic::MEMORY;
    for (mode, names) in [
        (0.0, ["Set", "Reset", "Out"]),
        (1.0, ["Toggle", "Reset", "Out"]),
        (2.0, ["Data", "Clock", "Out"]),
    ] {
        let lines = draw(d).lines;
        assert_eq!(
            lines.iter().map(|l| port_label(d, l.from, &[mode])).collect::<Vec<_>>(),
            names
        );
        let [a, b, out] = names;
        assert_eq!(
            lines_words(d, lines, &[mode]),
            [format!("{a}, {b} and {out} over the last 2 seconds.")]
        );
        let high = LineNow {
            value: Some(1.0),
            peak: Some(1.0),
            rises: 1,
        };
        let said = live_words(d, on(d), &[high; 3], &[], &[mode]);
        assert_eq!(said[0], format!("{a} high, rose once in the last 2 seconds."));
    }
}

/// Each lane's name ends just left of its lane, level with it. With motion reduced the lanes leave a row for the
/// snapshot's age, and the names go with them (module-faces.md, Gates
/// alone).
#[test]
fn a_gates_name_stands_beside_its_lane() {
    use kudelma_ui_core::Point;
    for (motion, aged) in [(kudelma_ui::Motion::Allow, false), (kudelma_ui::Motion::Reduce, true)] {
        let app = crate::surface::app_tests::app_of(
            r#"Patch(version: 1, name: "Gates", modules: [
                PatchModule(id: 1, kind: "core.logic.memory@1", position: Some((0.0, 0.0))),
            ])"#,
        );
        let id = 1;
        let mut ui = crate::ui_test::Ui::with_app_and_motion(app, motion);
        ui.centre_on(id);
        let _ = ui.redraw();
        let area = {
            let tile = ui.app().session.scene.module(id).expect("the tile");
            let face = tile.panel.widgets.iter().position(|w| w.face().is_some()).unwrap();
            let rect = tile.widget_bounds(face).unwrap();
            kudelma_canvas::trace_draw_area(rect, &tile.panel.widgets[face].kind, aged)
        };
        let canvas = ui.canvas();
        let painted = ui.view_text(crate::canvas::View::Canvas, &[]).expect("the canvas");
        for (lane, name) in ["Set", "Reset", "Out"].into_iter().enumerate() {
            let middle = area.y + (lane as f32 + 0.5) * area.height / 3.0;
            let place = canvas.to_window(Point::new(area.x, middle));
            let beside = painted.iter().any(|painted| {
                matches!(painted, kudelma_ui::paint::testing::Painted::Text { text, run }
                    if text == name && (1.0..12.0).contains(&(place.x - run.anchor.x)) && (run.anchor.y - place.y).abs() < 0.5)
            });
            assert!(beside, "{name} at {place:?}, aged {aged}");
        }
    }
}

/// A Random with `params` set, and its face.
fn random(params: &[(&str, f32)]) -> (Node, &'static FaceSpec) {
    with(&kudelma_modules::rand::RANDOM, params)
}

/// What a time trace face draws.
fn trace_of(face: &FaceSpec) -> TraceDraw {
    face.time_trace().expect("a time trace")
}

/// One `d` with `params` set, and its face.
fn with(d: &'static ModuleDescriptor, params: &[(&str, f32)]) -> (Node, &'static FaceSpec) {
    let (controller, id) = crate::faces::tests::one(d);
    let mut node = controller.graph().node(id).unwrap().clone();
    for &(name, value) in params {
        node.params[d.param_index(name).unwrap()] = value;
    }
    (node, d.panel.widgets.iter().find_map(|w| w.face_spec()).unwrap())
}

/// The plot spans the levels' control range, wherever the levels stand,
/// with room past each end; a face with no levels fits its plot to its
/// lines.
#[test]
fn the_plot_spans_what_the_levels_can_be() {
    let (node, face) = random(&[]);
    let [low, high] = range(&trace_of(face), &node).unwrap();
    assert!(low < -1.0 && low > -1.2 && high > 1.0 && high < 1.2, "{low} to {high}");
    let (moved, _) = random(&[("low", -0.7), ("high", 0.1)]);
    assert_eq!(
        range(&trace_of(face), &moved),
        Some([low, high]),
        "a moved level keeps the scale"
    );

    let (controller, id) = crate::faces::tests::one(&logic::COMPARE);
    let compare = logic::COMPARE.panel.widgets.iter().find_map(|w| w.face_spec()).unwrap();
    assert_eq!(range(&trace_of(compare), controller.graph().node(id).unwrap()), None);
}

/// The scale names what the levels can be, and the picture has no handles.
#[test]
fn the_scale_names_what_the_levels_can_be() {
    let (node, face) = random(&[("low", -1.0), ("high", 0.0)]);
    let shown = value(&kudelma_modules::rand::RANDOM, face, &node);
    let FacePicture::TimeTrace(picture) = &shown.picture else {
        panic!("a time trace");
    };
    let names: Vec<&str> = picture.scale.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["\u{2212}1", "1"]);
    assert!(shown.handles.is_empty());
}

/// A level an assignment moves is drawn beside the set one, and one that is
/// not moved is not drawn.
#[test]
fn a_moved_level_shows_only_while_it_differs() {
    let (node, face) = random(&[]);
    assert!(live_levels(&trace_of(face), &node, &node.params).is_empty());
    let mut live = node.params.clone();
    live[kudelma_modules::rand::RANDOM.param_index("high").unwrap()] = 0.0;
    let moved = live_levels(&trace_of(face), &node, &live);
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0][0], 1.0, "the second level, High");
    assert!((moved[0][1] - 0.5).abs() < 1e-5);
}

/// The Slope Detector counts falling against the same threshold as rising, so
/// a moved Threshold draws two lines, the same distance from the middle.
#[test]
fn a_moved_slope_threshold_shows_on_both_sides() {
    let d = &env::SLOPE;
    let (node, face) = with(d, &[("threshold", 1.0)]);
    assert!(live_levels(&trace_of(face), &node, &node.params).is_empty());
    let mut live = node.params.clone();
    live[d.param_index("threshold").unwrap()] = 10.0;
    let moved = live_levels(&trace_of(face), &node, &live);
    let heights: Vec<f32> = moved.iter().map(|&[_, height]| height).collect();
    assert_eq!(heights.len(), 2);
    assert!(heights[0] > 0.5 && heights[1] < 0.5, "one each side: {heights:?}");
    assert!((heights[0] + heights[1] - 1.0).abs() < 1e-5, "mirrored: {heights:?}");
}

/// The Slope Detector's plot runs both ways from the middle, its scale
/// names every hundredth, and its rows have their ports' names.
#[test]
fn the_slope_names_its_scale_and_its_rows() {
    let d = &env::SLOPE;
    let (node, face) = with(d, &[("threshold", 1.0)]);
    let [low, high] = range(&trace_of(face), &node).unwrap();
    assert!((low + high).abs() < 1e-5, "0 is in the middle");
    let shown = value(d, face, &node);
    let FacePicture::TimeTrace(picture) = &shown.picture else {
        panic!("a time trace");
    };
    let names: Vec<&str> = picture.scale.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["100", "1", "0.01"]);
    assert_eq!(picture.above.as_deref(), Some("In"));
    assert_eq!(picture.lanes, ["Rising", "Falling", "Still"]);
}

/// The Envelope Follower's plot is Threshold's own range in dB, and its one
/// lane needs no name.
#[test]
fn the_followers_plot_is_in_db() {
    let d = &env::ENVELOPE_FOLLOWER;
    let (node, face) = with(d, &[]);
    let shown = value(d, face, &node);
    let FacePicture::TimeTrace(picture) = &shown.picture else {
        panic!("a time trace");
    };
    let names: Vec<&str> = picture.scale.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["\u{2212}60", "0"]);
    assert!(picture.above.is_none() && picture.lanes.is_empty());
}

/// On a dB scale each reading is in dB, and nothing heard is "silent".
#[test]
fn the_follower_says_its_levels_in_db() {
    let d = &env::ENVELOPE_FOLLOWER;
    let read = |value: f32| LineNow {
        value: Some(value),
        peak: Some(value),
        rises: 2,
    };
    let words = live_words(d, on(d), &[read(1.0), read(0.1), read(1.0)], &[], &[]);
    assert_eq!(
        words,
        [
            "In peak 0.0 dB, Out minus 20.0 dB.",
            "Gate high, rose 2 times in the last 2 seconds."
        ]
    );
    let words = live_words(d, on(d), &[read(0.0), read(0.0), read(0.0)], &[], &[]);
    assert_eq!(words[0], "In peak silent, Out silent.");
}

/// The words of a face with a row above and named lanes say where each is.
#[test]
fn the_slope_says_what_each_row_shows() {
    let words = lines_words(&env::SLOPE, draw(&env::SLOPE).lines, &[]);
    assert_eq!(
        words,
        [
            "Slope over the last 2 seconds.",
            "In above it.",
            "Rising, Falling and Still under it."
        ]
    );
}

/// Clock to Phase names its phase and the clocks under it.
#[test]
fn clock_to_phase_names_its_phase_and_its_clocks() {
    let d = &kudelma_modules::phase::FROM_CLOCK;
    let words = lines_words(d, draw(d).lines, &[]);
    assert_eq!(words, ["Phase over the last 2 seconds.", "Clock under it."]);
}

/// Clock to Phase says the gap it measured, first of what it reads.
#[test]
fn clock_to_phase_says_its_gap() {
    use kudelma_canvas::time_trace::Gap;
    let (controller, id) = crate::faces::tests::one(&kudelma_modules::phase::FROM_CLOCK);
    let mut app = crate::tests::app();
    let node = controller.graph().node(id).unwrap();
    let mut said = |gap| {
        app.session.values.set_gap_live(id.0, 0, gap);
        app.trace_live_words(id.0, 0, node)[0].clone()
    };
    assert_eq!(said(Gap::Stopped), "Stopped.");
    assert_eq!(said(Gap::Measuring), "Measuring.");
    assert_eq!(said(gap(0.5)), "Gap 500 ms.");
    assert_eq!(said(gap(0.020_83)), "Gap 20.8 ms.");
    assert_eq!((gap(0.0), gap(-1.0)), (Gap::Stopped, Gap::Measuring));
}

/// A slope that is small but over the least told from 0 is said with its
/// sign and its size, and one under it is 0, as it is drawn.
#[test]
fn a_small_slope_is_not_said_as_nothing() {
    let scale = draw(&env::SLOPE).scale;
    for (value, said) in [
        (0.002, "0.0020"),
        (-0.002, "minus 0.0020"),
        (-0.075, "minus 0.075"),
        (1.5, "1.50"),
        (120.0, "120.00"),
        (0.0004, "0.00"),
        (0.0, "0.00"),
    ] {
        assert_eq!(reading(value, scale), said);
    }
    assert_eq!(reading(0.002, TraceScale::Even), "0.00");
}
