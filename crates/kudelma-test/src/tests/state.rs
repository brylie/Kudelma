//! The copy and reset checks: what a module hands over, and what it clears.

use super::*;

/// A module that hands over all its state passes the copy check and says
/// it copied.
#[test]
fn a_module_that_copies_its_state_passes() {
    assert!(
        Harness::new(&COUNT)
            .frames(200)
            .param(param!(COUNT, "gain"), 2.0)
            .check_copy_state(100)
    );
}

/// A module with state that does not copy it fails, naming the frame.
#[test]
#[should_panic(expected = "test.count-no-copy: output `out` at frame 100")]
fn a_module_that_keeps_its_state_fails_the_copy_check() {
    Harness::new(&COUNT_NO_COPY).frames(200).check_copy_state(100);
}

/// A module whose `reset` clears its count and snaps its glide passes.
#[test]
fn a_reset_that_clears_and_snaps_passes() {
    Harness::new(&COUNT)
        .frames(200)
        .param(param!(COUNT, "gain"), 2.0)
        .check_reset();
}

/// A module that still glides after `reset` fails the reset check.
#[test]
#[should_panic(expected = "test.count-no-snap: output `out` at frame 1")]
fn a_reset_that_leaves_a_glide_fails() {
    Harness::new(&COUNT_NO_SNAP)
        .frames(200)
        .param(param!(COUNT_NO_SNAP, "gain"), 2.0)
        .check_reset();
}

/// A module that keeps what `process` changed fails the reset check, on the
/// first frame, which is what a player would hear after a panic.
#[test]
#[should_panic(expected = "test.count-no-clear: output `out` at frame 0")]
fn a_reset_that_keeps_state_fails() {
    Harness::new(&COUNT_NO_CLEAR).frames(200).check_reset();
}

/// The copy check names the block size, so a failure at one size is easy to
/// reproduce. Block size 1 runs first.
#[test]
#[should_panic(expected = "(block size 1, `copy_state_from` returned false)")]
fn the_copy_check_runs_at_block_size_one() {
    Harness::new(&COUNT_NO_COPY).frames(200).check_copy_state(100);
}

/// Passes one of its two inputs. Its copy takes the wrong one, which is the bug
/// the shared copy check missed with one signal on every input (#564).
#[derive(Clone)]
struct WrongRouteOnCopy {
    second: bool,
}

impl Module for WrongRouteOnCopy {
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let copied = kudelma_core::copy_state(self, other);
        self.second.toggle();
        copied
    }

    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([a, b], [out]) = io.split::<2, 1>();
        out.copy_from_slice(if self.second { b } else { a });
    }
}

/// The module for [`WrongRouteOnCopy`].
static WRONG_ROUTE: ModuleDescriptor = ModuleDescriptor {
    id: "test.wrong-route",
    version: 1,
    name: "Wrong Route",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Passes the wrong input after a copy.",
    inputs: &[port("a", SignalType::Modulation), port("b", SignalType::Modulation)],
    outputs: &[port("out", SignalType::Modulation)],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(WrongRouteOnCopy { second: false })),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

/// With one signal on every input, a wrong route gives the same output, so the
/// check passes the bug. This is why the shared checks give each input its own.
#[test]
fn one_signal_on_every_input_hides_a_wrong_route() {
    let harness = Harness::new(&WRONG_ROUTE)
        .frames(200)
        .input(input!(WRONG_ROUTE, "a"), Signal::phase(100.0))
        .input(input!(WRONG_ROUTE, "b"), Signal::phase(100.0));
    assert!(harness.check_copy_state(100));
}

/// With each input at its own frequency, the same bug fails.
#[test]
#[should_panic(expected = "test.wrong-route: output `out`")]
fn each_input_at_its_own_frequency_shows_a_wrong_route() {
    Harness::new(&WRONG_ROUTE)
        .frames(200)
        .input(input!(WRONG_ROUTE, "a"), Signal::phase(100.0))
        .input(input!(WRONG_ROUTE, "b"), Signal::phase(130.0))
        .check_copy_state(100);
}

/// The repeatable check passes for a module that copies the same way twice.
#[test]
fn a_repeatable_copy_passes() {
    Harness::new(&COUNT).frames(200).check_copy_state_repeatable(100);
}

/// The repeatable check fails when nothing was copied.
#[test]
#[should_panic(expected = "test.count-no-copy: `copy_state_from` returned false")]
fn a_repeatable_check_needs_a_copy() {
    Harness::new(&COUNT_NO_COPY)
        .frames(200)
        .check_copy_state_repeatable(100);
}
