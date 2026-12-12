//! Reference renders of the logic set's modules.

use super::*;

#[test]
fn divide() {
    // A trigger every 10 ms, divided by 3 with offset 0, reset at 55 ms.
    let render = Harness::new(&logic::DIVIDE)
        .seconds(0.1)
        .input(
            "clock",
            Signal::from_fn(|frame| if frame % 480 == 0 { 1.0 } else { 0.0 }),
        )
        .input("reset", Signal::gate(0.055, 0.056))
        .param("division", 3.0)
        .param("offset", 0.0)
        .check(reference!("divide"));
    let fired: Vec<usize> = render
        .output("trigger")
        .iter()
        .enumerate()
        .filter(|&(_, &value)| value == 1.0)
        .map(|(frame, _)| frame / 480 + 1)
        .collect();
    // The first trigger fires, then every third: 1 and 4. The reset falls
    // before trigger 7, which is then the first again, so 7 and 10 fire.
    assert_eq!(fired, [1, 4, 7, 10]);
}

/// Reference render for `loom.clock.counter`: three steps, with a reset on a
/// trigger's frame and one between triggers.
#[test]
fn counter() {
    Harness::new(&logic::COUNTER)
        .frames(2_400)
        .param("steps", 3.0)
        .input(
            "clock",
            Signal::from_fn(|frame| trigger(frame >= 100 && frame % 100 < 10)),
        )
        .input(
            "reset",
            Signal::from_fn(|frame| trigger([1_100, 1_650].contains(&frame))),
        )
        .check(reference!("counter"));
}

/// Reference render for `loom.gate.step-select`: five steps on a phase, with
/// enable low for a while.
#[test]
fn step_select() {
    Harness::new(&logic::STEP_SELECT)
        .seconds(0.05)
        .param("steps", 5.0)
        .input("phase", Signal::phase(60.0))
        .input(
            "enable",
            Signal::from_fn(|frame| trigger(!(900..1_300).contains(&frame))),
        )
        .check(reference!("step_select"));
}

/// Reference render for `loom.logic.compare`: a ramp against 0.5.
#[test]
fn compare() {
    Harness::new(&logic::COMPARE)
        .seconds(0.02)
        .input("a", ramp())
        .input("b", Signal::constant(0.5))
        .param("hysteresis", 0.1)
        .check(reference!("compare"));
}

/// Reference render for `loom.logic.compare` in Window: a ramp against a
/// window of half-width 0.2 around 0.5, with hysteresis.
#[test]
fn compare_window() {
    Harness::new(&logic::COMPARE)
        .seconds(0.02)
        .input("a", ramp())
        .input("b", Signal::constant(0.5))
        .param("mode", 3.0)
        .param("width", 0.2)
        .param("hysteresis", 0.05)
        .check(reference!("compare_window"));
}

/// Reference render for `loom.logic.compare` in Rises and in Falls: a noisy
/// triangle against 0.5 with a hysteresis wider than the noise gives one
/// pulse per crossing, at 0.5.
#[test]
fn compare_edges() {
    for (mode, name) in [(4.0, reference!("compare_rises")), (5.0, reference!("compare_falls"))] {
        Harness::new(&logic::COMPARE)
            .seconds(0.06)
            .input("a", noisy_triangle())
            .input("b", Signal::constant(0.5))
            .param("mode", mode)
            .param("hysteresis", 0.1)
            .check(name);
    }
}

/// Reference render for `loom.logic.logic`: Xor of two gates, inverted.
#[test]
fn logic_gates() {
    Harness::new(&logic::LOGIC)
        .seconds(0.02)
        .input("in1", Signal::gate(0.0, 0.01))
        .input("in2", Signal::gate(0.005, 0.015))
        .param("mode", 2.0)
        .param("invert", 1.0)
        .check(reference!("logic"));
}

/// Reference render for `loom.logic.memory`: toggle mode.
#[test]
fn memory() {
    Harness::new(&logic::MEMORY)
        .seconds(0.04)
        .input("a", Signal::gate(0.005, 0.007))
        .input("b", Signal::gate(0.03, 0.032))
        .param("mode", 1.0)
        .check(reference!("memory"));
}

/// Reference render for `loom.logic.shift-register` in Gates mode: a loop of
/// 5 stages with a 30 % chance of change, clocked every 2 ms.
#[test]
fn shift_register_loop() {
    let harness = Harness::new(&logic::SHIFT_REGISTER)
        .seconds(0.1)
        .param("length", 5.0)
        .param("change", 0.3)
        .param("seed", 9.0)
        .input("clock", Signal::from_fn(|frame| trigger(frame % 96 < 48)));
    harness.check_reset();
    // A seeded module starts its stream again on a copy (stereo.md, rule 27).
    harness.check_copy_state_repeatable(1_000);
    harness.check(reference!("shift_register_loop"));
}

/// Reference render for `loom.logic.shift-register` in Values mode, fed from
/// a slow sine: each stage holds the sine one clock later than the stage
/// before.
#[test]
fn shift_register_values() {
    let harness = Harness::new(&logic::SHIFT_REGISTER)
        .seconds(0.1)
        .param("mode", 1.0)
        .param("source", 1.0)
        .input("in", Signal::from_fn(|frame| (frame as f32 * 0.002).sin()))
        .input("clock", Signal::from_fn(|frame| trigger(frame % 240 < 120)));
    harness.check_reset();
    // A seeded module starts its stream again on a copy (stereo.md, rule 27).
    harness.check_copy_state_repeatable(1_000);
    harness.check(reference!("shift_register_values"));
}

/// Reference render for `loom.logic.state-machine`: event 1 steps through 3
/// states, event 2 jumps from State 1 to State 3, and a reset comes late.
#[test]
fn state_machine() {
    let harness = Harness::new(&logic::STATE_MACHINE)
        .seconds(0.1)
        .param("states", 3.0)
        .param("state1_event2", 3.0)
        .input("event1", Signal::from_fn(|frame| trigger(frame % 480 == 10)))
        .input("event2", Signal::from_fn(|frame| trigger(frame % 1_440 == 250)))
        .input("reset", Signal::from_fn(|frame| trigger(frame == 4_000)));
    harness.check_reset();
    assert!(harness.check_copy_state(1_000));
    harness.check(reference!("state_machine"));
}

/// Reference render for `loom.logic.value-stack`: a slow sine pushed on one
/// clock and popped on another, as a Queue of 4, with a clear part way.
#[test]
fn value_stack() {
    Harness::new(&logic::VALUE_STACK)
        .frames(2_400)
        .param("size", 4.0)
        .input("in", Signal::from_fn(|frame| (frame as f32 * 0.004).sin()))
        .input("push", Signal::from_fn(|frame| trigger(frame % 60 < 5)))
        .input("pop", Signal::from_fn(|frame| trigger(frame >= 400 && frame % 90 < 5)))
        .input("clear", Signal::from_fn(|frame| trigger(frame == 1_500)))
        .check(reference!("value_stack"));
}

/// Reference renders for `loom.logic.to-bits` and `loom.logic.from-bits`: a
/// ramp to 5 bits, and five square waves of different rates back to a number.
#[test]
fn bits() {
    Harness::new(&logic::TO_BITS)
        .frames(2_400)
        .param("bits", 5.0)
        .input("in", Signal::from_fn(|frame| frame as f32 / 2_000.0 - 0.1))
        .check(reference!("to_bits"));
    let mut harness = Harness::new(&logic::FROM_BITS).frames(2_400).param("bits", 5.0);
    for (bit, name) in ["bit1", "bit2", "bit3", "bit4", "bit5"].into_iter().enumerate() {
        let period = 40 << bit;
        harness = harness.input(
            name,
            Signal::from_fn(move |frame| trigger(frame % period >= period / 2)),
        );
    }
    harness.check(reference!("from_bits"));
}
