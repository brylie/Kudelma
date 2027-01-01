//! `reset()` returns a module to its start, for every module (module test
//! harness, Reset returns a module to its start). Panic and a transport reset
//! rely on it, and the `Controller` calls it once after a module's first values
//! are set, so a module made with values other than its built-in ones does not
//! glide to them (live patching spec, rule 7).

use crate::common;

use common::transport_readers::plays_differently;
use common::{
    assert_plays, busy_each, busy_without_reset, fed, has_reset_input, in_part, in_parts, pulses, selector,
    setting_failure, settings, walk_value, walked_modules,
};
use kudelma_core::{MidiEvent, ModuleDescriptor, TransportSettings, input, param};
use kudelma_modules::{gate, lfo};
use kudelma_test::Harness;

/// A one-second harness for `descriptor` with every parameter away from its
/// default and a note left held across `reset()`, so MIDI Note's state is
/// tested.
fn harness(descriptor: &'static ModuleDescriptor, running: bool) -> Harness {
    let start = fed(Harness::new(descriptor).seconds(1.0), descriptor, 1);
    descriptor
        .param_keys()
        .fold(start, |h, key| h.param(key, walk_value(descriptor, key.spec())))
        .midi([MidiEvent::note_on(100, 0, 60, 100)])
        .transport(TransportSettings {
            running,
            ..TransportSettings::default()
        })
}

/// A busy signal on every input, each at its own frequency.
fn on_busy_inputs(harness: Harness, descriptor: &'static ModuleDescriptor) -> Harness {
    busy_each(harness, descriptor)
}

/// The one setting whose state `reset()` keeps: an LFO's wave in Time, which
/// lasts from a minute to days, goes on through a panic (panic.md, What panic
/// does; `lfo::tests::panic_leaves_a_wave_in_time_where_it_is`).
fn keeps_its_place(failure: &str) -> bool {
    failure.starts_with(&format!("rate_mode = 1: {}: ", lfo::LFO.id))
}

/// One message per failing setting ([`settings`]) of each DSP module in `ALL`, and of
/// the Buffer Reader with its audio (buffer-reader.md, rule 22), in part `part`
/// of them ([`in_part`]), naming its setting and module, on the harness
/// `build` makes. Only the modules that `takes`: a playing sweep leaves out
/// those that render as they do stopped (module-test-harness.md, "Playing
/// runs").
fn failing(
    part: usize,
    takes: fn(&ModuleDescriptor) -> bool,
    build: impl Fn(&'static ModuleDescriptor) -> Harness,
) -> Vec<String> {
    let cases = walked_modules()
        .filter(|descriptor| takes(descriptor))
        .flat_map(|descriptor| {
            settings(descriptor, |spec| walk_value(descriptor, spec)).map(move |option| (descriptor, option))
        });
    in_part(cases, part)
        .filter_map(|(descriptor, option)| {
            if option.is_none() {
                assert_plays(&build(descriptor), descriptor);
            }
            setting_failure(descriptor, option, || build(descriptor), Harness::check_reset)
        })
        .filter(|failure| !keeps_its_place(failure))
        .collect()
}

/// Panics with the IDs of every module in part `part` whose reset leaves
/// state, on the harness `build` makes.
fn check(part: usize, takes: fn(&ModuleDescriptor) -> bool, build: impl Fn(&'static ModuleDescriptor) -> Harness) {
    let failed = failing(part, takes, build);
    assert!(failed.is_empty(), "reset() leaves state in:\n{}", failed.join("\n"));
}

in_parts!(
    /// With a busy signal on every input, on a stopped transport.
    reset_clears_every_module_on_busy_inputs_when_stopped,
    |part| check(part, |_| true, |d| on_busy_inputs(harness(d, false), d))
);

in_parts!(
    /// Busy inputs, but for the reset input, which stays on its port default. A
    /// busy reset puts a module back by itself and hides what `reset()` leaves.
    reset_clears_every_module_without_busy_resets,
    |part| check(part, has_reset_input, |d| busy_without_reset(harness(d, false), d))
);

in_parts!(
    /// With a busy signal on every input, on a running transport, so state
    /// that only moves during playback is covered too.
    reset_clears_every_module_on_busy_inputs_when_playing,
    |part| check(
        part,
        |d| plays_differently(d, true),
        |d| on_busy_inputs(harness(d, true), d)
    )
);

in_parts!(
    /// With every input on its port default, on a stopped transport.
    reset_clears_every_module_on_default_inputs_when_stopped,
    |part| check(part, |_| true, |d| harness(d, false))
);

in_parts!(
    /// With every input on its port default, on a running transport, so a
    /// module also clears what it gathers from the bar phase and the play
    /// state.
    reset_clears_every_module_on_default_inputs_when_playing,
    |part| check(part, |d| plays_differently(d, false), |d| harness(d, true))
);

/// A Selector's reset goes back to the wait and the start of the picks, with a
/// different value on each input so a wrong pick shows.
#[test]
fn reset_clears_selector_picks_and_wait() {
    for mode in [0.0, 2.0] {
        selector(mode).check_reset();
    }
}

/// A clocked Euclidean rhythm's reset goes back to the wait, so its first clock
/// plays step 0 again.
#[test]
fn reset_clears_a_clocked_euclidean_rhythm() {
    Harness::new(&gate::EUCLID)
        .frames(2_000)
        .param(param!(gate::EUCLID, "source"), 1.0)
        .param(param!(gate::EUCLID, "steps"), 8.0)
        .param(param!(gate::EUCLID, "hits"), 3.0)
        .input(input!(gate::EUCLID, "clock"), pulses(500))
        .check_reset();
}
