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
    let words = live_words(&logic::COMPARE, on(&logic::COMPARE), &now, &[]);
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
    let words = live_words(d, on(d), &now, &[]);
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
    let words = live_words(d, on(d), &now, &[]);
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
    let words = live_words(&logic::COMPARE, on(&logic::COMPARE), &now, &[]);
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
    let words = live_words(&logic::COMPARE, on(&logic::COMPARE), &now, &[None, Some(0.5), None]);
    assert_eq!(words[0], "A 0.30, Level 0.80, B plus Threshold 0.50.");
}

/// A Random with `params` set, and its face.
fn random(params: &[(&str, f32)]) -> (Node, &'static FaceSpec) {
    with(&kudelma_modules::rand::RANDOM, params)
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

/// The plot spans the handles' control range, wherever the handles stand,
/// with room past each end; a face with no handles fits its plot to its
/// lines.
#[test]
fn the_plot_spans_what_the_handles_reach() {
    let (node, face) = random(&[]);
    let [low, high] = range(face, &node).unwrap();
    assert!(low < -1.0 && low > -1.2 && high > 1.0 && high < 1.2, "{low} to {high}");
    let (moved, _) = random(&[("low", -0.7), ("high", 0.1)]);
    assert_eq!(range(face, &moved), Some([low, high]), "a drag never moves the scale");

    let (controller, id) = crate::faces::tests::one(&logic::COMPARE);
    let compare = logic::COMPARE.panel.widgets.iter().find_map(|w| w.face_spec()).unwrap();
    assert_eq!(range(compare, controller.graph().node(id).unwrap()), None);
}

/// Each bar stands on its own level, and the scale names what the handles
/// reach.
#[test]
fn each_bar_stands_on_its_level() {
    let (node, face) = random(&[("low", -1.0), ("high", 0.0)]);
    let shown = value(&kudelma_modules::rand::RANDOM, face, &node);
    let FacePicture::TimeTrace(picture) = &shown.picture else {
        panic!("a time trace");
    };
    let names: Vec<&str> = picture.scale.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["\u{2212}1", "1"]);
    assert!((shown.handles[0].y - picture.scale[0].1).abs() < 1e-5, "Low at -1");
    assert!((shown.handles[1].y - 0.5).abs() < 1e-5, "High at 0, the middle");
    assert!(shown.line.contains("Low \u{2212}1.00, high"), "{}", shown.line);
}

/// Two bars on one level stand apart, so each can be taken hold of.
#[test]
fn two_bars_on_one_level_stand_apart() {
    let (node, face) = random(&[("low", 0.5), ("high", 0.5)]);
    let shown = value(&kudelma_modules::rand::RANDOM, face, &node);
    let [low, high] = shown.handles.as_slice() else {
        panic!("two handles");
    };
    assert_eq!(low.y, high.y);
    assert!(high.x - low.x > 0.1);
}

/// A handle's track says where the knob is for each height up the plot: the
/// middle of the plot is the middle of the range, and each end of the track
/// is an end of the knob.
#[test]
fn a_track_follows_the_plot() {
    let (node, face) = random(&[]);
    let shown = value(&kudelma_modules::rand::RANDOM, face, &node);
    let track = &shown.tracks[0];
    assert_eq!((track[0], track[TRACK]), (0.0, 1.0));
    assert!((track[TRACK / 2] - 0.5).abs() < 1e-5);
    assert!(track.windows(2).all(|pair| pair[0] <= pair[1]));
}

/// A level an assignment moves is drawn beside the set one, and one that is
/// not moved is not drawn.
#[test]
fn a_moved_level_shows_only_while_it_differs() {
    let (node, face) = random(&[]);
    assert!(live_levels(face, &node, &node.params).is_empty());
    let mut live = node.params.clone();
    live[kudelma_modules::rand::RANDOM.param_index("high").unwrap()] = 0.0;
    let moved = live_levels(face, &node, &live);
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0][0], 1.0, "the second handle, High");
    assert!((moved[0][1] - 0.5).abs() < 1e-5);
}

/// The Slope Detector's plot runs both ways from the middle, its scale
/// names every hundredth, and its rows have their ports' names.
#[test]
fn the_slope_names_its_scale_and_its_rows() {
    let d = &env::SLOPE;
    let (node, face) = with(d, &[("threshold", 1.0)]);
    let [low, high] = range(face, &node).unwrap();
    assert!((low + high).abs() < 1e-5, "0 is in the middle");
    let shown = value(d, face, &node);
    let FacePicture::TimeTrace(picture) = &shown.picture else {
        panic!("a time trace");
    };
    let names: Vec<&str> = picture.scale.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["100", "1", "0.01"]);
    assert_eq!(shown.handles.len(), 1);
    assert!(
        (shown.handles[0].y - picture.scale[1].1).abs() < 1e-5,
        "the bar is at 1"
    );
    assert_eq!(picture.above.as_deref(), Some("In"));
    assert_eq!(picture.lanes, ["Rising", "Falling", "Still"]);
}

/// A drag anywhere up the Slope Detector's plot gives the threshold whose
/// line stands there, and below the middle the least.
#[test]
fn the_slopes_track_follows_its_scale() {
    let d = &env::SLOPE;
    let (node, face) = with(d, &[("threshold", 1.0)]);
    let shown = value(d, face, &node);
    let track = &shown.tracks[0];
    assert!(track[..=TRACK / 2].iter().all(|&knob| knob < 1e-4));
    assert_eq!(track[TRACK], 1.0);
    let at = shown.handles[0].y * TRACK as f32;
    let (step, part) = (at as usize, at.fract());
    let knob = track[step] + (track[step + 1] - track[step]) * part;
    assert!((knob - node.spec(0).unwrap().normalize(1.0)).abs() < 1e-3, "{knob}");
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
    assert!((shown.handles[0].y - 0.5).abs() < 1e-5, "\u{2212}30 dB is the middle");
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
    let words = live_words(d, on(d), &[read(1.0), read(0.1), read(1.0)], &[]);
    assert_eq!(
        words,
        [
            "In peak 0.0 dB, Out minus 20.0 dB.",
            "Gate high, rose 2 times in the last 2 seconds."
        ]
    );
    let words = live_words(d, on(d), &[read(0.0), read(0.0), read(0.0)], &[]);
    assert_eq!(words[0], "In peak silent, Out silent.");
}

/// The words of a face with a row above and named lanes say where each is.
#[test]
fn the_slope_says_what_each_row_shows() {
    let words = lines_words(&env::SLOPE, draw(&env::SLOPE).lines);
    assert_eq!(
        words,
        [
            "Slope over the last 2 seconds.",
            "In above it.",
            "Rising, Falling and Still under it."
        ]
    );
}
