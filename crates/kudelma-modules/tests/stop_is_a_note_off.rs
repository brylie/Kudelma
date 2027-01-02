//! A stop is a note-off (`docs/design/clock.md`, rule 12): while the transport
//! is stopped, no module that makes notes starts one or holds one, whatever
//! leads it. The walk reaches every gate output of the registry, so a new
//! module follows the rule or says here why it is not a note maker.

use crate::common;

use common::{every_setting, in_part, in_parts, slot_data, walked_modules};
use kudelma_core::{
    Chord, ChordEntry, ChordRoot, ChordShape, Lane, ModuleDescriptor, NoteName, ParamKey, Pattern, PortDefault,
    SignalType, SlotData, Step, TimeSignature, TransportSettings, input, output, param,
};
use kudelma_modules::{
    chaos, clock, env, field, gate, logic, midi, note, osc, pattern, phase, phys, pitch, rand, seq, transport, ui,
    voice,
};
use kudelma_modules::{clock::QUANTISE, gate::EUCLID, note::ARPEGGIATOR, seq::LANES, seq::NOTE_CYCLE};
use kudelma_test::{Harness, Render, Signal};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Frames a second.
const RATE: usize = 48_000;

/// Frames in a bar of [`song`]: a quarter of a second.
const BAR: usize = 12_000;

/// How long a module plays before a gate is chosen to stop in.
const PLAYED: usize = 4 * BAR;

/// How long it is watched after the stop.
const WATCHED: usize = 2 * BAR;

/// The song: one short beat to the bar, so many steps pass in a short render.
fn song(running: bool) -> TransportSettings {
    TransportSettings {
        tempo: 240.0,
        time_signature: TimeSignature::new(1, 4),
        running,
    }
}

/// What leads a module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lead {
    /// No cable, so the song itself.
    Song,
    /// The Transport's bar phase in each phase and value input.
    SongInACable,
    /// An LFO in each phase and value input, which runs through the stop.
    Lfo,
}

/// The modules that play notes from keys, which get a key held through the
/// stop. Elsewhere a gate input has a Clock, whose gate a stop lowers.
const PLAYS_FROM_KEYS: [&str; 1] = [ARPEGGIATOR.id];

/// A choice parameter at one of its values.
type Setting = (ParamKey, f32);

/// Gates that a stop leaves alone: the module, the setting where it does
/// (`None` for any), and why that is no note that the module makes from the song.
#[rustfmt::skip]
const NOT_NOTE_MAKERS: &[(&ModuleDescriptor, Option<Setting>, &str)] = &[
    (&ui::BUTTON, Some((param!(ui::BUTTON, "on"), 1.0)), "a switch that a hand set"),
    (&field::VORONOI, None, "runs by itself, whether or not a note listens"),
    (&rand::CHANCE, Some((param!(rand::CHANCE, "latch"), 1.0)), "a choice that it holds until the next gate"),
    (&gate::REPEATER, Some((param!(gate::REPEATER, "mode"), 1.0)), "a burst that a gate began, and that plays to its end"),
    (&gate::SHAPER, None, "a length that a gate began, and that plays to its end"),
    (&logic::COMPARE, Some((param!(logic::COMPARE, "mode"), 2.0)), "a level that follows its input, and can start the song"),
    (&logic::COMPARE, Some((param!(logic::COMPARE, "mode"), 3.0)), "a level that follows its input, and can start the song"),
    (&logic::LOGIC, Some((param!(logic::LOGIC, "invert"), 1.0)), "a level that follows its input, and can start the song"),
    (&logic::MEMORY, Some((param!(logic::MEMORY, "mode"), 2.0)), "a switch that keeps its state"),
    (&logic::STATE_MACHINE, None, "a state"),
    (&logic::TO_BITS, None, "a level that follows its input, and can start the song"),
    (&env::ENVELOPE_FOLLOWER, None, "a level that follows its input, and can start the song"),
    (&env::FUNCTION_GENERATOR, None, "the part of its own shape that it is in"),
    (&env::SLOPE, None, "a level that follows its input, and can start the song"),
    (&note::HOLD, Some((param!(note::HOLD, "latch"), 1.0)), "a latch, which holds until a hand lets it go"),
    (&note::HOLD, Some((param!(note::HOLD, "length_mode"), 1.0)), "a length that a key began, and that plays to its end"),
    (&note::HOLD, Some((param!(note::HOLD, "length_mode"), 2.0)), "a length that a key began, and that plays to its end"),
    (&note::HOLD, Some((param!(note::HOLD, "length_mode"), 3.0)), "a length that a key began, and that plays to its end"),
    (&note::REPEAT, None, "the echoes of a key, which ring out"),
    (&osc::SWEEP, None, "runs by itself, whether or not a note listens"),
    (&chaos::ATTRACTOR, None, "runs by itself, whether or not a note listens"),
    (&chaos::ITERATED_MAP, None, "runs by itself, whether or not a note listens"),
    (&pattern::ESCAPE_TIME, None, "a level that follows its input, and can start the song"),
    (&phase::FROM_CLOCK, None, "a light for its clock, which waits two gaps"),
    (&phase::PHASE, None, "runs by itself, whether or not a note listens"),
    (&phase::MIRROR, None, "a phase tool: its trigger marks the phase in its cable, as an LFO's own does"),
    (&phase::SCALE, None, "a phase tool: its trigger marks the phase in its cable, as an LFO's own does"),
    (&phase::SHIFT, None, "a phase tool: its trigger marks the phase in its cable, as an LFO's own does"),
    (&phase::SPLIT, None, "a phase tool: its trigger marks the phase in its cable, as an LFO's own does"),
    (&phase::WARP, None, "a phase tool: its trigger marks the phase in its cable, as an LFO's own does"),
];

/// Modules with a gate output that is never high in the walk, and why.
#[rustfmt::skip]
const NEVER_HIGH: &[(&ModuleDescriptor, &str)] = &[
    (&clock::START_RESET, "marks a start, a stop, or a reset"),
    (&transport::TRANSPORT, "marks a jump or a reset"),
    (&ui::KEYBOARD, "plays keys"),
    (&ui::SCENE, "needs a scene to go to"),
    (&logic::STEP_SELECT, "has four steps by default"),
    (&midi::KEY_STATE, "plays keys"),
    (&midi::NOTE_IN, "plays keys"),
    (&logic::STATE_MACHINE, "has four states by default"),
    (&logic::VALUE_STACK, "marks a queue that is full or empty"),
    (&env::SEGMENT_ENVELOPE, "ends after longer than the walk"),
    (&env::ENVELOPE, "ends after longer than the walk"),
    (&env::FUNCTION_GENERATOR, "ends after longer than the walk"),
    (&note::FILTER, "marks a pitch outside its zones"),
    (&note::NOTE_VALUES, "plays the one pitch C here"),
    (&phase::SPAN, "marks the end of a span of bars"),
    (&phase::WRAP, "marks a wrap of a plain value"),
    (&phys::BOUNCE, "ends after longer than the walk"),
    (&pitch::QUANTISE, "marks a new pitch, and the pitch stands still here"),
    (&pitch::SCALE, "marks a new scale"),
    (&seq::PHRASE_SEQUENCER, "ends by itself only with Stop after, or after a trigger"),
    (&voice::PARTS, "has one part with one key"),
];

/// The data of a module in the walk. A pattern starts with every step on, and
/// a chord lane with one chord, or its gates would never be high.
fn data_of(descriptor: &'static ModuleDescriptor) -> Vec<SlotData> {
    let lanes = |lanes| SlotData::Pattern(Arc::new(Pattern::new(lanes, Vec::new()).0));
    let mut data = slot_data(descriptor);
    if descriptor.id == LANES.id {
        let step = Step {
            on: true,
            value: 1.0,
            chance: 1.0,
            repeat: 1,
            accent: true,
        };
        data[0] = lanes((0..4).map(|_| Lane::Steps(vec![step; 64])).collect());
    } else if descriptor.id == kudelma_modules::note::CHORD_SEQUENCER.id {
        let mut steps = vec![None; 64];
        steps[0] = Some(ChordEntry::Chord(Chord {
            root: ChordRoot::Name(NoteName::parse("C").expect("a note")),
            shape: ChordShape::parse("major").expect("a shape"),
            inversion: None,
            octave_spread: None,
        }));
        data[0] = lanes(vec![Lane::Chords(steps)]);
    }
    data
}

/// The bar phase of [`song`], which stands still from `stop` on.
fn bar_phase(stop: usize) -> Signal {
    Signal::from_fn(move |frame| ((frame.min(stop) % BAR) as f64 / BAR as f64) as f32)
}

/// `harness` with cables that lead `descriptor` by `lead`, in a song that
/// stops at `stop`. A reset input stays unpatched.
fn led(harness: Harness, descriptor: &'static ModuleDescriptor, lead: Lead, stop: usize) -> Harness {
    let clock = move || Signal::from_fn(move |frame| f32::from(u8::from(frame < stop && frame % 1_500 < 750)));
    descriptor.input_keys().fold(harness, |h, key| {
        let port = key.spec();
        if port.default == PortDefault::TransportReset || port.name.contains("reset") {
            return h;
        }
        match (port.signal, lead) {
            (SignalType::Gate, _) if PLAYS_FROM_KEYS.contains(&descriptor.id) && port.name == "gate" => {
                h.input(key, Signal::constant(1.0))
            }
            // A gate that follows the song by itself stays unpatched.
            (SignalType::Gate, _) if port.default == PortDefault::Playing => h,
            (SignalType::Gate, _) => h.input(key, clock()),
            (SignalType::Pitch, _) | (_, Lead::Song) => h,
            (_, Lead::SongInACable) => h.input(key, bar_phase(stop)),
            (_, Lead::Lfo) => h.input(key, Signal::phase(7.0)),
        }
    })
}

/// The channels of a render's gate outputs, each with the output's name.
fn gates(descriptor: &'static ModuleDescriptor, render: &Render) -> Vec<(&'static str, Vec<bool>)> {
    descriptor
        .output_keys()
        .filter(|key| key.spec().signal == SignalType::Gate)
        .map(|key| {
            (
                key.name(),
                render.output(key).iter().map(|&value| value >= 0.2).collect(),
            )
        })
        .collect()
}

/// The frame in the middle of the longest gate that starts after the first bar.
fn middle_of_a_gate(gate: &[bool]) -> Option<usize> {
    let (mut best, mut start) = (None, None);
    for frame in BAR..=gate.len() {
        let high = frame < gate.len() && gate[frame];
        match (high, start) {
            (true, None) => start = Some(frame),
            (false, Some(from)) => {
                let length = frame - from;
                if best.is_none_or(|(longest, _)| length > longest) {
                    best = Some((length, from));
                }
                start = None;
            }
            _ => {}
        }
    }
    best.map(|(length, from)| from + (length / 2).max(1))
}

/// What the walk found.
#[derive(Default)]
struct Walk {
    /// What breaks the rule or the lists.
    wrong: Vec<String>,
    /// The entries of [`NOT_NOTE_MAKERS`] that were needed.
    excused: BTreeSet<usize>,
    /// Every gate output.
    outputs: BTreeSet<String>,
    /// The ones that were high somewhere.
    high: BTreeSet<String>,
}

impl Walk {
    /// Stops the song in a gate of each gate output of one case, and looks at
    /// what follows.
    fn visit(&mut self, case: &Case) {
        let module = case.descriptor.id;
        let setting = name_of(case.setting);
        let playing = gates(case.descriptor, &case.build(usize::MAX, PLAYED).render());
        for (index, (port, gate)) in playing.iter().enumerate() {
            let id = format!("{module}.{port}");
            self.outputs.insert(id.clone());
            let Some(stop) = middle_of_a_gate(gate) else {
                continue;
            };
            self.high.insert(id.clone());
            let Some((block, count)) = case.high_after(stop, index) else {
                continue;
            };
            let excuse = (NOT_NOTE_MAKERS.iter())
                .position(|&(listed, at, _)| listed.id == module && (at.is_none() || at == case.setting));
            if let Some(at) = excuse {
                self.excused.insert(at);
            } else {
                self.wrong.push(format!(
                    "{id} led by {:?} at \"{setting}\", blocks of {block}: high on {count} of {WATCHED} frames after the stop",
                    case.lead
                ));
            }
        }
    }
}

/// `setting` for a message, empty for the defaults.
fn name_of(setting: Option<Setting>) -> String {
    setting.map_or(String::new(), |(key, value)| format!("{}={value}", key.name()))
}

/// One module, at one setting, with one lead.
struct Case {
    descriptor: &'static ModuleDescriptor,
    lead: Lead,
    /// The choice that is not at its default. `None` for the defaults.
    setting: Option<Setting>,
}

impl Case {
    /// The module in a playing song, with a lead that follows a stop at `stop`.
    fn build(&self, stop: usize, frames: usize) -> Harness {
        let mut h = Harness::new(self.descriptor).frames(frames).transport(song(true));
        for (key, data) in self.descriptor.data_keys().zip(data_of(self.descriptor)) {
            h = h.data(key, data);
        }
        if let Some((key, value)) = self.setting {
            h = h.param(key, value);
        }
        led(h, self.descriptor, self.lead, stop)
    }

    /// On how many frames after a stop at `stop` gate output `index` is high,
    /// and at which block size, if it is at one. The defaults run at block
    /// sizes 1, 77, and 512.
    fn high_after(&self, stop: usize, index: usize) -> Option<(usize, usize)> {
        let stopping = self
            .build(stop, stop + WATCHED)
            .transport_at(stop as f64 / RATE as f64, song(false));
        let blocks: &[usize] = if self.setting.is_none() { &[1, 77, 512] } else { &[512] };
        blocks.iter().find_map(|&block| {
            let render = stopping.render_with_block(block);
            let after = &gates(self.descriptor, &render)[index].1[stop..];
            let count = after.iter().filter(|&&high| high).count();
            (count > 0).then_some((block, count))
        })
    }
}

/// The modules with a gate output.
fn note_makers() -> impl Iterator<Item = &'static ModuleDescriptor> {
    walked_modules().filter(|descriptor| (descriptor.outputs.iter()).any(|port| port.signal == SignalType::Gate))
}

/// What leads a module in the walk.
const LEADS: [Lead; 3] = [Lead::Song, Lead::SongInACable, Lead::Lfo];

/// Every case of `descriptor` with `lead`. A module that is listed at any setting says
/// nothing new at the others, so it has one.
fn cases(descriptor: &'static ModuleDescriptor, lead: Lead) -> impl Iterator<Item = Case> {
    let any = (NOT_NOTE_MAKERS.iter()).any(|&(module, at, _)| module.id == descriptor.id && at.is_none());
    let count = if any { 1 } else { usize::MAX };
    let settings = every_setting(descriptor, |spec| spec.default).take(count);
    settings.map(move |setting| Case {
        descriptor,
        lead,
        setting,
    })
}

in_parts!(
    /// Every gate output of the registry, at each choice of its module, led by the
    /// song, by the song's phase in a cable, and by an LFO: from the first stopped
    /// frame it is low, and stays low. At the defaults the same holds at block
    /// sizes 1, 77, and 512.
    every_note_maker_ends_its_notes_at_a_stop,
    |part| {
        let mut walk = Walk::default();
        let led = note_makers().flat_map(|descriptor| LEADS.map(|lead| (descriptor, lead)));
        for (descriptor, lead) in in_part(led, part) {
            cases(descriptor, lead).for_each(|case| walk.visit(&case));
        }
        assert!(
            walk.wrong.is_empty(),
            "a stop is a note-off (clock.md, rule 12). End the notes, or list a module that makes none:\n{}",
            walk.wrong.join("\n")
        );
    }
);

in_parts!(
    /// The walk above says something about every gate output: each is high in at least
    /// one case, or its module is on a list. A listed module that needs no entry comes
    /// off its list.
    the_walk_hears_every_note_maker,
    |part| {
        let wrong: Vec<_> = in_part(note_makers(), part).flat_map(wrong_on_the_lists).collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
);

/// What the lists get wrong about `descriptor`. It visits cases until each gate was high
/// and each entry was needed.
fn wrong_on_the_lists(descriptor: &'static ModuleDescriptor) -> Vec<String> {
    let entries = NOT_NOTE_MAKERS.iter().enumerate();
    let entries: Vec<_> = entries.filter(|(_, (module, ..))| module.id == descriptor.id).collect();
    let never_high = NEVER_HIGH.iter().any(|(module, _)| module.id == descriptor.id);
    let mut walk = Walk::default();
    for case in LEADS.into_iter().flat_map(|lead| cases(descriptor, lead)) {
        walk.visit(&case);
        if walk.outputs == walk.high && entries.iter().all(|(at, _)| walk.excused.contains(at)) {
            break;
        }
    }
    let mut wrong = Vec::new();
    let mut low = walk.outputs.difference(&walk.high).peekable();
    if never_high && low.peek().is_none() {
        wrong.push(format!(
            "{} is listed as never high, and each of its gates is high somewhere",
            descriptor.id
        ));
    }
    if !never_high {
        wrong.extend(low.map(|id| format!("{id} is never high here, so the walk says nothing about it")));
    }
    for (at, (module, setting, _)) in entries {
        if !walk.excused.contains(&at) {
            wrong.push(format!(
                "{} at \"{}\" is listed, and a stop ends its gates",
                module.id,
                name_of(*setting)
            ));
        }
    }
    wrong
}

/// Each listed module is one the walk visits, so no entry is left unchecked.
#[test]
fn every_listed_module_is_walked() {
    let listed = NOT_NOTE_MAKERS.iter().map(|&(module, ..)| module);
    for module in listed.chain(NEVER_HIGH.iter().map(|&(module, _)| module)) {
        let is_walked = walked_modules().any(|walked| walked.id == module.id);
        assert!(is_walked, "{}", module.id);
        assert!(
            module.outputs.iter().any(|port| port.signal == SignalType::Gate),
            "{}",
            module.id
        );
    }
}

/// The frame of the stop in the start tests: inside the third step of a bar in
/// four steps.
const STOP: usize = BAR + 7_000;

/// The frame of the start after it.
const START: usize = STOP + 5_000;

/// The frames where `gate` rises.
fn rises(gate: &[bool]) -> Vec<usize> {
    (0..gate.len())
        .filter(|&frame| gate[frame] && (frame == 0 || !gate[frame - 1]))
        .collect()
}

/// The place of the song, in frames, that plays to [`STOP`] and goes on from
/// [`START`], and at bar 1 there if `reset`.
fn place(frame: usize, reset: bool) -> usize {
    match frame {
        ..STOP => frame,
        STOP..START => STOP,
        _ if reset => frame - START,
        _ => frame - START + STOP,
    }
}

/// `harness` in a song that stops at [`STOP`] and starts at [`START`], from bar
/// 1 if `reset`, with its phase in the cable `phase` if there is one: the
/// rises of `gate`, the same at block sizes 1, 77, and 512.
fn restarted(
    harness: Harness,
    gate: kudelma_core::OutputKey,
    phase: Option<kudelma_core::InputKey>,
    reset: bool,
) -> Vec<bool> {
    let at = |frame: usize| frame as f64 / RATE as f64;
    let mut h = harness
        .frames(START + 2 * BAR)
        .transport(song(true))
        .transport_at(at(STOP), song(false));
    if reset {
        h = h.transport_reset_at(at(START - 100));
    }
    h = h.transport_at(at(START), song(true));
    if let Some(phase) = phase {
        let signal = move |frame| ((place(frame, reset) % BAR) as f64 / BAR as f64) as f32;
        h = h.input(phase, Signal::from_fn(signal));
    }
    let render = h.check_block_sizes();
    render.output(gate).iter().map(|&value| value >= 0.2).collect()
}

/// After a stop in the middle of a step, the step stays silent at the start
/// and the next one plays, led by the song and by its phase in a cable. A
/// start from bar 1 plays the first step at once.
#[test]
fn the_step_it_stopped_in_stays_silent_and_the_next_one_plays() {
    let euclid = || {
        Harness::new(&EUCLID)
            .param(param!(EUCLID, "steps"), 4.0)
            .param(param!(EUCLID, "hits"), 4.0)
            .param(param!(EUCLID, "length"), 0.5)
    };
    let lanes = || {
        let harness = Harness::new(&LANES)
            .param(param!(LANES, "division"), 4.0)
            .param(param!(LANES, "length"), 0.5);
        LANES
            .data_keys()
            .zip(data_of(&LANES))
            .fold(harness, |h, (key, data)| h.data(key, data))
    };
    let arpeggiator = || {
        Harness::new(&ARPEGGIATOR)
            // Each step on voice 1, which the test reads.
            .param(param!(ARPEGGIATOR, "mode"), 2.0)
            .param(param!(ARPEGGIATOR, "division"), 4.0)
            .input(input!(ARPEGGIATOR, "gate"), Signal::constant(1.0))
    };
    let cases: [(&dyn Fn() -> Harness, _, _); 3] = [
        (&euclid, output!(EUCLID, "gate"), input!(EUCLID, "phase")),
        (&lanes, output!(LANES, "gate1"), input!(LANES, "phase")),
        (&arpeggiator, output!(ARPEGGIATOR, "gate"), input!(ARPEGGIATOR, "phase")),
    ];
    for (harness, gate, phase) in cases {
        for (cable, reset) in [(None, false), (None, true), (Some(phase), false), (Some(phase), true)] {
            let what = format!("{gate:?}, cable {}, reset {reset}", cable.is_some());
            let gate = restarted(harness(), gate, cable, reset);
            assert!(gate[STOP - 1], "{what}: it stops in a note");
            assert!(!gate[STOP..START].contains(&true), "{what}: a stop is a note-off");
            // The step it stopped in has 2,000 of its 3,000 frames to go.
            let first = if reset { START } else { START + 2_000 };
            let next = rises(&gate).into_iter().find(|&frame| frame >= START);
            assert!(
                next.is_some_and(|frame| frame.abs_diff(first) <= 1),
                "{what}: the first note is at {next:?}, not {first}"
            );
        }
    }
}

/// Note Cycle sounds the note under the place again at the start, with a cable
/// in Phase as with none (note-cycle.md, rule 3).
#[test]
fn note_cycle_joins_the_note_under_the_place() {
    let clip = slot_data(&NOTE_CYCLE).remove(0);
    let key = NOTE_CYCLE.data_keys().next().expect("a clip");
    let gate = restarted(
        Harness::new(&NOTE_CYCLE)
            .data(key, clip)
            .param(param!(NOTE_CYCLE, "length"), 1.0)
            // So the note comes back on the voice that is looked at.
            .param(param!(NOTE_CYCLE, "mode"), 1.0),
        output!(NOTE_CYCLE, "gate"),
        Some(input!(NOTE_CYCLE, "phase")),
        false,
    );
    assert!(!gate[STOP..START].contains(&true));
    assert!(gate[STOP - 1], "it stops in a note");
    assert!(gate[START], "the note it stopped in goes on");
}

/// Clock Quantise lowers its gate at a stop. An input that stays high gets it
/// back on the first playing frame, with no trigger, and one that fell
/// meanwhile does not.
#[test]
fn clock_quantise_gives_a_held_launch_its_gate_back() {
    for held in [true, false] {
        let harness = || {
            Harness::new(&QUANTISE).input(
                input!(QUANTISE, "trigger"),
                Signal::from_fn(move |frame| f32::from(u8::from(frame >= 100 && (held || frame < STOP + 100)))),
            )
        };
        let gate = restarted(harness(), output!(QUANTISE, "gate"), None, false);
        let fired = restarted(harness(), output!(QUANTISE, "trigger"), None, false);
        assert!(gate[STOP - 1], "it stops in a gate");
        assert!(!gate[STOP..START].contains(&true), "a stop is a note-off");
        assert_eq!(gate[START], held);
        assert_eq!(rises(&fired), [BAR], "one launch, one trigger");
    }
}
