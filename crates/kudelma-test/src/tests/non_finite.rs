//! The recovery check after a NaN or an infinity on an input.

use super::*;

/// Sums its input forever: keeps any NaN it is given. Wrong on purpose.
static SUM: ModuleDescriptor = ModuleDescriptor {
    id: "test.sum",
    version: 1,
    name: "Sum",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Keeps a running sum.",
    inputs: &[port("in", SignalType::Modulation)],
    outputs: &[port("out", SignalType::Modulation)],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(Sum(0.0))),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

/// The running sum of [`SUM`].
struct Sum(f32);

impl Module for Sum {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([input], [out]) = io.split::<1, 1>();
        for (out, &x) in out.iter_mut().zip(input) {
            self.0 += x;
            *out = self.0;
        }
    }
}

/// A module that keeps a NaN in its state fails, naming the input, the
/// value, and the output.
#[test]
#[should_panic(expected = "test.sum: after NaN on input `in` (frames 998 to 1005), output `out` is still NaN")]
fn a_module_that_keeps_a_non_finite_input_fails() {
    Harness::new(&SUM).frames(2_000).check_non_finite_recovery();
}

/// A module with no state passes: its output is finite again as soon as
/// the input is. Unconnected inputs are checked too.
#[test]
fn a_module_without_state_recovers() {
    Harness::new(&ECHO).frames(2_000).check_non_finite_recovery();
    ramp(0.0).frames(2_000).check_non_finite_recovery();
}

/// The render must be long enough to show recovery.
#[test]
#[should_panic(expected = "but the non-finite check needs more than 1486")]
fn a_short_render_cannot_show_recovery() {
    Harness::new(&ECHO).frames(1_000).check_non_finite_recovery();
}

/// The recovery window is 10 ms at any sample rate, so a render at 96 kHz
/// needs 960 recovery frames, not 480.
#[test]
#[should_panic(expected = "but the non-finite check needs more than 1966")]
fn the_recovery_window_scales_with_the_sample_rate() {
    Harness::new(&ECHO)
        .sample_rate(96_000.0)
        .frames(1_900)
        .check_non_finite_recovery();
}

/// A harness for a capture module on the non-finite check's signal.
fn on_non_finite_busy(descriptor: &'static ModuleDescriptor) -> Harness {
    let [input, trigger] = [CAPTURE_IN, CAPTURE_TRIGGER].map(|index| input_at(descriptor, index));
    Harness::new(descriptor)
        .frames(4_000)
        .input(input, Signal::non_finite_busy())
        .input(trigger, Signal::non_finite_busy())
}

/// The audio input of both capture modules, which share their ports.
const CAPTURE_IN: usize = input_index!(GUARDED_CAPTURE, "in");

/// The trigger input of both capture modules.
const CAPTURE_TRIGGER: usize = input_index!(GUARDED_CAPTURE, "trigger");

/// A module that stores a bad input on another input's edge fails, which is the
/// gap #564 closes. The bad frames must cover the edge for this to show.
#[test]
#[should_panic(expected = "test.unguarded-capture: after NaN on input `in`")]
fn a_module_that_stores_a_bad_input_on_a_trigger_fails() {
    on_non_finite_busy(&UNGUARDED_CAPTURE).check_non_finite_recovery();
}

/// The check's timing holds at the rates up to its limit, and not above it: at 96
/// kHz the next edge overwrites the bad value before the recovery time ends, so
/// this module passes. The spec lists this as a known limit.
#[test]
fn the_non_finite_signal_covers_rates_below_its_limit() {
    let check = |rate: f32| {
        let harness = on_non_finite_busy(&UNGUARDED_CAPTURE).sample_rate(rate);
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| harness.check_non_finite_recovery())).is_err()
    };
    assert!(check(44_100.0));
    assert!(check(88_200.0));
    assert!(
        !check(96_000.0),
        "the limit moved, so update the spec and the signal's comment"
    );
}

/// With the guard, the same module passes.
#[test]
fn a_module_that_guards_what_it_stores_passes() {
    on_non_finite_busy(&GUARDED_CAPTURE).check_non_finite_recovery();
}

// The recovery time ends before the next edge, or the edge could hide a bad
// value. 480 frames is RECOVERY_SECONDS at 48 kHz.
const _: () = assert!(BAD_START <= BAD_EDGE && BAD_EDGE < BAD_START + BAD_FRAMES);

const _: () = assert!(BAD_START + BAD_FRAMES + 480 < BAD_NEXT_EDGE);

/// The wave must rise inside the bad frames, and rise again after the recovery.
#[test]
fn the_non_finite_timing_covers_the_edges() {
    let wave = Signal::non_finite_busy().render(BAD_NEXT_EDGE + 1, DEFAULT_SAMPLE_RATE);
    assert_eq!(rises(&wave), [42, BAD_EDGE, BAD_NEXT_EDGE]);
}
