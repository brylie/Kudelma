//! Every port of every module does something: an output that never moves, or
//! an input that changes nothing, makes a player look for a fault
//! (`docs/design/p1-modules.md`, Rules for all modules here, rule 8).
//!
//! Each module plays in many cases: each of its choices, its numbers at their
//! defaults, moved, and at their maximum, on several kinds of signal. A port
//! that shows no work in any case is on a list here with the reason, or the
//! check fails.

use crate::common;

use common::{busy, every_setting, fed, in_part, in_parts, playing_short_bar, walk_value};
use kudelma_core::{
    Channels, Chord, ChordEntry, ChordRoot, ChordShape, InputKey, Lane, MidiEvent, ModuleDescriptor, ModuleRole,
    NoteName, OutputKey, ParamKey, Pattern, SlotData, Step, data, param,
};
use kudelma_modules::{logic, note, phase, seq};
use kudelma_test::{Harness, Render, Signal};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::f32::consts::TAU;
use std::sync::Arc;

mod choices;
mod lists;
use lists::{IDLE_INPUTS, OF_THE_ENGINE, REPEATS, STILL_OUTPUTS};

/// How long each case plays: two bars of [`playing_short_bar`] and a little.
const FRAMES: usize = 24_000;

/// What the inputs with a cable get. Each gets a signal of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Feed {
    /// Slow waves from 0.05 to 0.95.
    Slow,
    /// Waves at audio rate, on both sides of 0.
    Fast,
    /// Ramps from 0 to 1, which jump back: a phase, and a gate too.
    Ramp,
}

/// Which inputs have a cable.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cabled {
    /// All.
    All,
    /// All but a phase and a reset, which then follow the transport.
    ButTransport,
    /// None.
    None,
}

/// Where the numbers stand.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Numbers {
    Default,
    Moved,
    Most,
}

/// One way to play a module.
#[derive(Debug, Clone, Copy)]
struct Case {
    feed: Feed,
    cabled: Cabled,
    numbers: Numbers,
    /// One choice that is not the default.
    option: Option<(ParamKey, f32)>,
}

/// The signal of input `index`, voice or side `voice`. Each is worked out once in a
/// test, as a module is played with the same few signals hundreds of times.
fn signal(feed: Feed, index: usize, voice: usize) -> Signal {
    thread_local! {
        static PLAYED: RefCell<HashMap<(Feed, usize, usize), Vec<f32>>> = RefCell::default();
    }
    PLAYED.with_borrow_mut(|played| {
        let samples = played
            .entry((feed, index, voice))
            .or_insert_with(|| wave(feed, index, voice).render(FRAMES, common::SAMPLE_RATE));
        Signal::samples(samples.clone())
    })
}

/// The wave behind [`signal`].
fn wave(feed: Feed, index: usize, voice: usize) -> Signal {
    let at = index as f32 * 1.37 + voice as f32 * 0.41;
    let turns = move |frame: usize, hz: f32| frame as f32 * hz / common::SAMPLE_RATE + at;
    match feed {
        Feed::Slow => Signal::from_fn(move |frame| 0.5 + 0.45 * (TAU * turns(frame, 7.0 + at * 3.0)).sin()),
        Feed::Fast => busy(97.0 + at * 13.0),
        Feed::Ramp => Signal::from_fn(move |frame| turns(frame, 5.0 + at * 2.0).fract()),
    }
}

/// `harness` with the signal of `index` in input `key`.
fn cable(harness: Harness, key: InputKey, feed: Feed, index: usize) -> Harness {
    let of = |count: usize| (0..count).map(|voice| signal(feed, index, voice)).collect();
    match key.spec().channels {
        Channels::Voices => harness.bundle_input(key, of(8)),
        Channels::Stereo => harness.stereo_input(key, [signal(feed, index, 0), signal(feed, index, 1)]),
        _ => harness.input(key, signal(feed, index, 0)),
    }
}

/// Where a case holds the number `key`, or `None` for its default.
fn number(key: ParamKey, numbers: Numbers) -> Option<f32> {
    // Another channel hears no note, and a unison as wide as the voices has
    // no voice to choose.
    if !key.spec().options.choices.is_empty() || matches!(key.name(), "channel" | "unison") {
        return None;
    }
    match numbers {
        Numbers::Default => None,
        // At the same number as Divide, a count of cycles would not show.
        Numbers::Moved if key == param!(phase::SCALE, "multiply") => None,
        // A store that fills, and a span and a tile that end, within a case.
        Numbers::Moved if key == param!(logic::VALUE_STACK, "size") => Some(1.0),
        Numbers::Moved if key == param!(phase::SPAN, "bars") => Some(2.0),
        Numbers::Moved if key == param!(seq::PHRASE_SEQUENCER, "stop_count") => Some(1.0),
        Numbers::Moved => Some(walk_value(key.descriptor(), key.spec())),
        Numbers::Most => Some(key.spec().max),
    }
}

/// `descriptor` in `case`, with no cable yet.
fn uncabled(descriptor: &'static ModuleDescriptor, case: Case) -> Harness {
    // The second of three copies, so what differs between voices shows.
    let harness = Harness::new(descriptor)
        .voice(2, 3)
        .frames(FRAMES)
        .transport(playing_short_bar());
    // Room for more than one note, and fewer than play, so one gives way.
    let small = case.numbers == Numbers::Moved && matches!(descriptor.role, ModuleRole::Notes(_));
    let harness = if small { harness.output_voices(3) } else { harness };
    let harness = fed(harness, descriptor, 1).midi(messages());
    let harness = if descriptor.id == note::CHORD_SEQUENCER.id {
        harness.data(data!(note::CHORD_SEQUENCER, "chords"), chords())
    } else if descriptor.id == seq::LANES.id {
        harness.data(data!(seq::LANES, "pattern"), rows())
    } else {
        harness
    };
    let harness = descriptor
        .param_keys()
        .filter_map(|key| number(key, case.numbers).map(|value| (key, value)))
        .fold(harness, |h, (key, value)| h.param(key, value));
    match case.option {
        Some((key, value)) => harness.param(key, value),
        None => harness,
    }
}

/// Four chords, one a step.
fn chords() -> SlotData {
    let steps = [("C", "major"), ("A", "minor"), ("F", "major"), ("G", "7")].map(|(root, shape)| {
        Some(ChordEntry::Chord(Chord {
            root: ChordRoot::Name(NoteName::parse(root).unwrap()),
            shape: ChordShape::parse(shape).unwrap(),
            inversion: None,
            octave_spread: None,
        }))
    });
    SlotData::Pattern(Arc::new(Pattern::new(vec![Lane::Chords(steps.into())], Vec::new()).0))
}

/// Four rows of steps on and off, with values and accents.
fn rows() -> SlotData {
    let row = |row: usize| {
        let step = |step: usize| Step {
            on: !(step + row).is_multiple_of(3),
            value: ((step * 5 + row) % 8) as f32 / 8.0,
            accent: step.is_multiple_of(2),
            ..Step::DEFAULT
        };
        Lane::Steps((0..8).map(step).collect())
    };
    SlotData::Pattern(Arc::new(Pattern::new((0..4).map(row).collect(), Vec::new()).0))
}

/// Five keys that overlap, with a pressure, a timbre, and a controller each.
fn messages() -> Vec<MidiEvent> {
    (0..5_u8)
        .flat_map(|k| {
            let at = u32::from(k) * 1_500 + 500;
            [
                MidiEvent::note_on(at, 0, 60 + k * 3, 40 + k * 15),
                MidiEvent::control_change(at + 200, 0, 74, 30 + k * 10),
                MidiEvent::control_change(at + 200, 0, 1, 30 + k * 10),
                MidiEvent::channel_pressure(at + 300, 0, 20 + k * 10),
                MidiEvent::note_off(at + 9_000, 0, 60 + k * 3),
            ]
        })
        .collect()
}

/// Every case of `descriptor`. The ones at the defaults come first, with every signal and
/// cabling, then each choice at the moved numbers: a port that waits for one of them shows its work early, and
/// the walk ends when every port has.
fn cases(descriptor: &'static ModuleDescriptor) -> Vec<Case> {
    let mut cases = Vec::new();
    for feed in [Feed::Slow, Feed::Ramp, Feed::Fast] {
        for cabled in [Cabled::All, Cabled::ButTransport, Cabled::None] {
            for option in every_setting(descriptor, |spec| spec.default) {
                for numbers in [Numbers::Moved, Numbers::Default, Numbers::Most] {
                    cases.push(Case {
                        feed,
                        cabled,
                        numbers,
                        option,
                    });
                }
            }
        }
    }
    cases.sort_by_key(|case| (case.option.is_some(), case.numbers != Numbers::Moved));
    cases
}

/// Whether two renders differ in a sample.
fn differ(a: &Render, b: &Render) -> bool {
    let mut pairs = a.outputs().iter().zip(b.outputs());
    pairs.any(|(a, b)| a.iter().zip(b).any(|(a, b)| a.to_bits() != b.to_bits()))
}

/// The ports that showed no work in any case.
#[derive(Debug, Default)]
struct Idle {
    /// The outputs with one value at every frame of every case.
    still: BTreeSet<usize>,
    /// The inputs that changed no output.
    inputs: BTreeSet<usize>,
    /// The outputs that are an input again, as `(output, input)`.
    repeats: BTreeSet<(usize, usize)>,
}

/// Plays `descriptor` in its cases until each port has shown some work, but
/// for the ones on a list, which would take every case.
fn idle(descriptor: &'static ModuleDescriptor) -> Idle {
    let inputs: Vec<InputKey> = descriptor.input_keys().collect();
    let ports = descriptor.outputs.len();
    let mut idle = Idle {
        still: (0..ports).collect(),
        inputs: (0..inputs.len()).collect(),
        // A stereo input is not asked: its left side is no signal of its own.
        repeats: (0..ports)
            .flat_map(|output| (0..inputs.len()).map(move |input| (output, input)))
            .filter(|&(_, input)| inputs[input].spec().channels != Channels::Stereo)
            .collect(),
    };
    let mut first = vec![None; ports];
    for case in cases(descriptor) {
        let is_listed = |list: &[(OutputKey, &str)], index: usize| {
            let name = descriptor.outputs[index].name;
            list.iter().any(|(key, _)| key.is_of(descriptor) && key.name() == name)
        };
        let has_shown = idle.still.iter().all(|&output| is_listed(STILL_OUTPUTS, output))
            && idle
                .inputs
                .iter()
                .all(|&input| IDLE_INPUTS.iter().any(|(key, _)| *key == inputs[input]))
            && idle.repeats.iter().all(|&(output, _)| is_listed(REPEATS, output));
        if has_shown {
            break;
        }
        let has_cable = |index: usize| match case.cabled {
            Cabled::All => true,
            Cabled::ButTransport => !matches!(inputs[index].name(), "phase" | "reset"),
            Cabled::None => false,
        };
        // The module with its cables, and input `other`, if any, plugged or
        // pulled, or with the signal of another number.
        let play = |other: Option<(usize, Option<usize>)>| {
            let harness = inputs
                .iter()
                .enumerate()
                .fold(uncabled(descriptor, case), |h, (index, &key)| {
                    let number = match other {
                        Some((of, number)) if of == index => number,
                        _ => has_cable(index).then_some(index),
                    };
                    match number {
                        Some(number) => cable(h, key, case.feed, number),
                        None => h,
                    }
                });
            harness.render()
        };
        let render = play(None);
        for (index, key) in descriptor.output_keys().enumerate() {
            let samples = render.output(key);
            let value = *first[index].get_or_insert(samples[0]);
            if samples.iter().any(|sample| sample.to_bits() != value.to_bits()) {
                idle.still.remove(&index);
            }
            idle.repeats.retain(|&(output, input)| {
                output != index || !has_cable(input) || {
                    let sent = through(case.feed, input);
                    sent.iter().zip(samples).all(|(sent, sample)| sent == sample)
                }
            });
        }
        idle.inputs.retain(|&index| {
            let changes = |number| differ(&render, &play(Some((index, number))));
            !(changes(Some(index + inputs.len())) || has_cable(index) && changes(None))
        });
    }
    idle
}

/// The samples that [`cable`] sends into the first voice of input `index`.
fn through(feed: Feed, index: usize) -> Vec<f32> {
    use kudelma_core::input;
    use kudelma_modules::math::ADD;
    let render = Harness::new(&ADD)
        .frames(FRAMES)
        .input(input!(ADD, "a"), signal(feed, index, 0))
        .render();
    render.outputs()[0].clone()
}

in_parts!(
    /// Each port of each module that a player may add shows some work in at
    /// least one case, or is on a list with the reason. A listed port that
    /// does show some comes off its list.
    every_port_does_something,
    |part| {
        let mut wrong = Vec::new();
        let registry = kudelma_modules::registry();
        let of_the_engine = |d: &ModuleDescriptor| OF_THE_ENGINE.iter().any(|(module, _)| module.id == d.id);
        let modules = registry.browsable().filter(|d| !of_the_engine(d));
        for descriptor in in_part(modules, part) {
            let idle = idle(descriptor);
            let id = descriptor.id;
            let mut compare = |what: &str, found: BTreeSet<String>, listed: BTreeSet<String>| {
                wrong.extend(found.difference(&listed).map(|port| format!("{id}: {what} {port}")));
                wrong.extend(
                    listed
                        .difference(&found)
                        .map(|port| format!("{id}: take {port} off the list: {what}")),
                );
            };
            let output = |index: usize| descriptor.outputs[index].name.to_string();
            compare(
                "no case moves the output",
                idle.still.iter().map(|&index| output(index)).collect(),
                listed(
                    descriptor,
                    STILL_OUTPUTS.iter().map(|(key, _)| (key.descriptor(), key.name())),
                ),
            );
            compare(
                "no output follows the input",
                idle.inputs
                    .iter()
                    .map(|&index| inputs_name(descriptor, index))
                    .collect(),
                listed(
                    descriptor,
                    IDLE_INPUTS.iter().map(|(key, _)| (key.descriptor(), key.name())),
                ),
            );
            compare(
                "an input comes out unchanged at",
                idle.repeats.iter().map(|&(index, _)| output(index)).collect(),
                listed(
                    descriptor,
                    REPEATS.iter().map(|(key, _)| (key.descriptor(), key.name())),
                ),
            );
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
);

/// The name of input `index`.
fn inputs_name(descriptor: &ModuleDescriptor, index: usize) -> String {
    descriptor.inputs[index].name.to_string()
}

/// The ports of `descriptor` on a list.
fn listed(
    descriptor: &ModuleDescriptor,
    list: impl Iterator<Item = (&'static ModuleDescriptor, &'static str)>,
) -> BTreeSet<String> {
    list.filter(|(module, _)| module.id == descriptor.id)
        .map(|(_, name)| name.to_string())
        .collect()
}
