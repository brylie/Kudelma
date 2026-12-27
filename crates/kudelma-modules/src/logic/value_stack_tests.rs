use super::value_stack::{VALUE_STACK, ValueStack};
use kudelma_core::testing::run;
use kudelma_core::{Module, ModuleConfig, ModuleRole};

const RATE: f32 = 48_000.0;

/// A Value Queue with these parameters, as the `Controller` starts one.
fn store(params: &[(usize, f32)]) -> Box<dyn Module> {
    let ModuleRole::Dsp(create) = VALUE_STACK.role else {
        unreachable!()
    };
    let mut m = create(&ModuleConfig {
        sample_rate: RATE,
        max_block: 4_096,
    });
    for &(index, value) in params {
        m.set_param(index, value);
    }
    m.reset();
    m
}

/// One frame of the four inputs.
#[derive(Clone, Copy, Default)]
struct Frame {
    value: f32,
    push: bool,
    pop: bool,
    clear: bool,
}

/// A push of `value`.
fn push(value: f32) -> Frame {
    Frame {
        value,
        push: true,
        ..Frame::default()
    }
}

/// A pop.
fn pop() -> Frame {
    Frame {
        pop: true,
        ..Frame::default()
    }
}

/// A pop and a push of `value` on one frame.
fn both(value: f32) -> Frame {
    Frame {
        value,
        push: true,
        pop: true,
        ..Frame::default()
    }
}

/// A clear.
fn clear() -> Frame {
    Frame {
        clear: true,
        ..Frame::default()
    }
}

/// Plays each frame followed by a low frame, so every trigger is its own edge,
/// and returns `out`, `empty`, and `full` after each.
fn play(m: &mut dyn Module, frames: &[Frame]) -> Vec<(f32, bool, bool)> {
    let mut seen = Vec::new();
    for frame in frames {
        let level = |high: bool| [if high { 1.0 } else { 0.0 }, 0.0];
        let input = [frame.value; 2];
        let (push, pop, clear) = (level(frame.push), level(frame.pop), level(frame.clear));
        let (mut out, mut empty, mut full) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        run(
            m,
            RATE,
            &[&input, &push, &pop, &clear],
            &[true; 4],
            &mut [&mut out, &mut empty, &mut full],
            &[],
        );
        seen.push((out[0], empty[0] == 1.0, full[0] == 1.0));
    }
    seen
}

/// The `out` after each frame.
fn outs(m: &mut dyn Module, frames: &[Frame]) -> Vec<f32> {
    play(m, frames).into_iter().map(|(out, ..)| out).collect()
}

/// A Queue gives the oldest value first (spec).
#[test]
fn queue_gives_oldest_first() {
    let mut m = store(&[]);
    let out = outs(m.as_mut(), &[push(1.0), push(2.0), push(3.0), pop(), pop(), pop()]);
    assert_eq!(out[3..], [1.0, 2.0, 3.0]);
}

/// A Stack gives the newest value first (spec).
#[test]
fn stack_gives_newest_first() {
    let mut m = store(&[(ValueStack::ORDER, 1.0)]);
    let out = outs(m.as_mut(), &[push(1.0), push(2.0), push(3.0), pop(), pop(), pop()]);
    assert_eq!(out[3..], [3.0, 2.0, 1.0]);
}

/// A full Queue with a pop and a push on one frame is a fixed delay of `size`
/// events: a shift register of values (spec).
#[test]
fn pop_then_push_is_a_shift_register() {
    let mut m = store(&[(ValueStack::SIZE, 3.0)]);
    let mut frames = vec![push(1.0), push(2.0), push(3.0)];
    frames.extend((4..10).map(|v| both(v as f32)));
    let seen = play(m.as_mut(), &frames);
    let out: Vec<f32> = seen[3..].iter().map(|s| s.0).collect();
    assert_eq!(out, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert!(seen[3..].iter().all(|s| s.2), "the store stays full");
    // A Stack plays its top and puts the new value in its place.
    let mut m = store(&[(ValueStack::ORDER, 1.0)]);
    let out = outs(m.as_mut(), &[push(1.0), push(2.0), both(5.0), both(6.0), pop(), pop()]);
    assert_eq!(out[2..], [2.0, 5.0, 6.0, 1.0]);
}

/// A pop on an empty store changes nothing, and `out` holds (spec).
#[test]
fn pop_on_empty_holds() {
    let mut m = store(&[]);
    let seen = play(m.as_mut(), &[pop(), push(4.0), pop(), pop()]);
    assert_eq!(seen[0], (0.0, true, false), "a new store is empty with 0 out");
    assert_eq!(seen[2], (4.0, true, false));
    assert_eq!(seen[3], (4.0, true, false));
}

/// A push on a full store is ignored, and `full` says so (spec).
#[test]
fn push_on_full_is_ignored() {
    let mut m = store(&[(ValueStack::SIZE, 2.0)]);
    let seen = play(m.as_mut(), &[push(1.0), push(2.0), push(3.0), pop(), pop(), pop()]);
    assert!(!seen[0].2 && seen[1].2 && seen[2].2);
    let out: Vec<f32> = seen[3..].iter().map(|s| s.0).collect();
    assert_eq!(out, [1.0, 2.0, 2.0], "3 was never stored");
}

/// Lowering `size` keeps the values past it, and refuses pushes until pops
/// bring the count below it (spec).
#[test]
fn lowering_size_loses_nothing() {
    let mut m = store(&[]);
    play(m.as_mut(), &[push(1.0), push(2.0), push(3.0), push(4.0)]);
    m.set_param(ValueStack::SIZE, 2.0);
    let seen = play(m.as_mut(), &[push(9.0), pop(), pop(), push(5.0), pop(), pop(), pop()]);
    assert!(seen[0].2, "over the new size is full");
    let out: Vec<f32> = seen.iter().map(|s| s.0).collect();
    assert_eq!(out[1..3], [1.0, 2.0]);
    // Two left, at size 2: the push of 5 is refused.
    assert_eq!(out[4..], [3.0, 4.0, 4.0]);
}

/// `clear` empties the store and keeps `out`; changing `order` keeps the
/// values (spec).
#[test]
fn clear_keeps_out() {
    let mut m = store(&[]);
    let seen = play(m.as_mut(), &[push(1.0), push(2.0), pop(), clear(), pop()]);
    assert_eq!(seen[3], (1.0, true, false));
    assert_eq!(seen[4].0, 1.0);
    let mut m = store(&[]);
    play(m.as_mut(), &[push(1.0), push(2.0), push(3.0)]);
    m.set_param(ValueStack::ORDER, 1.0);
    assert_eq!(outs(m.as_mut(), &[pop(), pop(), pop()]), [3.0, 2.0, 1.0]);
}

/// Clear comes before pop and push on the same frame (spec).
#[test]
fn clear_then_pop_then_push_on_one_frame() {
    let mut m = store(&[]);
    let all = Frame {
        value: 7.0,
        push: true,
        pop: true,
        clear: true,
    };
    let seen = play(m.as_mut(), &[push(1.0), all, pop()]);
    assert_eq!(seen[1], (0.0, false, false), "cleared, so the pop found nothing");
    assert_eq!(seen[2].0, 7.0);
}

/// What the store reads out for its face.
fn read_out(m: &dyn Module) -> Vec<f32> {
    let mut words = [0; kudelma_core::StoredValues::WORDS];
    m.readout(&mut words);
    kudelma_core::StoredValues::read(&words).values().to_vec()
}

/// The face reads the stored values oldest first, in both orders, also past
/// the end of the fixed array and for a full store, and more values than
/// `size` keep their place (module-faces.md, The value bars).
#[test]
fn the_readout_is_the_store_oldest_first() {
    for order in [0.0, 1.0] {
        let mut m = store(&[(ValueStack::ORDER, order), (ValueStack::SIZE, 3.0)]);
        assert!(read_out(m.as_ref()).is_empty());
        play(m.as_mut(), &[push(1.0), push(-2.0), push(0.0), push(4.0)]);
        assert_eq!(read_out(m.as_ref()), [1.0, -2.0, 0.0], "a full store takes no more");
        m.set_param(ValueStack::SIZE, 1.0);
        play(m.as_mut(), &[Frame::default()]);
        assert_eq!(read_out(m.as_ref()), [1.0, -2.0, 0.0]);
        play(m.as_mut(), &[pop()]);
        let left: [f32; 2] = if order == 0.0 { [-2.0, 0.0] } else { [1.0, -2.0] };
        assert_eq!(read_out(m.as_ref()), left);
        play(m.as_mut(), &[clear()]);
        assert!(read_out(m.as_ref()).is_empty());
    }
    let mut m = store(&[(ValueStack::SIZE, 64.0)]);
    // 100 values through a store of 64, so it goes round the array.
    let frames: Vec<Frame> = (0..100)
        .map(|n| if n < 60 { push(n as f32) } else { both(n as f32) })
        .collect();
    play(m.as_mut(), &frames);
    let expected: Vec<f32> = (40..100).map(|n| n as f32).collect();
    assert_eq!(read_out(m.as_ref()), expected);
}

/// The triangle's rule names the value that the next pop gives, in both
/// orders.
#[test]
fn the_value_that_leaves_next_is_the_one_a_pop_gives() {
    let kudelma_core::FaceDraw::ValueBars(draw) = VALUE_STACK.face().expect("a face").1.draws else {
        unreachable!()
    };
    for order in [0.0, 1.0] {
        let mut m = store(&[(ValueStack::ORDER, order)]);
        play(m.as_mut(), &[push(1.0), push(2.0), push(3.0)]);
        let shown = read_out(m.as_ref());
        let mut params: Vec<f32> = VALUE_STACK.params.iter().map(|param| param.default).collect();
        params[ValueStack::ORDER] = order;
        let next = if (draw.newest_leaves)(&params) {
            shown.last()
        } else {
            shown.first()
        };
        assert_eq!(outs(m.as_mut(), &[pop()]), [*next.expect("a value")]);
    }
}

/// The version moves on only when the store changes: not on a refused push,
/// a pop of nothing, or a clear of nothing. A reset moves it on, so the face
/// goes empty (telemetry.md, Module read-outs).
#[test]
fn only_a_change_of_the_store_is_read_again() {
    let mut m = store(&[(ValueStack::SIZE, 1.0)]);
    let start = m.readout_version();
    play(m.as_mut(), &[pop(), clear(), Frame::default()]);
    assert_eq!(m.readout_version(), start);
    play(m.as_mut(), &[push(1.0)]);
    let one = m.readout_version();
    assert_ne!(one, start);
    play(m.as_mut(), &[push(2.0)]);
    assert_eq!(m.readout_version(), one, "refused");
    m.reset();
    assert_ne!(m.readout_version(), one);
    assert!(read_out(m.as_ref()).is_empty());
}
