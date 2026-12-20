use super::*;
use crate::faces::tests::one;
use loom_modules::dynamics::DYNAMICS;

/// A Dynamics node with its defaults, and then `params` set.
fn node(params: &[(&str, f32)]) -> Node {
    let (controller, id) = one(&DYNAMICS);
    let mut node = controller.graph().node(id).unwrap().clone();
    for &(name, value) in params {
        let index = DYNAMICS.param_index(name).unwrap();
        node.params[index] = value;
    }
    node
}

/// The Dynamics' face.
fn face() -> &'static FaceSpec {
    DYNAMICS.panel.widgets.iter().find_map(|w| w.face_spec()).unwrap()
}

/// The curve runs across the whole axis, and the Threshold handle stands
/// on it at the threshold.
#[test]
fn the_curve_spans_the_axis_and_the_knee_handle_stands_on_it() {
    let node = node(&[("threshold", -30.0)]);
    let value = value(&DYNAMICS, face(), &node);
    let points = &value.curves[0].points;
    assert_eq!(points.len(), CURVE_POINTS);
    assert_eq!(points[0][0], 0.0);
    assert_eq!(points[CURVE_POINTS - 1][0], 1.0);
    let knee = value.handles[0];
    assert!((knee.x - 0.5).abs() < 1e-6, "-30 dB is halfway: {knee:?}");
    assert!(knee.shown);
}

/// With no reading, or a level under the axis, there is no dot; with one,
/// the dot stands at the level across and the level less the reduction up.
#[test]
fn the_dot_stands_where_the_input_lands() {
    let node = node(&[("make_up", 0.0)]);
    let face = face();
    assert_eq!(live(face, &node, None).dot, None);
    assert_eq!(live(face, &node, Some([-90.0, 0.0])).dot, None);
    let FaceDraw::Transfer(draw) = face.draws else {
        panic!("a transfer face");
    };
    let makeup = (draw.makeup)(&node.params);
    let [x, y] = live(face, &node, Some([-12.0, -6.0])).dot.expect("a dot");
    assert!((x - 0.8).abs() < 1e-6);
    assert!((y - place(-18.0 + makeup, draw.range_db)).abs() < 1e-6);
}

/// The live words say the input level and what is taken off, or that
/// nothing comes in.
#[test]
fn the_live_words_say_the_level_and_the_reduction() {
    let face = face();
    assert_eq!(live_words(face, None), "No input.");
    assert_eq!(live_words(face, Some([-12.0, 0.0])), "Input \u{2212}12 dB.");
    assert_eq!(
        live_words(face, Some([-12.0, -3.4])),
        "Input \u{2212}12 dB, reduced by 3 dB."
    );
}

/// The Ratio handle falls as Ratio rises with Manual make-up, and rises
/// with Auto make-up, where the curve pivots on 0 dB; Threshold's handle
/// is no level handle and never falls.
#[test]
fn the_ratio_handle_says_which_way_it_moves_now() {
    let manual = value(&DYNAMICS, face(), &node(&[("make_up", 0.0)]));
    assert_eq!(manual.falls, vec![false, true]);
    let auto = value(&DYNAMICS, face(), &node(&[("make_up", 1.0)]));
    assert_eq!(auto.falls, vec![false, false]);
}

/// With a cable into the sidechain the spoken line ends "Level from the
/// sidechain.", so a listener knows why the dot does not follow the input;
/// without one it does not say so.
#[test]
fn a_patched_sidechain_is_said() {
    use loom_modules::math;
    let mut app = crate::tests::app();
    let c = &mut app.session.controller;
    let dynamics = c.add_module(&DYNAMICS).unwrap();
    let source = c.add_module(&math::CONSTANT).unwrap();
    app.commit();
    let widget = DYNAMICS
        .panel
        .widgets
        .iter()
        .position(|w| w.face_spec().is_some())
        .unwrap();
    let line = |app: &crate::App| app.face_line(dynamics.0, widget).unwrap();
    assert!(!line(&app).contains(SIDECHAIN_WORDS), "{}", line(&app));
    app.session
        .controller
        .connect_ports(
            source,
            loom_core::output!(math::CONSTANT, "out"),
            dynamics,
            loom_core::input!(DYNAMICS, "sidechain"),
        )
        .unwrap();
    app.commit();
    assert!(line(&app).ends_with(SIDECHAIN_WORDS), "{}", line(&app));
}
