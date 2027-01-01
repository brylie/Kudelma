//! What the sweeps over every module leave out, and the proof that each run
//! left out repeats one they keep (module-test-harness.md, "Playing runs"
//! and "Each choice runs separately").

use crate::common;

use common::transport_readers::{follows_transport, reads_transport_itself};
use common::{
    TABLE, choice_options, fed, in_part, in_parts, playing_short_bar, settings, walk_value, walked_modules, wave_each,
};
use kudelma_core::{MidiEvent, ModuleDescriptor, ParamKey, ParamSpec};
use kudelma_modules::logic;
use kudelma_test::{Harness, Render, Signal};

/// Frames in each render: past the bar wrap of [`playing_short_bar`], and
/// longer than the default delay time after the bad frames.
const FRAMES: usize = 12_923;

/// A busy wave at `hz` that turns bad for a while, as the sweeps' inputs do:
/// NaN, then each infinity, then the largest finite values.
fn rough(hz: f32) -> Signal {
    Signal::from_fn(move |frame| match frame {
        998..1_001 => f32::NAN,
        1_001..1_004 => f32::INFINITY,
        1_004..1_006 => f32::NEG_INFINITY,
        3_000..3_300 => f32::MAX,
        3_300..3_600 => f32::MIN,
        _ => 0.75 * (std::f32::consts::TAU * hz * frame as f32 / 48_000.0).sin(),
    })
}

/// The value the sweeps give a parameter where no option sets it: its
/// default, or with `turned` its [`walk_value`].
fn baseline(descriptor: &ModuleDescriptor, spec: &ParamSpec, turned: bool) -> f32 {
    if turned {
        walk_value(descriptor, spec)
    } else {
        spec.default
    }
}

/// Notes before, across, and after the bad frames, and one held to the end,
/// so a module that sounds only from MIDI plays too.
fn notes() -> [MidiEvent; 6] {
    [
        MidiEvent::note_on(100, 0, 60, 100),
        MidiEvent::note_on(1_000, 0, 67, 64),
        MidiEvent::from_bytes(2_000, &[0xE0, 0x00, 0x60]),
        MidiEvent::note_off(3_100, 0, 67),
        MidiEvent::note_off(6_000, 0, 60),
        MidiEvent::note_on(7_000, 0, 64, 90),
    ]
}

/// `descriptor` at its baseline, with [`notes`], stopped at the default tempo or playing the
/// short bar, on its port defaults or on [`rough`] waves.
fn harness(descriptor: &'static ModuleDescriptor, turned: bool, playing: bool, cables: bool) -> Harness {
    let harness = fed(Harness::new(descriptor).frames(FRAMES), descriptor, 2).midi(notes());
    let harness = if playing {
        harness.transport(playing_short_bar())
    } else {
        harness
    };
    let harness = descriptor
        .param_keys()
        .fold(harness, |h, key| h.param(key, baseline(descriptor, key.spec(), turned)));
    if cables {
        wave_each(harness, descriptor, rough)
    } else {
        harness
    }
}

/// True when two renders are the same, bit for bit.
fn same(a: &Render, b: &Render) -> bool {
    let bits = |render: &Render| -> Vec<Vec<u32>> {
        let samples = render.outputs().iter();
        samples.map(|out| out.iter().map(|y| y.to_bits()).collect()).collect()
    };
    bits(a) == bits(b)
}

/// Every option the sweeps leave out because its parameter is hidden at the
/// baseline.
fn hidden_options() -> impl Iterator<Item = (&'static ModuleDescriptor, bool, ParamKey, f32)> {
    walked_modules()
        .flat_map(|descriptor| [(descriptor, false), (descriptor, true)])
        .flat_map(|(descriptor, turned)| {
            let of = move |spec: &ParamSpec| baseline(descriptor, spec, turned);
            let values: Vec<f32> = descriptor.params.iter().map(of).collect();
            choice_options(descriptor, of)
                .into_iter()
                .filter(move |(key, _)| !descriptor.is_shown(key.index(), &values))
                .map(move |(key, value)| (descriptor, turned, key, value))
        })
}

in_parts!(
    /// An option of a hidden parameter renders what the baseline does, on port
    /// defaults while playing and on bad and huge inputs, so the sweeps need
    /// not run it. A failure here means that the module reads a parameter its
    /// panel hides.
    a_hidden_option_repeats_the_baseline,
    |part| {
        for (descriptor, turned, key, value) in in_part(hidden_options(), part) {
            for (playing, cables) in [(true, false), (true, true)] {
                let build = || harness(descriptor, turned, playing, cables);
                assert!(
                    same(&build().render(), &build().param(key, value).render()),
                    "{}: `{}` is hidden, but {value} changes the output (turned {turned}, cables {cables})",
                    descriptor.id,
                    key.name()
                );
            }
        }
    }
);

/// There are hidden options, so the test above checks something.
#[test]
fn some_options_are_hidden() {
    assert!(hidden_options().count() > 100);
}

in_parts!(
    /// A module that follows the transport only through port defaults renders the
    /// same stopped and playing once each input has a cable, at any tempo, so the
    /// playing sweeps on busy inputs leave it out.
    a_cable_in_every_input_hides_the_transport,
    |part| {
        let followers = walked_modules().filter(|d| follows_transport(d) && !reads_transport_itself(d));
        let cases = followers.flat_map(|descriptor| {
            [false, true].into_iter().flat_map(move |turned| {
                settings(descriptor, move |spec| baseline(descriptor, spec, turned))
                    .map(move |option| (descriptor, turned, option))
            })
        });
        for (descriptor, turned, option) in in_part(cases, part) {
            let render = |playing| {
                let harness = harness(descriptor, turned, playing, true);
                match option {
                    Some((key, value)) => harness.param(key, value),
                    None => harness,
                }
                .render()
            };
            assert!(
                same(&render(false), &render(true)),
                "{}: reads the transport with a cable in every input (turned {turned}, {option:?})",
                descriptor.id
            );
        }
    }
);

/// The sweeps still run every shown choice parameter of every module, and every
/// option of every list: all the options of a parameter outside a table, and
/// between them the cells of a table run each option too.
#[test]
fn the_settings_run_every_shown_parameter_and_every_option() {
    for descriptor in walked_modules() {
        for turned in [false, true] {
            let of = |spec: &ParamSpec| baseline(descriptor, spec, turned);
            let values: Vec<f32> = descriptor.params.iter().map(of).collect();
            let run: Vec<(ParamKey, f32)> = settings(descriptor, of).flatten().collect();
            let shown: Vec<(ParamKey, f32)> = choice_options(descriptor, of)
                .into_iter()
                .filter(|(key, _)| descriptor.is_shown(key.index(), &values))
                .collect();
            for &(key, value) in &shown {
                let list = key.spec().options.choices;
                let mut like: Vec<ParamKey> = shown.iter().map(|&(other, _)| other).collect();
                like.dedup();
                like.retain(|other| other.spec().options.choices == list);
                let what = format!("{} `{}` = {value}, turned {turned}", descriptor.id, key.name());
                assert!(run.iter().any(|&(of, _)| of == key), "{what}: the parameter never runs");
                let exact = run.contains(&(key, value));
                let in_table = run.iter().any(|&(of, v)| like.contains(&of) && v == value);
                assert!(
                    exact || like.len() >= TABLE && in_table,
                    "{what}: the option never runs"
                );
            }
            assert!(run.iter().all(|option| shown.contains(option)), "{}", descriptor.id);
        }
    }
}

/// State Machine has 32 moves of 9 choices. The sweeps run the 8 others of
/// its first move and one of each other move, not all 256. It is the only
/// module with a table: another one is a choice to make, not a side effect.
#[test]
fn state_machine_is_the_only_table() {
    let runs = settings(&logic::STATE_MACHINE, |spec| spec.default).count();
    assert_eq!(runs, 1 + 8 + 31);
    for descriptor in walked_modules().filter(|d| d.id != logic::STATE_MACHINE.id) {
        let values: Vec<f32> = descriptor.params.iter().map(|spec| spec.default).collect();
        let options = choice_options(descriptor, |spec| spec.default);
        let shown = options
            .iter()
            .filter(|(key, _)| descriptor.is_shown(key.index(), &values));
        let runs = settings(descriptor, |spec| spec.default).count();
        assert_eq!(runs, 1 + shown.count(), "{}", descriptor.id);
    }
}
