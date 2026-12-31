//! The checks after a huge value on one input, or on every input.

use super::*;

/// A phase counted from its value at the last rising edge of `reset`. With
/// `wraps` off, it stores the input as it comes, as a phase module once did: a huge
/// stored value leaves no fraction in later ones (#552).
#[derive(Clone)]
struct PhaseOffset {
    wraps: bool,
    offset: f32,
    reset: kudelma_core::signal::EdgeDetector,
}

impl Module for PhaseOffset {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([phase, reset], [out]) = io.split::<2, 1>();
        for ((out, &phase), &reset) in out.iter_mut().zip(phase).zip(reset) {
            let phase = if self.wraps { phase - phase.floor() } else { phase };
            if self.reset.rising(reset) {
                self.offset = phase;
            }
            let x = phase - self.offset;
            *out = x - x.floor();
        }
    }
}

/// A [`PhaseOffset`] descriptor that wraps its input or not.
macro_rules! phase_offset {
    ($name:ident, $id:literal, $wraps:literal) => {
        static $name: ModuleDescriptor = ModuleDescriptor {
            id: $id,
            version: 1,
            name: "Phase Offset",
            category: "Test",
            family: kudelma_core::Family::Interface,
            description: "Counts a phase from the last reset.",
            inputs: &[port("phase", SignalType::Phase), port("reset", SignalType::Gate)],
            outputs: &[port("phase", SignalType::Phase)],
            params: &[],
            role: ModuleRole::Dsp(|_| {
                Box::new(PhaseOffset {
                    wraps: $wraps,
                    offset: 0.0,
                    reset: kudelma_core::signal::EdgeDetector::new(),
                })
            }),
            panel: kudelma_core::Panel::EMPTY,
            displays: &[],
            data: &[],
            roles: &[],
        };
    };
}

phase_offset!(PHASE_OFFSET, "test.phase-offset", true);

phase_offset!(STICKY_OFFSET, "test.sticky-offset", false);

/// A harness for a phase offset module on the extreme check's slow signal.
fn on_extreme_busy(descriptor: &'static ModuleDescriptor) -> Harness {
    let [phase, reset] = [PHASE_OFFSET_PHASE, PHASE_OFFSET_RESET].map(|index| input_at(descriptor, index));
    Harness::new(descriptor)
        .frames(EXTREME_RENDER)
        .input(phase, Signal::extreme_busy())
        .input(reset, Signal::extreme_busy())
}

/// The phase input of both phase offset modules, which share their ports.
const PHASE_OFFSET_PHASE: usize = input_index!(PHASE_OFFSET, "phase");

/// The reset input of both phase offset modules.
const PHASE_OFFSET_RESET: usize = input_index!(PHASE_OFFSET, "reset");

/// A module that keeps a captured phase small passes, though its offset differs
/// from a clean render's: the phase moves at the same speed.
#[test]
fn a_wrapped_capture_passes_the_extreme_check() {
    on_extreme_busy(&PHASE_OFFSET).check_extreme_recovery();
}

/// The first bug found in a phase reset (#531): subtracting a huge value of the other
/// sign overflows, and wrapping it gives NaN. A hold of one sign misses this,
/// because the stored value and the input cancel.
#[test]
#[should_panic(expected = "not finite")]
fn a_stored_huge_value_that_overflows_fails_the_extreme_check() {
    on_extreme_busy(&STICKY_OFFSET).check_extreme_stays_bounded_on(input!(STICKY_OFFSET, "phase"));
}

/// The second bug found in a phase reset (#531): after a huge capture, ordinary inputs
/// lose their fraction, so the output stops moving. Its values stay inside 0 to
/// 1, so only the comparison sees this, which needs the next edge to come after
/// it. The stored `f32::MAX` is held for the first pass, which has no overflow.
#[test]
#[should_panic(expected = "after 3.4028235e38 then 3.4028235e38 on input `phase`, output `phase`")]
fn a_stored_huge_value_that_loses_the_fraction_fails_the_extreme_check() {
    on_extreme_busy(&STICKY_OFFSET).check_extreme_recovery();
}

/// The check for one input looks at that input only, so a fault on another stays
/// out of it. The sticky module's faults are on `phase`.
#[test]
fn the_check_for_one_input_leaves_the_others_alone() {
    on_extreme_busy(&STICKY_OFFSET).check_extreme_recovery_on(input!(STICKY_OFFSET, "reset"));
}

/// An input of another module type fails: a key names one module's port
/// (ADR-0080).
#[test]
#[should_panic(expected = "test.phase-offset: the input key belongs to `test.sticky-offset`")]
fn the_check_for_one_input_needs_an_input_of_the_module() {
    on_extreme_busy(&PHASE_OFFSET).check_extreme_recovery_on(input!(STICKY_OFFSET, "phase"));
}

/// A render too short to show the next edge fails, so the check cannot be
/// shortened by accident.
#[test]
#[should_panic(expected = "the extreme check needs 48000")]
fn the_extreme_check_needs_its_whole_render() {
    Harness::new(&PHASE_OFFSET).frames(1_000).check_extreme_recovery();
}

/// A module with an output and no inputs.
static NO_INPUTS: ModuleDescriptor = ModuleDescriptor {
    id: "test.no-inputs",
    version: 1,
    name: "No Inputs",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Has no inputs.",
    inputs: &[],
    outputs: &[port("out", SignalType::Modulation)],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(Silent)),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

/// Writes silence, which is what a new output buffer holds.
#[derive(Clone)]
struct Silent;

impl Module for Silent {
    fn process(&mut self, _: &ProcessContext<'_>, _: &mut PortIo<'_>) {}
}

/// A harness for [`Product`] on the extreme check's slow signal.
fn product() -> Harness {
    Harness::new(&PRODUCT)
        .frames(EXTREME_RENDER)
        .input(input!(PRODUCT, "a"), Signal::extreme_busy())
        .input(input!(PRODUCT, "b"), Signal::extreme_busy())
}

/// One huge input at a time stays finite here, which is the gap #575 closes.
#[test]
fn a_product_passes_with_one_huge_input_at_a_time() {
    product().check_extreme_recovery();
}

/// Both inputs huge overflow, and the failure says every input took the value.
#[test]
#[should_panic(expected = "test.product: after 3.4028235e38 then 3.4028235e38 on every input at once, output `out`")]
fn a_product_that_overflows_fails_with_every_input_huge() {
    product().check_extreme_recovery_all();
}

/// Each level of the all-input check looks for the overflow.
#[test]
#[should_panic(expected = "not finite")]
fn the_finite_level_sees_an_overflow_with_every_input_huge() {
    product().check_extreme_finite_all();
}

/// Each of the other all-input levels sees it too.
#[test]
#[should_panic(expected = "not finite")]
fn the_bounded_level_sees_an_overflow_with_every_input_huge() {
    product().check_extreme_stays_bounded_all();
}

/// A module with no inputs has nothing to send a huge value to, so it passes.
#[test]
fn the_all_input_check_passes_a_module_with_no_inputs() {
    Harness::new(&NO_INPUTS)
        .frames(EXTREME_RENDER)
        .check_extreme_recovery_all();
}

/// A harness that stores a huge input on one edge, and never again. The
/// edge, at 25 ms (frame 1200), falls inside the hold of the extreme value.
fn capture_once() -> Harness {
    Harness::new(&UNGUARDED_CAPTURE)
        .frames(EXTREME_RENDER)
        .input(input!(UNGUARDED_CAPTURE, "trigger"), Signal::gate(0.025, 0.03))
}

/// A value held for good stays finite, so the finite level passes it. That level
/// is for a module with its parameters turned up, which may ring for a long time.
#[test]
fn the_finite_level_allows_a_value_that_stays_huge() {
    capture_once().check_extreme_finite();
}

/// The bounded level refuses the same value.
#[test]
#[should_panic(expected = "it stayed huge")]
fn the_bounded_level_refuses_a_value_that_stays_huge() {
    capture_once().check_extreme_stays_bounded_on(input!(UNGUARDED_CAPTURE, "in"));
}

// The settling time ends before the next edge, or nothing is compared.
const _: () = assert!(EXTREME_START + EXTREME_FRAMES + EXTREME_SETTLE < EXTREME_NEXT_EDGE);

/// Holding the value across the edge is what makes a capture see it: the wave
/// must rise inside the hold, and the second rise must come after the settling.
#[test]
fn the_extreme_timing_covers_the_edges() {
    let wave = Signal::extreme_busy().render(EXTREME_RENDER, DEFAULT_SAMPLE_RATE);
    let edges = rises(&wave);
    assert_eq!(edges.len(), 2, "{edges:?}");
    assert!((EXTREME_START..EXTREME_FLIP).contains(&edges[0]), "{edges:?}");
    assert!(wave[EXTREME_START] <= kudelma_core::signal::GATE_HIGH);
    assert_eq!(edges[1], EXTREME_NEXT_EDGE);
}
