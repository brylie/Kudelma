//! Phrase Sequencer (MT-ARR-09): plays one of up to eight phrases of stored
//! notes at a time (`docs/design/phrase-sequencer.md`, ADR-0111).
//!
//! Each frame runs in this order: the edges of the inputs, which phrase plays and
//! where ([`Turns`]), the ends and starts of notes there ([`Voices`]), and the
//! outputs.

use super::note_cycle::phrase::PHRASE;
use super::note_cycle::place::Gate;
use super::voices::{Playing, Shown, Voices};
use crate::rand::{Streams, seed_from, seed_param};
use crate::voice::{VOICE_OUTPUTS, voices_param};
use kudelma_core::signal::{EdgeDetector, trigger};
use kudelma_core::{
    BlockFlag, Channels, DataDefault, DataKind, DataSlotSpec, DisplayKind, DisplayRange, DisplaySpec, FaceDraw,
    FaceKind, FaceSpec, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Note, Panel, ParamOptions, ParamSpec,
    PhraseDraw, PhraseNext, PhraseOrder, PhrasePress, PhraseSlot, PhraseState, PortDefault, PortIo, PortRange,
    PortSpec, ProcessContext, SignalType, Widget, data_index, input_index, output_index, param_index,
};
use kudelma_dsp::random::Rng;
use kudelma_dsp::voice::{MAX_VOICES, Mode};
use turns::{ChangeAt, Heard, PHRASES, Settings, StopAfter, Turns};

mod count;
mod turns;

/// The most bars a phrase has.
const BARS_MAX: f32 = 64.0;

/// The most rounds or bars that Stop after counts.
const STOP_MAX: f32 = 256.0;

/// The face: the phrase that plays, where it is, and the notes that sound.
static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Notes,
    handles: &[],
    shows: &[],
    reads: &["moving"],
    mode: None,
    draws: FaceDraw::Phrase(PhraseDraw {
        phrases: &[
            slot("phrase_a", "length_a"),
            slot("phrase_b", "length_b"),
            slot("phrase_c", "length_c"),
            slot("phrase_d", "length_d"),
            slot("phrase_e", "length_e"),
            slot("phrase_f", "length_f"),
            slot("phrase_g", "length_g"),
            slot("phrase_h", "length_h"),
        ],
        order: PhraseOrder::Turns {
            count: "phrases",
            by_hand: "by_hand",
        },
        moving: "moving",
    }),
};

/// One phrase of the face.
const fn slot(clip: &'static str, length: &'static str) -> PhraseSlot {
    PhraseSlot { clip, length }
}

/// The length of one phrase.
const fn length_param(name: &'static str, label: &'static str, description: &'static str) -> ParamSpec {
    ParamSpec {
        name,
        label,
        description,
        min: 1.0,
        max: BARS_MAX,
        default: 2.0,
        unit: "bars",
        options: ParamOptions::DEFAULT,
    }
    .integer()
    .reads_whole("bar")
}

/// The notes of one phrase.
const fn phrase_slot(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    default: DataDefault,
) -> DataSlotSpec {
    DataSlotSpec {
        name,
        label,
        description,
        kind: DataKind::Notes,
        default,
        saved: true,
        shown_when: None,
    }
}

/// `core.seq.phrases` (MT-ARR-09): plays phrases of stored notes that take turns.
pub static PHRASE_SEQUENCER: ModuleDescriptor = ModuleDescriptor {
    id: "core.seq.phrases",
    version: 1,
    name: "Phrase Sequencer",
    category: "Sequencer",
    family: kudelma_core::Family::TimeAndRhythm,
    description: "Plays up to eight phrases of stored notes that take turns.",
    inputs: &[
        PortSpec {
            name: "bar_phase",
            label: "Bar phase",
            signal: SignalType::Phase,
            description: "The place in the bar. The module counts its turns, so one turn is one bar of the phrase, forward or backward. With no cable, it follows the song.",
            default: PortDefault::BarPhase,
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "play",
            label: "Play",
            signal: SignalType::Gate,
            description: "A gate plays the phrases while it is high. A trigger plays the marked phrase once, or until Stop after ends it.",
            default: PortDefault::Value(1.0),
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "reset",
            label: "Reset",
            signal: SignalType::Gate,
            description: "A rising edge starts the marked phrase, or A, from its beginning while Play is high. It also starts the draws again. With no cable, the transport's return to bar 1 resets it.",
            default: PortDefault::TransportReset,
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "next",
            label: "Next",
            signal: SignalType::Gate,
            description: "A rising edge marks the phrase after the marked one, or after the one that plays.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "previous",
            label: "Previous",
            signal: SignalType::Gate,
            description: "A rising edge marks the phrase before the marked one, or before the one that plays.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "random",
            label: "Random",
            signal: SignalType::Gate,
            description: "A rising edge marks another phrase, never the one that plays.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "select",
            label: "Select",
            signal: SignalType::Phase,
            description: "Marks a phrase each time it enters another step. 0 is A. With N phrases, 1 / N is B, and so on.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
    ],
    outputs: &[
        VOICE_OUTPUTS[0],
        VOICE_OUTPUTS[1],
        VOICE_OUTPUTS[2],
        PortSpec {
            name: "start",
            label: "Start",
            signal: SignalType::Gate,
            description: "Fires one sample each time the phrase that plays passes its beginning.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "done",
            label: "Done",
            signal: SignalType::Gate,
            description: "Fires one sample when the tile ends by itself, by Stop after or after a trigger in Play.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
    ],
    params: &[
        ParamSpec {
            name: "phrases",
            label: "Phrases",
            description: "How many phrases take turns, from A on.",
            min: 1.0,
            max: PHRASES as f32,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer(),
        length_param("length_a", "Length A", "How long phrase A is, in bars. Notes past it stay in the phrase and are silent."),
        length_param("length_b", "Length B", "How long phrase B is, in bars. Notes past it stay in the phrase and are silent."),
        length_param("length_c", "Length C", "How long phrase C is, in bars. Notes past it stay in the phrase and are silent."),
        length_param("length_d", "Length D", "How long phrase D is, in bars. Notes past it stay in the phrase and are silent."),
        length_param("length_e", "Length E", "How long phrase E is, in bars. Notes past it stay in the phrase and are silent."),
        length_param("length_f", "Length F", "How long phrase F is, in bars. Notes past it stay in the phrase and are silent."),
        length_param("length_g", "Length G", "How long phrase G is, in bars. Notes past it stay in the phrase and are silent."),
        length_param("length_h", "Length H", "How long phrase H is, in bars. Notes past it stay in the phrase and are silent."),
        ParamSpec {
            name: "change_at",
            label: "Change at",
            description: "When the marked phrase takes over: at the end of the loop, the next bar, the next beat, or now.",
            min: 0.0,
            max: 3.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Loop end", "Bar", "Beat", "Now"]),
        ParamSpec {
            name: "keep_place",
            label: "Keep place",
            description: "On, the next phrase goes on at the place where it would be by now. Off, it starts from its beginning.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Off", "On"]),
        ParamSpec {
            name: "stop_after",
            label: "Stop after",
            description: "What ends the tile by itself: nothing, a number of rounds that come back to A, or a number of bars.",
            min: 0.0,
            max: 2.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Never", "Rounds", "Bars"]),
        ParamSpec {
            name: "stop_count",
            label: "Stop count",
            description: "After how many rounds or bars it ends.",
            min: 1.0,
            max: STOP_MAX,
            default: 4.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .shown_when("stop_after", &[1, 2]),
        voices_param(8.0),
        ParamSpec {
            name: "mode",
            label: "Mode",
            description: "With one voice, whether a note that overlaps the last one is struck again. With more, the oldest note gives way.",
            min: 0.0,
            max: 2.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Oldest", "Legato", "Retrigger"])
        .choices_by_count("voices", 1),
        seed_param(
            "Picks what Random marks, and which notes with a chance below 100% play. The same seed plays the same way each time.",
        ),
        ParamSpec {
            name: "by_hand",
            label: "By hand",
            description: "A press on the tile: 1 to 8 for A to H, 9 for previous, 10 for next, and 11 to 18 for A to H taken out. Not saved.",
            min: 0.0,
            max: PhrasePress::last(PHRASES),
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .transient(),
    ],
    role: ModuleRole::Notes(|config| Box::new(PhraseSequencer::new(config))),
    panel: Panel::new(
        27,
        11,
        &[
            Widget::face(0, 0, 27, 6, &FACE),
            Widget::letters(0, 6, "phrases"),
            // One place: the tile shows the length of the phrase that is edited.
            Widget::number(0, 8, "length_a").wide(5),
            Widget::number(0, 8, "length_b").wide(5),
            Widget::number(0, 8, "length_c").wide(5),
            Widget::number(0, 8, "length_d").wide(5),
            Widget::number(0, 8, "length_e").wide(5),
            Widget::number(0, 8, "length_f").wide(5),
            Widget::number(0, 8, "length_g").wide(5),
            Widget::number(0, 8, "length_h").wide(5),
            Widget::select(5, 8, "change_at").wide(6),
            Widget::toggle(12, 8, "keep_place"),
            Widget::select(15, 8, "stop_after").wide(5),
            Widget::number(20, 8, "stop_count").wide(4),
            Widget::number(24, 8, "voices").wide(3),
            Widget::light(0, 0, "gate").beside("gate"),
            Widget::light(0, 0, "started").beside("start"),
            Widget::light(0, 0, "finished").beside("done"),
        ],
    ),
    displays: &[
        DisplaySpec {
            name: "gate",
            label: "Gate",
            description: "Lit while a note plays.",
            kind: DisplayKind::Gate,
            range: DisplayRange::UNIT,
            text: None,
        },
        DisplaySpec {
            name: "started",
            label: "Started",
            description: "Flashes when the phrase passes its beginning.",
            kind: DisplayKind::Trigger,
            range: DisplayRange::UNIT,
            text: None,
        },
        DisplaySpec {
            name: "finished",
            label: "Finished",
            description: "Flashes when the tile ends by itself.",
            kind: DisplayKind::Trigger,
            range: DisplayRange::UNIT,
            text: None,
        },
        DisplaySpec {
            name: "moving",
            label: "Moving",
            description: "1 while the place in the phrase moves, a note starts or ends, or a phrase is marked.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
    ],
    data: &[
        phrase_slot("phrase_a", "Phrase A", "The notes of phrase A.", DataDefault::Notes(&PHRASE)),
        phrase_slot("phrase_b", "Phrase B", "The notes of phrase B.", DataDefault::Empty),
        phrase_slot("phrase_c", "Phrase C", "The notes of phrase C.", DataDefault::Empty),
        phrase_slot("phrase_d", "Phrase D", "The notes of phrase D.", DataDefault::Empty),
        phrase_slot("phrase_e", "Phrase E", "The notes of phrase E.", DataDefault::Empty),
        phrase_slot("phrase_f", "Phrase F", "The notes of phrase F.", DataDefault::Empty),
        phrase_slot("phrase_g", "Phrase G", "The notes of phrase G.", DataDefault::Empty),
        phrase_slot("phrase_h", "Phrase H", "The notes of phrase H.", DataDefault::Empty),
    ],
    roles: &[],
};

/// The Phrase Sequencer's streams: the chances of its notes, and what Random
/// marks.
pub(crate) const PHRASE_SEQUENCER_STREAMS: Streams = Streams::of(&PHRASE_SEQUENCER, 2);

/// The lane of the chances.
const CHANCES: u32 = 0;
/// The lane of Random.
const PICKS: u32 = 1;

/// The edges of the inputs that ask for something.
#[derive(Clone, Copy, Debug, Default)]
struct Edges {
    play: EdgeDetector,
    reset: EdgeDetector,
    next: EdgeDetector,
    previous: EdgeDetector,
    random: EdgeDetector,
}

/// The settings that the parameters were set to, before modulation.
#[derive(Clone, Copy, Debug)]
struct Base {
    phrases: usize,
    bars: [f64; PHRASES],
    change_at: ChangeAt,
    keep_place: bool,
    /// Stop after, as a choice.
    stop: usize,
    stop_count: u32,
    mode: usize,
    seed: u32,
}

/// State for `core.seq.phrases`.
struct PhraseSequencer {
    rate: f32,
    base: Base,
    /// The last value of `by_hand`: a press is a change of it.
    hand: usize,
    /// The seed the draws were last started from.
    active: u32,
    picks: Rng,
    edges: Edges,
    turns: Turns,
    voices: Voices,
    lit: BlockFlag,
    started: BlockFlag,
    finished: BlockFlag,
    /// The place in the phrase, in quarter notes.
    place: f32,
    /// How long the marked phrase waits, as the last frame left it.
    next: Option<PhraseNext>,
    shown: Shown,
}

/// A whole number from a parameter's value.
fn whole(value: f32, low: f32, high: f32) -> u32 {
    value.round().clamp(low, high) as u32
}

/// A choice from a parameter's value, up to `last`.
fn choice(value: f32, last: usize) -> usize {
    whole(value, 0.0, last as f32) as usize
}

/// A Length value in whole bars.
fn bars(value: f32) -> f64 {
    f64::from(whole(value, 1.0, BARS_MAX))
}

/// How many phrases a value of `phrases` says.
fn phrases(value: f32) -> usize {
    whole(value, 1.0, PHRASES as f32) as usize
}

/// Whether a switch is on.
fn is_on(value: f32) -> bool {
    value >= 0.5
}

/// A value of `stop_count`.
fn stop_count(value: f32) -> u32 {
    whole(value, 1.0, STOP_MAX)
}

impl PhraseSequencer {
    const BAR_PHASE_IN: usize = input_index!(PHRASE_SEQUENCER, "bar_phase");
    const PLAY_IN: usize = input_index!(PHRASE_SEQUENCER, "play");
    const RESET_IN: usize = input_index!(PHRASE_SEQUENCER, "reset");
    const NEXT_IN: usize = input_index!(PHRASE_SEQUENCER, "next");
    const PREVIOUS_IN: usize = input_index!(PHRASE_SEQUENCER, "previous");
    const RANDOM_IN: usize = input_index!(PHRASE_SEQUENCER, "random");
    const SELECT_IN: usize = input_index!(PHRASE_SEQUENCER, "select");
    /// Pitch, gate, and velocity.
    const VOICE_OUTS: [usize; 3] = [
        output_index!(PHRASE_SEQUENCER, "pitch"),
        output_index!(PHRASE_SEQUENCER, "gate"),
        output_index!(PHRASE_SEQUENCER, "velocity"),
    ];
    const START_OUT: usize = output_index!(PHRASE_SEQUENCER, "start");
    const DONE_OUT: usize = output_index!(PHRASE_SEQUENCER, "done");
    const COUNT: usize = param_index!(PHRASE_SEQUENCER, "phrases");
    /// The length of A. Those of B to H follow it.
    const LENGTH_A: usize = param_index!(PHRASE_SEQUENCER, "length_a");
    const LENGTH_H: usize = param_index!(PHRASE_SEQUENCER, "length_h");
    const CHANGE_AT: usize = param_index!(PHRASE_SEQUENCER, "change_at");
    const KEEP_PLACE: usize = param_index!(PHRASE_SEQUENCER, "keep_place");
    const STOP_AFTER: usize = param_index!(PHRASE_SEQUENCER, "stop_after");
    const STOP_COUNT: usize = param_index!(PHRASE_SEQUENCER, "stop_count");
    const MODE: usize = param_index!(PHRASE_SEQUENCER, "mode");
    const SEED: usize = param_index!(PHRASE_SEQUENCER, "seed");
    const BY_HAND: usize = param_index!(PHRASE_SEQUENCER, "by_hand");
    /// The clip of A. Those of B to H follow it.
    const CLIP_A: usize = data_index!(PHRASE_SEQUENCER, "phrase_a");

    fn new(config: &ModuleConfig) -> Self {
        Self {
            rate: config.sample_rate,
            base: Base {
                phrases: 1,
                bars: [2.0; PHRASES],
                change_at: ChangeAt::LoopEnd,
                keep_place: false,
                stop: 0,
                stop_count: 4,
                mode: 0,
                seed: 1,
            },
            hand: 0,
            active: 1,
            picks: PHRASE_SEQUENCER_STREAMS.rng(1, 0, PICKS),
            edges: Edges::default(),
            turns: Turns::new(),
            voices: Voices::new(PHRASE_SEQUENCER_STREAMS.rng(1, 0, CHANCES)),
            lit: BlockFlag::default(),
            started: BlockFlag::default(),
            finished: BlockFlag::default(),
            place: 0.0,
            next: None,
            shown: Shown::default(),
        }
    }

    /// What the face reads.
    fn state(&self) -> PhraseState {
        let mut state = PhraseState::default();
        state.place = self.place;
        state.phrase = self.turns.phrase() as u8;
        state.next = self.next;
        self.voices.show(&mut state);
        state
    }

    /// Starts the draws from `seed` again.
    fn restart(&mut self, seed: u32) {
        self.active = seed;
        self.picks = PHRASE_SEQUENCER_STREAMS.rng(seed, 0, PICKS);
        self.voices.restart(PHRASE_SEQUENCER_STREAMS.rng(seed, 0, CHANCES));
    }
}

/// How the voices give way, for a value of `mode`. The allocator reads each one
/// as Oldest with more than one voice, and Oldest as Legato with one.
fn voice_mode(value: usize) -> Mode {
    match value {
        0 => Mode::Oldest,
        2 => Mode::Retrigger,
        _ => Mode::Legato,
    }
}

impl Module for PhraseSequencer {
    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let [pitch, ..] = Self::VOICE_OUTS;
        let capacity = io.output_width(pitch).voices.clamp(1, MAX_VOICES);
        let transport = *ctx.transport();
        let has_cable = |port| !io.uses_default(port);
        let phase_cabled = has_cable(Self::BAR_PHASE_IN);
        let play_cabled = has_cable(Self::PLAY_IN);
        let select_cabled = has_cable(Self::SELECT_IN);
        let [count, change_at, keep_place, stop, times, mode, seed] = [
            Self::COUNT,
            Self::CHANGE_AT,
            Self::KEEP_PLACE,
            Self::STOP_AFTER,
            Self::STOP_COUNT,
            Self::MODE,
            Self::SEED,
        ]
        .map(|at| io.param(at));
        let lengths: [_; PHRASES] = core::array::from_fn(|phrase| io.param(Self::LENGTH_A + phrase));
        for frame in 0..io.frames() {
            let base = self.base;
            let seed = seed.map_or(frame, base.seed, seed_from);
            if seed != self.active {
                self.restart(seed);
            }
            let times = times.map_or(frame, base.stop_count, stop_count);
            let set = Settings {
                phrases: count.map_or(frame, base.phrases, phrases),
                bars: core::array::from_fn(|phrase| lengths[phrase].map_or(frame, base.bars[phrase], bars)),
                change_at: change_at.map_or(frame, base.change_at, ChangeAt::from_value),
                keep_place: keep_place.map_or(frame, base.keep_place, is_on),
                stop_after: match stop.map_or(frame, base.stop, |value| choice(value, 2)) {
                    0 => StopAfter::Never,
                    1 => StopAfter::Rounds(times),
                    _ => StopAfter::Bars(times),
                },
                rate: self.rate,
            };
            let edges = &mut self.edges;
            let was_high = edges.play.is_high();
            let rose = edges.play.rising(io.input(Self::PLAY_IN)[frame]);
            let high = edges.play.is_high();
            let heard = Heard {
                gate: Gate {
                    cabled: play_cabled,
                    high,
                    rose,
                    fell: was_high && !high,
                },
                reset: edges.reset.rising(io.input(Self::RESET_IN)[frame]),
                previous: edges.previous.rising(io.input(Self::PREVIOUS_IN)[frame]),
                next: edges.next.rising(io.input(Self::NEXT_IN)[frame]),
                random: edges.random.rising(io.input(Self::RANDOM_IN)[frame]),
                select: select_cabled.then(|| io.input(Self::SELECT_IN)[frame]),
            };
            if heard.reset || frame == 0 && transport.was_reset() {
                self.restart(seed);
            }
            let phase = phase_cabled.then(|| io.input(Self::BAR_PHASE_IN)[frame]);
            let picks = &mut self.picks;
            let step = self.turns.frame(&transport, frame, phase, &set, heard, || picks.draw());
            let playing = Playing {
                clip: io.notes(Self::CLIP_A + step.phrase),
                length: step.length,
                play: step.play,
            };
            let mode = voice_mode(mode.map_or(frame, base.mode, |value| choice(value, 2)));
            self.voices.frame(capacity, mode, self.rate, playing);
            self.place = step.place as f32;
            if frame + 1 == io.frames() {
                self.next = self.turns.coming(&set);
            }
            self.started.record(step.start);
            self.finished.record(step.done);
            io.output(Self::START_OUT)[frame] = trigger(step.start);
            io.output(Self::DONE_OUT)[frame] = trigger(step.done);
            self.lit.record(self.voices.write(io, Self::VOICE_OUTS, frame));
        }
        self.shown.take(self.state());
    }

    fn set_param(&mut self, index: usize, value: f32) {
        let base = &mut self.base;
        match index {
            Self::COUNT => base.phrases = phrases(value),
            Self::LENGTH_A..=Self::LENGTH_H => base.bars[index - Self::LENGTH_A] = bars(value),
            Self::CHANGE_AT => base.change_at = ChangeAt::from_value(value),
            Self::KEEP_PLACE => base.keep_place = is_on(value),
            Self::STOP_AFTER => base.stop = choice(value, 2),
            Self::STOP_COUNT => base.stop_count = stop_count(value),
            Self::MODE => base.mode = choice(value, 2),
            Self::SEED => base.seed = seed_from(value),
            // Taken here and not on a frame, so a press and its release before one
            // buffer count.
            Self::BY_HAND => {
                let hand = whole(value, 0.0, PhrasePress::last(PHRASES)) as usize;
                if hand != self.hand {
                    self.hand = hand;
                    let there = |press: &PhrasePress| !matches!(press, PhrasePress::Phrase(at) if *at >= base.phrases);
                    if let Some(press) = PhrasePress::from_value(value, PHRASES).filter(there) {
                        self.turns.press(press);
                    }
                }
            }
            _ => {}
        }
    }

    fn hear(&mut self, note: Note) {
        self.voices.hear(note);
    }

    fn reset(&mut self) {
        // In place, as a panic resets on the audio thread and new voices allocate.
        // Every field is named, so a new one does not build until it is reset or
        // kept.
        let Self {
            rate: _,
            base,
            hand: _,
            active: _,
            picks: _,
            edges,
            turns,
            voices,
            lit,
            started,
            finished,
            place,
            next,
            shown,
        } = self;
        *edges = Edges::default();
        *turns = Turns::new();
        voices.reset();
        *lit = BlockFlag::default();
        *started = BlockFlag::default();
        *finished = BlockFlag::default();
        *place = 0.0;
        *next = None;
        shown.clear();
        let seed = base.seed;
        self.restart(seed);
    }

    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(other) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        // Each field by itself, as a clone of the voices allocates. Every one is
        // named, so a new field does not build until it is copied.
        let Self {
            rate,
            base,
            hand,
            active,
            picks,
            edges,
            turns,
            voices,
            lit,
            started,
            finished,
            place,
            next,
            shown,
        } = other;
        self.rate.clone_from(rate);
        self.base.clone_from(base);
        self.hand.clone_from(hand);
        self.active.clone_from(active);
        self.picks.clone_from(picks);
        self.edges.clone_from(edges);
        self.turns.clone_from(turns);
        self.voices.copy_from(voices);
        self.lit.clone_from(lit);
        self.started.clone_from(started);
        self.finished.clone_from(finished);
        self.place.clone_from(place);
        self.next.clone_from(next);
        self.shown.clone_from(shown);
        true
    }

    fn readout_version(&self) -> u32 {
        self.shown.version()
    }

    fn readout(&self, words: &mut [u32]) {
        self.shown.write(words);
    }

    fn displays(&self, values: &mut [f32]) {
        values[0] = self.lit.take();
        values[1] = self.started.take();
        values[2] = self.finished.take();
        values[3] = self.shown.moving();
    }
}
