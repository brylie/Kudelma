//! Tests for the function curve: its line, its jumps, its dot, and its
//! words (module-faces.md, The function curve).

use super::*;
use crate::Message;
use crate::faces::tests::one;
use crate::ui_test::Ui;
use kudelma_core::{input, output};
use kudelma_modules::math::{CONSTANT, FUNCTION};

/// Each choice's number, by its name in the list.
fn choice(name: &str) -> f32 {
    let names = (0..14).map(|n| (n, FUNCTION.params[0].choice_name(n as f32)));
    let found = names.into_iter().find(|(_, shown)| *shown == Some(name));
    found.unwrap_or_else(|| panic!("no choice {name}")).0 as f32
}

/// What Function's face draws.
fn draw() -> FunctionDraw {
    match FUNCTION.face().expect("a face").1.draws {
        kudelma_core::FaceDraw::Function(draw) => draw,
        _ => panic!("a function curve"),
    }
}

/// The plot's size at the tile's own size.
fn size() -> [f32; 2] {
    let face = FUNCTION.face().expect("a face").1;
    let plot = crate::faces::own_layout(&FUNCTION, face, &[0.0])
        .expect("a layout")
        .plot;
    [plot.width, plot.height]
}

/// What the face shows of `name` at `a` and `b`.
fn shown(name: &str, a: f32, b: f32) -> FunctionLive {
    let now = Now {
        params: vec![choice(name)],
        a: Some(a),
        b: Some(b),
    };
    live(&draw(), &now, None, size())
}

/// How high the curve is at `x`, where it has a line there.
fn height(curve: &[Vec<[f32; 2]>], x: f32) -> Option<f32> {
    curve.iter().flat_map(|line| line.windows(2)).find_map(|pair| {
        let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
        (ax < bx && ax - 1e-6 <= x && x <= bx + 1e-6).then_some(ay + (by - ay) * (x - ax) / (bx - ax))
    })
}

/// Every name in the list, and the B values that change its shape.
fn all() -> impl Iterator<Item = (&'static str, f32)> {
    let names = (0..14).map(|n| FUNCTION.params[0].choice_name(n as f32).expect("a name"));
    names.flat_map(|name| [1.0, 2.0, 0.5, 0.0, -1.0].map(|b| (name, b)))
}

/// The curve is the module's own result at every tenth of the axis across,
/// for all 14 functions at five values of B. A tenth that is at a jump, or
/// whose result is past the plot, has no place of its own on the line.
#[test]
fn the_curve_is_what_the_module_gives() {
    let draw = draw();
    for (name, b) in all() {
        let params = [choice(name)];
        let shape = (draw.shape)(&params);
        let curve = shown(name, 0.0, b).curve;
        let at_jump = jumps(&draw, &shape, (&params, b), size()[0]).expect("steps wide enough");
        for tenth in 0..=10 {
            let x = tenth as f32 / 10.0;
            let a = shape.across[0] + (shape.across[1] - shape.across[0]) * x;
            let up = place((draw.apply)(&params, a, b), shape.up);
            if at_jump.iter().any(|jump| (jump - a).abs() < 1e-4) || !(0.0..=1.0).contains(&up) {
                continue;
            }
            let Some(drawn) = height(&curve, x) else {
                // The curve only touches the plot's edge there, and leaves it.
                assert!(!(1e-6..=1.0 - 1e-6).contains(&up), "{name}, B {b}: no line at A {a}");
                continue;
            };
            assert!((drawn - up).abs() < 2e-3, "{name}, B {b}, A {a}: {drawn}, not {up}");
        }
    }
}

/// No point of any curve leaves the plot, so every line is whole inside its
/// margin.
#[test]
fn no_curve_leaves_the_plot() {
    for (name, b) in all() {
        for [x, y] in shown(name, 0.0, b).curve.into_iter().flatten() {
            assert!((-1e-6..=1.000_001).contains(&x), "{name}, B {b}: {x} across");
            assert!((0.0..=1.0).contains(&y), "{name}, B {b}: {y} up");
        }
    }
    let flat = shown("Maximum", 0.0, 1.0).curve;
    assert_eq!(flat, [[[0.0, 1.0], [1.0, 1.0]]], "a flat line at the top");
}

/// Every jump is an upright line that joins its two sides: none slopes. The
/// step that starts at an end of the axis is upright there.
#[test]
fn every_jump_is_upright() {
    for (name, b, steps) in [
        ("Round", 0.5, 4),
        ("Round down", 0.5, 4),
        ("Round up", 0.5, 4),
        ("Sign", 1.0, 1),
    ] {
        let curve = shown(name, 0.0, b).curve;
        assert_eq!(curve.len(), 1, "{name}: one joined line");
        let rises = curve[0]
            .windows(2)
            .filter(|pair| (pair[0][1] - pair[1][1]).abs() > 1e-3);
        let across: Vec<f32> = rises.map(|pair| (pair[0][0] - pair[1][0]).abs()).collect();
        assert_eq!(across.len(), steps, "{name}");
        assert!(across.iter().all(|&width| width < 1e-6), "{name}: {across:?}");
    }
}

/// A curve that only touches a corner of the plot from outside leaves no
/// speck there: with Power at B -1 every result is past the top or the foot,
/// but for the ones at A -1 and 1. Nothing joins its two sides either: a
/// line from the foot to the top at A 0 would be a curve here.
#[test]
fn a_curve_that_only_touches_the_edge_is_not_drawn() {
    for b in [-1.0, -0.19] {
        let curve = curve(&draw(), &[choice("Power")], b, size()[0]);
        assert!(curve.is_empty(), "B {b}: {curve:?}");
    }
}

/// Steps closer than 3 px are one straight line through them: through the
/// corners for Round, and half a step above them for Round up.
#[test]
fn steps_too_close_to_see_are_one_line() {
    let round = shown("Round", 0.0, 0.008_333).curve;
    assert_eq!((round.len(), round[0].len()), (1, 2), "{round:?}");
    let middle = |name: &str| height(&shown(name, 0.0, 0.008_333).curve, 0.5).expect("a line");
    assert!((middle("Round") - 0.5).abs() < 1e-3);
    assert!(middle("Round up") > middle("Round") && middle("Round") > middle("Round down"));
}

/// The dot is at A and Out inside the axes. Past an end it stands at that
/// end, and says which one.
#[test]
fn the_dot_is_at_a_and_out() {
    let inside = shown("Power", 0.5, 2.0);
    assert_eq!((inside.dot, inside.past), (Some([0.75, 0.625]), [0.0, 0.0]));
    let above = shown("Minimum", 2.5, 0.5);
    assert_eq!((above.dot, above.past), (Some([1.0, 0.75]), [1.0, 0.0]));
    let corner = shown("Mean", -3.0, -3.0);
    assert_eq!((corner.dot, corner.past), (Some([0.0, 0.0]), [-1.0, -1.0]));
    let jump = shown("Sign", 0.0, 1.0);
    assert_eq!(jump.dot, Some([0.5, 0.5]), "Sign gives 0 at 0");
}

/// Sine repeats, so its dot stands inside the cycle with no arrow, below 0
/// and past 1 alike.
#[test]
fn a_cycle_has_no_end_to_be_past() {
    for a in [-0.75, 1.25] {
        let live = shown("Sine", a, 1.0);
        let [x, y] = live.dot.expect("a dot");
        assert!((x - 0.25).abs() < 1e-6 && (y - 1.0).abs() < 1e-6, "{a}: {x}, {y}");
        assert_eq!(live.past, [0.0, 0.0]);
    }
}

/// The words say A, B, and Out, and a function that does not use B says
/// none of it.
#[test]
fn the_words_leave_out_a_b_that_is_not_used() {
    assert_eq!(shown("Power", 0.64, 2.0).words, "A 0.64, B 2.00, Out 0.41");
    assert_eq!(shown("Sign", -0.5, 2.0).words, "A \u{2212}0.50, Out \u{2212}1.00");
    let unused = ["Exponential", "Logarithm", "Absolute", "Sign", "Sine", "Cosine"];
    for (name, b) in all() {
        assert_eq!(
            shown(name, 0.5, b).words.contains('B'),
            !unused.contains(&name),
            "{name}"
        );
    }
}

/// The axes are the function's alone: no A and no B moves them.
#[test]
fn no_axis_moves_with_an_input() {
    let draw = draw();
    let ends = |name: &str| {
        let picture = picture(&FUNCTION, &draw, &[choice(name)]);
        [picture.across, picture.up].concat()
    };
    assert_eq!(ends("Power"), ["\u{2212}1", "A 1", "\u{2212}1", "Out 1"]);
    assert_eq!(ends("Exponential"), ["\u{2212}1", "A 1", "0", "Out 3"]);
    assert_eq!(ends("Logarithm"), ["0", "A 1", "\u{2212}5", "Out 0"]);
}

/// A still B keeps the curve that is drawn. A B that drifts too little to
/// see keeps it too, but the change adds up from the curve last drawn, so a
/// slow drift is drawn.
#[test]
fn a_slow_drift_of_b_is_drawn() {
    let draw = draw();
    let now = |b: f32| Now {
        params: vec![choice("Power")],
        a: Some(0.5),
        b: Some(b),
    };
    let first = live(&draw, &now(2.0), None, size());
    let mut kept = first.clone();
    let mut drawn = 0;
    for step in 1..=100 {
        let next = live(&draw, &now(2.0 + step as f32 * 1e-3), Some(&kept), size());
        drawn += usize::from(next.drawn != kept.drawn);
        kept = next;
    }
    assert!((2..100).contains(&drawn), "{drawn} times in 100 small steps");
    assert_ne!(kept.curve, first.curve);
    let still = live(&draw, &now(2.1), Some(&kept), size());
    assert_eq!(still.curve, kept.curve);
}

/// Nothing is drawn before B has a value, and no dot before A has one.
#[test]
fn nothing_is_made_up_before_a_value_comes() {
    let now = |a, b| Now {
        params: vec![0.0],
        a,
        b,
    };
    assert_eq!(
        live(&draw(), &now(Some(0.5), None), None, size()),
        FunctionLive::default()
    );
    let no_a = live(&draw(), &now(None, Some(1.0)), None, size());
    assert!(!no_a.curve.is_empty() && no_a.dot.is_none() && no_a.words.is_empty());
}

/// With no cable the module reads its normals: A 0 and B 1.
#[test]
fn an_unpatched_function_reads_its_normals() {
    let (controller, id) = one(&FUNCTION);
    let node = controller.graph().node(id).unwrap();
    let now = now(&controller, (id, node), &draw(), &FaceReadings::default());
    assert_eq!((now.a, now.b), (Some(0.0), Some(1.0)));
    let line = whole_line(&controller, (id, node), FUNCTION.face().unwrap().1, &now);
    assert_eq!(line, "Function, Power curve. A 0, B 1, out 0.");
}

/// An app with a Function on screen, whose A and B come from two Constants.
/// Gives the harness, the Function, and the probes on the two Constants.
fn patched() -> (Ui, ModuleId, [kudelma_core::ProbeId; 2]) {
    let mut ui = Ui::open("../../examples/dev/number-lines.ron");
    let app = ui.app_mut();
    app.clock = crate::clock::Clock::stepped(std::time::Instant::now());
    let controller = &mut app.session.controller;
    let function = controller.add_module(&FUNCTION).unwrap();
    let sources = [input!(FUNCTION, "a"), input!(FUNCTION, "b")].map(|port| {
        let source = controller.add_module(&CONSTANT).unwrap();
        controller
            .connect_ports(source, output!(CONSTANT, "out"), function, port)
            .unwrap();
        source
    });
    app.commit();
    let _ = app.send(Message::Canvas(kudelma_canvas::CanvasEvent::VisibleDisplays(vec![
        function.0,
    ])));
    let probes = sources.map(|source| {
        let output = app.session.controller.output(source, output!(CONSTANT, "out")).unwrap();
        app.session.engine.live.probe(output).expect("the face's probe")
    });
    (ui, function, probes)
}

/// Sets what the two probes read, and shows it.
fn read(ui: &mut Ui, probes: [kudelma_core::ProbeId; 2], values: [f32; 2]) {
    let app = ui.app_mut();
    for (probe, last) in probes.into_iter().zip(values) {
        app.session.meter_levels.insert(
            probe,
            crate::live::Level {
                last,
                ..crate::live::Level::default()
            },
        );
    }
    app.refresh_values();
}

/// A moving A or B changes the marks and builds no tile's picture again.
#[test]
fn a_moving_input_builds_no_picture_again() {
    let (mut ui, function, probes) = patched();
    read(&mut ui, probes, [0.5, 2.0]);
    let generation = ui.app().session.values.generation();
    let live = |ui: &Ui| ui.app().session.values.function_live(function.0, 0).cloned();
    let before = live(&ui).expect("a curve");
    assert_eq!(before.words, "A 0.50, B 2.00, Out 0.25");
    read(&mut ui, probes, [-0.5, 3.0]);
    let after = live(&ui).expect("a curve");
    assert_ne!(before.curve, after.curve);
    assert_ne!(before.dot, after.dot);
    assert_eq!(ui.app().session.values.generation(), generation, "no picture is built");
}

/// With reduced motion, the curve and the dot hold between the 250 ms steps,
/// and change together on one.
#[test]
fn with_reduced_motion_the_curve_and_the_dot_step_together() {
    use std::time::Duration;
    let (mut ui, function, probes) = patched();
    let reduced = crate::settings::Message::ReducedMotion(crate::preferences::ReducedMotion::On);
    let _ = ui.app_mut().send(Message::Preferences(reduced));
    assert!(ui.app().motion_reduced());
    let live = |ui: &Ui| ui.app().session.values.function_live(function.0, 0).cloned();
    ui.app_mut().clock.advance(Duration::from_millis(250));
    read(&mut ui, probes, [0.5, 2.0]);
    let first = live(&ui).expect("a curve");
    ui.app_mut().clock.advance(Duration::from_millis(100));
    read(&mut ui, probes, [-0.5, 3.0]);
    assert_eq!(live(&ui).as_ref(), Some(&first), "held between the steps");
    ui.app_mut().clock.advance(Duration::from_millis(160));
    read(&mut ui, probes, [-0.5, 3.0]);
    let stepped = live(&ui).expect("a curve");
    assert_ne!(stepped.curve, first.curve);
    assert_ne!(stepped.dot, first.dot);
}
