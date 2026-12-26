use super::super::SHAPER;
use super::*;
use kudelma_core::{LaneState, Tempo};

/// What the face asks of the module at the defaults with `set` over them,
/// after a gate of `times[0]` seconds and `times[1]` between two.
fn with<T>(set: &[(usize, f32)], times: [f32; 2], read: impl Fn(&LaneAsk<'_>) -> T) -> T {
    let mut params: Vec<f32> = SHAPER.params.iter().map(|p| p.default).collect();
    for &(index, value) in set {
        params[index] = value;
    }
    read(&LaneAsk {
        params: &params,
        tempo: Tempo {
            bpm: 120.0,
            quarters_per_bar: 4.0,
        },
        state: LaneState {
            high: true,
            place: 0.05,
            times,
            ..LaneState::default()
        },
    })
}

/// The one box of a kind, as its start and end in whole milliseconds.
fn only(scene: &LaneScene, kind: LaneGate) -> Option<(i32, i32)> {
    let ms = |seconds: f32| (seconds * 1_000.0).round() as i32;
    let mut of_kind = scene.boxes.iter().filter(|lane| lane.kind == kind);
    let found = of_kind.next().map(|lane| (ms(lane.from), ms(lane.to)));
    assert!(of_kind.next().is_none(), "one box of each kind");
    found
}

const FROM_INPUT: (usize, f32) = (Shaper::LENGTH_MODE, 2.0);
const PERCENTS: (usize, f32) = (Shaper::LENGTH_MODE, 3.0);
const NO_DELAY: (usize, f32) = (Shaper::DELAY_MODE, 2.0);

/// The shaped gate starts after the delay and lasts its length, with both
/// ends to drag, and the last gate in over it.
#[test]
fn the_gate_starts_late_and_lasts() {
    let set = [(Shaper::DELAY, 0.1), (Shaper::LENGTH, 0.19)];
    let scene = with(&set, [0.084, 0.0], scene);
    assert_eq!(only(&scene, LaneGate::In), Some((0, 84)));
    assert_eq!(only(&scene, LaneGate::Out), Some((100, 290)));
    assert_eq!(scene.wait, Some([0.0, 0.1]));
    assert_eq!(scene.words, "Delay 100 ms, Length 190 ms");
    assert_eq!(scene.came, "In 84.0 ms");
    assert_eq!(scene.window, 0.5);
    assert_eq!(scene.handles[DELAY], Some(0.1));
    assert!((scene.handles[LENGTH].unwrap() - 0.29).abs() < 1e-6);
    let (index, place) = scene.now.unwrap();
    assert_eq!(scene.boxes[index].kind, LaneGate::Out);
    assert!((place - 0.15).abs() < 1e-6);
}

/// Percent is a share of the time between gates, and says the time too. The
/// measured time is not among the settings a screen reader hears.
#[test]
fn a_percent_shares_the_time_between_gates() {
    let set = [PERCENTS, NO_DELAY, (Shaper::PERCENT, 0.5)];
    let scene = with(&set, [0.1, 0.5], scene);
    assert_eq!(only(&scene, LaneGate::Out), Some((0, 250)));
    assert_eq!(only(&scene, LaneGate::Next), Some((500, 600)));
    assert_eq!(scene.words, "Length 50%, 250 ms");
    assert_eq!(scene.settings, ["Length 50%."]);
    assert_eq!(scene.wait, None);
    let first = with(&set, [0.1, 0.0], super::scene);
    assert_eq!(first.words, "Measuring");
    assert_eq!(only(&first, LaneGate::Out), Some((0, 10)), "the Seconds length");
    assert_eq!(first.handles[PERCENT], None);
}

/// From input lasts as long as the gate that came in, and shows no gate
/// before one has.
#[test]
fn from_input_follows_the_gate_in() {
    let heard = with(&[FROM_INPUT, NO_DELAY], [0.084, 0.0], scene);
    assert_eq!(only(&heard, LaneGate::Out), Some((0, 84)));
    let first = with(&[FROM_INPUT, NO_DELAY], [0.0; 2], scene);
    assert_eq!(only(&first, LaneGate::Out), None);
    assert_eq!(first.now, None);
    assert_eq!(first.words, "Length from input");
}

/// The value a handle asks for puts it back where it was dragged.
#[test]
fn a_dragged_end_lands_where_it_was_let_go() {
    let set = [PERCENTS, (Shaper::DELAY, 0.1), (Shaper::LENGTH, 0.2)];
    for (handle, at, expected) in [(DELAY, 0.15, 0.15), (LENGTH, 0.35, 0.25), (PERCENT, 0.35, 0.5)] {
        let value = with(&set, [0.05, 0.5], |ask| value_at(ask, handle, at));
        assert!((value - expected).abs() < 1e-6, "handle {handle} gives {value}");
    }
}
