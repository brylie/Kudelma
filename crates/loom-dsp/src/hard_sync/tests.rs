use super::*;
use crate::oscillator::{pulse, saw, sine, triangle};
use crate::phase::Phasor;
use crate::testing::alias_share;

/// The master's frequency in the alias tests: a whole number of hertz, so the
/// synced wave repeats exactly once a second at the test's rate, and not a
/// divisor of the rate, so its wraps fall between samples.
const MASTER: u32 = 1_100;

/// The slave runs this many times faster than the master, so each restart
/// cuts its wave part way through a cycle.
const RATIO: f64 = 2.7;

/// Every shape, the pulse at a width that is not a half.
const SHAPES: [Shape; 4] = [Shape::Sine, Shape::Saw, Shape::Triangle, Shape::Pulse { width: 0.3 }];

/// A band-limited shape function: the wave at a phase, for a step.
type ShapeFn = fn(f32, f32) -> f32;

/// The test rate, as in `crate::testing`.
const RATE: f64 = 48_000.0;

/// A slave synced to `MASTER`, as `alias_share` hears it: `delayed` plays
/// each sample one late with the part before the edge added; otherwise only
/// the part after the edge.
fn synced(shape: Shape, delayed: bool) -> impl FnMut(f32) -> f32 {
    let step = f64::from(MASTER) * RATIO / RATE;
    let (mut slave, mut previous, mut held) = (Synced::new(), None::<f32>, 0.0f32);
    move |master| {
        let edge = previous
            .filter(|&p| (master - p).abs() > 0.5)
            .map(|p| edge_fraction(p, master));
        previous = Some(master);
        let tick = slave.tick(shape, step, edge);
        if delayed {
            let out = held + tick.before;
            held = tick.value;
            out
        } else {
            tick.value
        }
    }
}

/// The same slave with no band limit: the phase jumps to where the edge
/// leaves it and the wave is read there.
fn naive(shape: Shape) -> impl FnMut(f32) -> f32 {
    let step = f64::from(MASTER) * RATIO / RATE;
    let (mut phase, mut previous, mut started) = (0.0f64, 0.0f32, false);
    move |master| {
        if !started {
            started = true;
        } else if (master - previous).abs() > 0.5 {
            phase = f64::from(edge_fraction(previous, master)) * step;
        } else {
            phase = wrap(phase + step);
        }
        previous = master;
        shape.naive(phase) as f32
    }
}

/// The share of alias power left: corrected over naive.
fn alias_left(shape: Shape, delayed: bool) -> f64 {
    alias_share(MASTER, synced(shape, delayed)) / alias_share(MASTER, naive(shape))
}

/// Every synced shape keeps under 6% of a naive synced shape's alias power
/// when both sides of each edge are corrected: the issue's "Done when" for
/// #547. Measured on 2026-12-12: 3.6% for the saw, 3.9% for the sine, 4.1%
/// for the triangle, and 4.6% for a pulse of width 0.3.
#[test]
fn a_synced_shape_has_far_less_aliasing_than_a_naive_one() {
    for shape in SHAPES {
        let left = alias_left(shape, true);
        assert!(left < 0.06, "{shape:?} left {left}");
    }
}

/// Correcting only the side after each edge removes less. The saw and the
/// pulse keep about 10%; the sine and the triangle, whose corner the ramp
/// correction must also round, keep about 40%. Both sides are always better.
#[test]
fn the_side_after_the_edge_alone_removes_less() {
    for shape in SHAPES {
        let (two, one) = (alias_left(shape, true), alias_left(shape, false));
        assert!(two < one, "{shape:?}: two-sided {two} against one-sided {one}");
        assert!(one < 0.5, "{shape:?}: one-sided {one}");
    }
    assert!(alias_left(Shape::Saw, false) < 0.15);
}

/// With no restart, each shape is the band-limited function at the same
/// phase and step.
#[test]
fn with_no_edge_each_shape_is_its_function() {
    let step = Phasor::step_for(3_517.0, RATE as f32);
    let shapes: [(Shape, ShapeFn); 4] = [
        (Shape::Sine, |t, _| sine(t)),
        (Shape::Saw, saw),
        (Shape::Triangle, triangle),
        (Shape::Pulse { width: 0.3 }, |t, s| pulse(t, 0.3, s, s)),
    ];
    for (shape, function) in shapes {
        for direction in [1.0, -1.0] {
            let (mut phasor, mut synced) = (Phasor::new(), Synced::new());
            for i in 0..2_000 {
                let t = phasor.tick(step * direction);
                let got = synced.tick(shape, step * direction, None);
                let want = function(t, step as f32);
                assert!(
                    (got.value - want).abs() < 1e-4,
                    "{shape:?} {direction} at {i}: {} against {want}",
                    got.value
                );
                assert_eq!(got.before, 0.0);
            }
        }
    }
}

/// An edge half way through a sample restarts the phase half a step ago.
#[test]
fn the_phase_after_an_edge_is_the_distance_since_it() {
    let mut synced = Synced::new();
    synced.tick(Shape::Saw, 0.01, None);
    synced.tick(Shape::Saw, 0.01, None);
    synced.tick(Shape::Saw, 0.01, Some(0.5));
    assert!((synced.phase() - 0.005).abs() < 1e-12, "{}", synced.phase());
}

/// A rising master wrapped `now / step` ago, and a falling one
/// `(1 - now) / step` ago.
#[test]
fn the_edge_is_found_in_either_direction() {
    // Rising: 0.98 to 0.03 by a step of 0.05. It passed 1 after 0.4 of the
    // sample, so 0.03 / 0.05 = 0.6 of a sample ago.
    assert!((edge_fraction(0.98, 0.03) - 0.6).abs() < 1e-5);
    // Falling: 0.02 to 0.97 by a step of 0.05: it passed 0 after 0.4 of the
    // sample, so 0.6 of a sample ago.
    assert!((edge_fraction(0.02, 0.97) - 0.6).abs() < 1e-5);
    // Exactly on the wrap: no time since.
    assert_eq!(edge_fraction(0.95, 0.0), 0.0);
}

/// A falling master gives the same synced wave as a rising one that wraps
/// at the same times.
#[test]
fn a_falling_master_syncs_as_a_rising_one() {
    let step = 0.023;
    let (mut up, mut down) = (Synced::new(), Synced::new());
    let (mut rise, mut fall) = (Phasor::new(), Phasor::new());
    let master = 0.007;
    fall.set(0.9999);
    let (mut previous_up, mut previous_down) = (rise.tick(master), fall.tick(-master));
    up.tick(Shape::Saw, step, None);
    down.tick(Shape::Saw, step, None);
    // The falling master starts just below 1, so it wraps at nearly the same
    // times as the rising one once it reaches 0.
    let mut matched = 0;
    for _ in 0..20_000 {
        let (now_up, now_down) = (rise.tick(master), fall.tick(-master));
        let edge_up = ((now_up - previous_up).abs() > 0.5).then(|| edge_fraction(previous_up, now_up));
        let edge_down = ((now_down - previous_down).abs() > 0.5).then(|| edge_fraction(previous_down, now_down));
        (previous_up, previous_down) = (now_up, now_down);
        if let (Some(a), Some(b)) = (edge_up, edge_down) {
            assert!((a - b).abs() < 0.02, "edges {a} and {b}");
            matched += 1;
        }
        up.tick(Shape::Saw, step, edge_up);
        down.tick(Shape::Saw, step, edge_down);
    }
    assert!(matched > 100, "{matched} edges matched");
}

/// A slave running backward restarts towards the end of its cycle.
#[test]
fn a_backward_slave_restarts_from_the_end() {
    let mut synced = Synced::new();
    synced.tick(Shape::Saw, -0.01, None);
    synced.tick(Shape::Saw, -0.01, None);
    let tick = synced.tick(Shape::Saw, -0.01, Some(0.5));
    assert!((synced.phase() - 0.995).abs() < 1e-12, "{}", synced.phase());
    assert!(tick.value > 0.9, "{}", tick.value);
}

/// The step correction removes the jump: the two sides differ by it as the
/// edge reaches the sample, and both parts vanish at the far ends.
#[test]
fn the_step_correction_cancels_the_jump() {
    let jump = 1.5;
    let at = step_edge(jump, 0.0);
    // Just after the edge the naive wave has jumped by `jump`, and the
    // correction takes `jump / 2` back off; the sample before carries none.
    assert_eq!(at.before, 0.0);
    assert!((at.after + 0.5 * jump).abs() < 1e-12);
    // An edge a whole sample before: the after part has gone, the before part
    // carries half the jump.
    let late = step_edge(jump, 1.0f64.next_down());
    assert!(late.after.abs() < 1e-12);
    assert!((late.before - 0.5 * jump).abs() < 1e-9);
}

/// The ramp correction is the integral of the step correction: equal on the
/// two sides at the edge, and zero a sample away.
#[test]
fn the_ramp_correction_is_continuous() {
    let bend = 2.0;
    let at = ramp_edge(bend, 0.0);
    assert!((at.after - bend / 6.0).abs() < 1e-12);
    assert_eq!(at.before, 0.0);
    let late = ramp_edge(bend, 1.0f64.next_down());
    assert!((late.before - bend / 6.0).abs() < 1e-9);
    assert!(late.after.abs() < 1e-12);
}

/// A master in step with the slave, both from 0, restarts the slave where it
/// would have wrapped anyway, so the wave is the unsynced one.
#[test]
fn a_master_in_step_changes_nothing() {
    let step = Phasor::step_for(500.0, RATE as f32);
    let (mut master, mut free, mut synced) = (Phasor::new(), Synced::new(), Synced::new());
    let mut previous = master.tick(step);
    free.tick(Shape::Saw, step, None);
    synced.tick(Shape::Saw, step, None);
    for i in 0..10_000 {
        let now = master.tick(step);
        let edge = ((now - previous).abs() > 0.5).then(|| edge_fraction(previous, now));
        previous = now;
        let (a, b) = (free.tick(Shape::Saw, step, None), synced.tick(Shape::Saw, step, edge));
        assert!(
            (a.value - b.value).abs() < 1e-3,
            "at {i}: {} against {}",
            a.value,
            b.value
        );
        assert!(b.before.abs() < 1e-3, "at {i}: before {}", b.before);
    }
}

/// A reset returns to the state of `new`.
#[test]
fn reset_is_new() {
    let mut synced = Synced::new();
    synced.tick(Shape::Triangle, 0.1, None);
    synced.tick(Shape::Triangle, 0.1, Some(0.3));
    synced.reset();
    assert_eq!(synced, Synced::new());
}
