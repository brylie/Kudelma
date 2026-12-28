use super::*;
use kudelma_modules::chaos::ATTRACTOR;

/// What Attractor's face draws.
fn draw() -> StateDraw {
    ATTRACTOR
        .face()
        .and_then(|(_, face)| face.state_space())
        .expect("a state space face")
}

/// Attractor's parameters at their defaults, on Hénon or Lorenz.
fn params(henon: bool) -> Vec<f32> {
    let mut values: Vec<f32> = ATTRACTOR.params.iter().map(|p| p.default).collect();
    let system = ATTRACTOR.param_index("system").expect("System");
    values[system] = f32::from(u8::from(henon));
    values
}

/// The live words are the wing and both coordinates, read back from the
/// trace's newest point; Hénon's name its own outputs.
#[test]
fn the_words_say_the_wing_and_the_point() {
    let trace = Trace {
        points: vec![[0.9, 0.9], [0.3, 0.53]],
        ..Trace::default()
    };
    let words = live_words(&ATTRACTOR, &draw(), &params(false), Some(&trace));
    assert_eq!(words, ["Left wing.", "X minus 0.40, Z 0.53."]);
    let words = live_words(&ATTRACTOR, &draw(), &params(true), Some(&trace));
    assert_eq!(words, ["Left half.", "X minus 0.40, Y 0.53."]);
}

/// Chaos Steps' words name its setting; its two values run from 0 to 1,
/// with no name for a place; and its handle is a bar on the hump's top.
#[test]
fn the_staircase_says_its_values_and_places_its_bar() {
    use kudelma_modules::chaos::ITERATED_MAP;
    let mut parts = kudelma_core::create_engine(kudelma_modules::registry(), kudelma_core::EngineConfig::default());
    let id = parts.controller.add_module(&ITERATED_MAP).expect("the module");
    let node = parts.controller.graph().node(id).expect("the module");
    let (_, face) = ITERATED_MAP.face().expect("a face");
    let draw = face.state_space().expect("a state space face");
    let value = value(&ITERATED_MAP, face, &draw, node, 0);
    assert_eq!(value.line, "Chaos Steps state space. Chaos 100%.");
    let bar = value.handles[0];
    assert!((bar.x - 0.5).abs() < 1e-6 && (bar.y - 1.0).abs() < 1e-6 && bar.shown);
    let FacePicture::StateSpace(picture) = &value.picture else {
        panic!("a state space's picture");
    };
    assert_eq!(picture.bars, [true]);
    let trace = Trace {
        points: vec![[0.36, 0.28]],
        ..Trace::default()
    };
    let words = live_words(&ITERATED_MAP, &draw, &node.params, Some(&trace));
    assert_eq!(words, ["Previous 0.36, Out 0.64."]);
}

/// Before the module has run, there is no point to name.
#[test]
fn no_trace_says_nothing() {
    assert!(live_words(&ATTRACTOR, &draw(), &params(false), None).is_empty());
}

/// While an assignment moves Chaos, the hump at the value played is there to
/// draw dashed, and the solid one and the bar stay at the knob; with nothing
/// moved there is none (module-faces.md, The shape form).
#[test]
fn a_moved_chaos_gives_the_hump_it_plays() {
    use crate::Message;
    use kudelma_modules::{chaos::ITERATED_MAP, math::CONSTANT};
    let mut app = crate::tests::app();
    let source = app.session.controller.add_module(&CONSTANT).expect("a source");
    let controller = &mut app.session.controller;
    let constant = CONSTANT.param_index("value").expect("Value");
    controller.set_param(source, constant, 1.0).expect("a value");
    let id = controller.add_module(&ITERATED_MAP).expect("the module");
    let chaos = ITERATED_MAP.param_index("chaos").expect("Chaos");
    controller.set_param(id, chaos, 0.2).expect("a value");
    let (widget, _) = ITERATED_MAP.face().expect("a face");
    let picture = |app: &crate::App| {
        let face = app
            .session
            .values
            .get(id.0, widget)
            .and_then(|value| value.face.clone());
        match face.map(|face| (face.picture, face.handles)) {
            Some((FacePicture::StateSpace(picture), handles)) => (picture, handles),
            other => panic!("a state space: {other:?}"),
        }
    };
    let _ = app.send(Message::Modulation(crate::modulation::Message::Assign {
        source: kudelma_core::OutputRef {
            module: source,
            port: 0,
        },
        module: id.0,
        index: chaos,
    }));
    let (still, bar) = picture(&app);
    assert!(still.live.is_empty(), "nothing played yet");
    app.process(64);
    let _ = app.send(Message::LiveFrame);
    let (moved, still_bar) = picture(&app);
    let top = |points: &[[f32; 2]]| points.iter().map(|p| p[1]).fold(0.0f32, f32::max);
    let set = top(&moved.runs[1].points);
    assert!(top(&moved.live) > set + 0.01, "the played hump is higher than {set}");
    assert_eq!((moved.runs, still_bar), (still.runs, bar), "the set one stays");
}

/// Pendulum's words are where its tip is, whose place has no name.
#[test]
fn a_pendulums_words_are_its_tip() {
    use kudelma_modules::phys::PENDULUM;
    let (_, face) = PENDULUM.face().expect("a face");
    let draw = face.state_space().expect("a state space face");
    let trace = Trace {
        points: vec![[0.75, -0.5]],
        ..Trace::default()
    };
    assert_eq!(
        live_words(&PENDULUM, &draw, &[], Some(&trace)),
        ["X 0.50, Y minus 0.50."]
    );
}

/// Drifting Cells' points become its cells and its probe: the shape is on the
/// trace, the point is the last one, and its words are X and Y.
#[test]
fn a_fields_points_become_its_cells_and_its_probe() {
    use kudelma_modules::field::VORONOI;
    let (_, face) = VORONOI.face().expect("a face");
    let draw = face.state_space().expect("a state space face");
    let params: Vec<f32> = VORONOI.params.iter().map(|p| p.default).collect();
    let mut trace = Trace {
        points: vec![[-0.5, 0.0], [0.5, 0.0], [0.4, -0.2]],
        ..Trace::default()
    };
    place_live(&draw, &params, &mut trace);
    assert_eq!(trace.points.len(), 1);
    let count = |look| trace.runs.iter().filter(|run| run.look == look).count();
    assert!(count(ShapeLook::Edge) >= 2 && count(ShapeLook::Lit) >= 1);
    assert_eq!([count(ShapeLook::Shift), count(ShapeLook::Reach)], [1, 1]);
    let inside = |v: &f32| (0.0..=1.0).contains(v);
    assert!(trace.runs.iter().flat_map(|run| &run.points).flatten().all(inside));
    assert_eq!(signal(&VORONOI, &draw.view_at(&params)), SignalRole::Modulation);
    let words = live_words(&VORONOI, &draw, &params, Some(&trace));
    assert_eq!(words, ["X 0.40, Y minus 0.20."]);
}

/// The fractal's words name the point the orbit starts from, not where the
/// orbit is, and say whether it is in the set.
#[test]
fn a_fractals_words_name_the_point_and_its_side() {
    use kudelma_modules::pattern::ESCAPE_TIME;
    let (_, face) = ESCAPE_TIME.face().expect("a face");
    let draw = face.state_space().expect("a state space face");
    let params: Vec<f32> = ESCAPE_TIME.params.iter().map(|p| p.default).collect();
    let mut trace = Trace {
        points: vec![[0.0, 0.0], [0.25, 0.0], [0.5, 0.5]],
        ..Trace::default()
    };
    place_live(&draw, &params, &mut trace);
    assert_eq!(trace.points, [[0.75, 0.5]]);
    let words = live_words(&ESCAPE_TIME, &draw, &params, Some(&trace));
    assert_eq!(words, ["Inside the set, Count 1.", "X 0.00, Y 0.00."]);
}

/// Bounce's picture names its ends in seconds, the axis follows Fall, and the
/// words now are its one output.
#[test]
fn time_across_has_its_ends_and_one_output() {
    use kudelma_modules::phys::BOUNCE;
    let (_, face) = BOUNCE.face().expect("a face");
    let draw = face.state_space().expect("a state space face");
    let (controller, id) = crate::faces::tests::one(&BOUNCE);
    let mut node = controller.graph().node(id).expect("the module").clone();
    let ends = |node: &Node| {
        let value = value(&BOUNCE, face, &draw, node, 0);
        assert_eq!(value.line, "Bounce state space.");
        assert!(value.handles.is_empty());
        let FacePicture::StateSpace(picture) = value.picture else {
            panic!("a state space's picture");
        };
        picture.marks
    };
    assert_eq!(ends(&node), [("0 s".to_string(), 0.0), ("5 s".to_string(), 1.0)]);
    node.params[BOUNCE.param_index("fall").expect("Fall")] = 1.0;
    assert_eq!(ends(&node)[1].0, "10 s");
    let mut trace = Trace {
        points: vec![[0.0, 0.6], [0.0, 0.5], [0.75, 0.0]],
        ..Trace::default()
    };
    place_live(&draw, &node.params, &mut trace);
    let ball = trace.points[0];
    assert!((ball[0] - 0.05).abs() < 1e-6 && (ball[1] - 0.5).abs() < 1e-6);
    let words = live_words(&BOUNCE, &draw, &node.params, Some(&trace));
    assert_eq!(words, ["Height 0.75."]);
}

/// While a cable moves Bounce's Keep, the words under the picture name the
/// axis the ball is on, and a ball at rest says so on it.
#[test]
fn the_ends_follow_what_plays() {
    use kudelma_modules::phys::BOUNCE;
    let draw = BOUNCE.face().and_then(|(_, face)| face.state_space()).expect("a face");
    let mut params: Vec<f32> = BOUNCE.params.iter().map(|p| p.default).collect();
    params[BOUNCE.param_index("keep").expect("Keep")] = 0.0;
    let live = |number: f32, along: f32, height: f32| {
        let mut trace = Trace {
            points: vec![[-1.0, 0.64], [number, along], [height, 0.64]],
            ..Trace::default()
        };
        let marks = place_live(&draw, &params, &mut trace);
        (marks, trace)
    };
    let (marks, trace) = live(1.0, 0.75, 0.48);
    assert_eq!(marks, [("0 s".to_string(), 0.0), ("5 s".to_string(), 1.0)]);
    let ball = trace.points[0];
    assert!((ball[0] - 1.1 / 5.0).abs() < 1e-5, "{ball:?}");
    let (_, trace) = live(4096.0, 0.0, 0.0);
    let words = live_words(&BOUNCE, &draw, &params, Some(&trace));
    assert_eq!(words, ["At rest.", "Height 0.00."]);
}

/// A face whose 0 is now says how far back and how far on it reaches.
#[test]
fn time_from_now_names_its_ends() {
    use kudelma_modules::{phys::BROWNIAN, rand::FRACTAL_NOISE};
    let ends = |d: &'static ModuleDescriptor| {
        let (_, face) = d.face().expect("a face");
        let draw = face.state_space().expect("a state space face");
        let params: Vec<f32> = d.params.iter().map(|p| p.default).collect();
        marks(&draw, Frame::of(&draw, &params))
    };
    let named = |marks: &[(&str, f32)]| marks.iter().map(|&(s, x)| (s.to_string(), x)).collect::<Vec<_>>();
    assert_eq!(ends(&BROWNIAN), named(&[("20 s ago", 0.0), ("now", 1.0)]));
    assert_eq!(
        ends(&FRACTAL_NOISE),
        named(&[("8 s ago", 0.0), ("now", 0.5), ("in 8 s", 1.0)])
    );
}
