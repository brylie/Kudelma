use super::super::REPEATER;
use super::*;
use kudelma_core::{LaneState, Tempo};

/// The defaults with `set` over them.
fn params(set: &[(usize, f32)]) -> Vec<f32> {
    let mut params: Vec<f32> = REPEATER.params.iter().map(|p| p.default).collect();
    for &(index, value) in set {
        params[index] = value;
    }
    params
}

/// The picture at `params`, after a gate of `heard` seconds and `between`
/// seconds from one to the next.
fn at(params: &[f32], times: [f32; 2], place: f32) -> LaneScene {
    scene(&LaneAsk {
        params,
        tempo: Tempo {
            bpm: 120.0,
            quarters_per_bar: 4.0,
        },
        state: LaneState {
            high: true,
            place,
            times,
            ..LaneState::default()
        },
    })
}

/// The starts and ends of the boxes of one kind, in whole milliseconds.
fn boxes(scene: &LaneScene, kind: LaneGate) -> Vec<(i32, i32)> {
    let ms = |seconds: f32| (seconds * 1_000.0).round() as i32;
    let of_kind = scene.boxes.iter().filter(|lane| lane.kind == kind);
    of_kind.map(|lane| (ms(lane.from), ms(lane.to))).collect()
}

const BURST: (usize, f32) = (Repeater::MODE, 1.0);
const FIT: (usize, f32) = (Repeater::TIME_MODE, 2.0);

/// While high, there are as many repeats as the gate held, and the gate that
/// falls cuts the last.
#[test]
fn a_held_gate_holds_its_repeats() {
    let params = params(&[]);
    let scene = at(&params, [0.4, 0.0], 1.0);
    assert_eq!(boxes(&scene, LaneGate::In), [(0, 400)]);
    assert_eq!(
        boxes(&scene, LaneGate::Out),
        [(0, 63), (125, 188), (250, 313), (375, 400)]
    );
    assert!(boxes(&scene, LaneGate::More).is_empty());
    assert_eq!(scene.words, "Every 125 ms");
    assert_eq!(scene.came, "In 400 ms");
    // A gate of exactly three spacings fires three.
    assert_eq!(boxes(&at(&params, [0.375, 0.0], 1.0), LaneGate::Out).len(), 3);
}

/// A gate too short for a second repeat draws one box, on the axis that a
/// longer gate has.
#[test]
fn a_short_gate_has_one_repeat() {
    let scene = at(&params(&[]), [0.084, 0.0], 1.0);
    assert_eq!(boxes(&scene, LaneGate::Out), [(0, 63)]);
    assert_eq!(scene.boxes.len(), 2, "the gate in and one repeat");
    assert_eq!(scene.window, at(&params(&[]), [0.2, 0.0], 1.0).window);
    assert_eq!(scene.knobs, [(Repeater::TIME, 0.125)]);
}

/// A burst of more than eight draws eight and one that fades, and says how
/// many there are; the one that fades is white for each past the eighth.
#[test]
fn a_long_burst_fades_after_eight() {
    let params = params(&[BURST, (Repeater::COUNT, 64.0)]);
    let scene = at(&params, [0.1, 0.0], 40.5);
    assert_eq!(boxes(&scene, LaneGate::Out).len(), 8);
    assert_eq!(boxes(&scene, LaneGate::More), [(1_000, 1_063)]);
    assert_eq!(scene.words, "64 repeats, every 125 ms");
    let (index, _) = scene.now.unwrap();
    assert_eq!(scene.boxes[index].kind, LaneGate::More);
    assert!(scene.window > 1.0, "the ninth is in view");
    // Exactly eight are eight.
    let params = self::params(&[BURST, (Repeater::COUNT, 8.0)]);
    let scene = at(&params, [0.1, 0.0], 8.5);
    assert_eq!(boxes(&scene, LaneGate::Out).len(), 8);
    assert!(boxes(&scene, LaneGate::More).is_empty());
    let (index, place) = scene.now.unwrap();
    assert_eq!(scene.boxes[index].from, 0.875);
    assert!((place - 0.9375).abs() < 1e-6);
}

/// A burst of one has no second repeat, so Time moves nothing and there is
/// no spacing to say.
#[test]
fn one_repeat_has_no_spacing() {
    let scene = at(&params(&[BURST, (Repeater::COUNT, 1.0)]), [0.1, 0.0], 1.0);
    assert_eq!(boxes(&scene, LaneGate::Out).len(), 1);
    assert_eq!(scene.knobs, []);
    assert_eq!(scene.words, "1 repeat");
}

/// In Fit the repeats share the time between gates, all of them, with the
/// next gate in view. Before a second gate it uses Time, and says so.
#[test]
fn fit_shares_the_step() {
    let params = params(&[BURST, FIT, (Repeater::COUNT, 3.0)]);
    let scene = at(&params, [0.1, 0.6], 2.0);
    assert_eq!(boxes(&scene, LaneGate::Out), [(0, 100), (200, 300), (400, 500)]);
    assert_eq!(boxes(&scene, LaneGate::Next), [(600, 700)]);
    assert_eq!(scene.words, "Fit: 3 in a step");
    assert!((scene.window - 0.66).abs() < 1e-6);
    let first = at(&params, [0.1, 0.0], 1.0);
    assert_eq!(first.words, "Measuring");
    assert_eq!(boxes(&first, LaneGate::Out)[1].0, 125);
    let many = self::params(&[BURST, FIT, (Repeater::COUNT, 64.0)]);
    assert_eq!(boxes(&at(&many, [0.1, 0.6], 1.0), LaneGate::Out).len(), 64);
}

/// Before any gate the picture shows what the settings would do, and says
/// that none has come.
#[test]
fn the_face_shows_its_settings_before_a_gate() {
    let scene = at(&params(&[]), [0.0; 2], 0.0);
    assert!(boxes(&scene, LaneGate::In).is_empty());
    assert_eq!(boxes(&scene, LaneGate::Out).len(), 8);
    assert_eq!(scene.came, "No gate yet");
    assert_eq!(scene.measured, "No gate has come in.");
}

/// Notes follow the tempo.
#[test]
fn notes_follow_the_tempo() {
    let scene = at(&params(&[(Repeater::TIME_MODE, 1.0)]), [1.0, 0.0], 1.0);
    assert_eq!(boxes(&scene, LaneGate::Out)[1].0, 125, "1/16 at 120");
    assert_eq!(scene.words, "Every 1/16");
}
