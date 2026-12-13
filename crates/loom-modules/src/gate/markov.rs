//! Markov (MT-SEQ-10): learns which note follows which from a played line,
//! and plays a line that keeps those moves in their proportions
//! (`docs/design/generators.md`, Markov). Background:
//! `docs/learn/markov-chains.md`.

use super::gate_output;
use super::hit_length::HitLength;
use super::step_follower::{StepFollower, StepFrame, StepSource};
use crate::rand::{Streams, seed_from, seed_param};
use loom_core::signal::{EdgeDetector, trigger};
use loom_core::{
    Channels, DisplayKind, DisplayRange, DisplaySpec, Module, ModuleDescriptor, ModuleRole, Panel, ParamOptions,
    ParamSpec, PortDefault, PortIo, PortSpec, ProcessContext, SignalType, Widget, input_index, param_index,
};
use loom_dsp::markov::{Chain, MAX_STATES};
use loom_dsp::random::Rng;

/// The most steps in one phase cycle.
const MAX_STEPS: u32 = 32;

/// Cents in one unit of pitch: pitch is 0.1 per octave.
const CENTS_PER_UNIT: f32 = 12_000.0;

/// The furthest a learned note may be from middle C: 10 octaves either
/// way, past the ends of a piano and of MIDI notes.
const MAX_PITCH: f32 = 1.0;

/// The count readout: how many notes and moves it has learned.
fn learned_text(read: &loom_core::PanelRead<'_>) -> String {
    let notes = read.displays.first().copied().unwrap_or(0.0).max(0.0) as u32;
    let moves = read.displays.get(1).copied().unwrap_or(0.0).max(0.0) as u32;
    match notes {
        0 => "Nothing learned".to_string(),
        _ => format!(
            "{}{} {}, {} {}",
            if notes as usize >= MAX_STATES { "Full: " } else { "" },
            notes,
            if notes == 1 { "note" } else { "notes" },
            moves,
            if moves == 1 { "move" } else { "moves" }
        ),
    }
}

/// The saving readout: what happens to what it learned.
fn saved_text(read: &loom_core::PanelRead<'_>) -> String {
    let notes = read.displays.first().copied().unwrap_or(0.0);
    if notes > 0.0 {
        "Learned, not saved yet".to_string()
    } else {
        "Turn on Learn and play".to_string()
    }
}

/// `loom.seq.markov` (MT-SEQ-10): counts which note follows which while
/// Learn is on, and on each step picks the next note from the current
/// note's counts.
pub static MARKOV: ModuleDescriptor = ModuleDescriptor {
    id: "loom.seq.markov",
    version: 1,
    name: "Markov",
    category: "Sequencer",
    family: loom_core::Family::TimeAndRhythm,
    description: "Learns which note follows which from a line you play, then plays a line that keeps those moves in the same proportions but never quite repeats. What it learns is not saved yet: closing or reopening the patch, or Panic, clears it.",
    inputs: &[
        PortSpec {
            name: "phase",
            label: "Phase",
            signal: SignalType::Phase,
            description: "One cycle plays Steps steps. A cable here drives it in either mode. With no cable, Phase mode follows the bar and waits while the transport is stopped.",
            default: PortDefault::BarPhase,
            range: loom_core::PortRange::Signal,
            channels: Channels::Downmix,
        },
        super::gate_input(
            "clock",
            "Clock",
            "Each rising edge plays one step, in Clock mode while the phase input has no cable.",
        ),
        super::gate_input(
            "reset",
            "Reset",
            "A rising edge goes back to the first note it learned, at the next step. It does not forget.",
        ),
        PortSpec {
            name: "pitch",
            label: "Pitch",
            signal: SignalType::Pitch,
            description: "The notes to learn from, read as each one starts on Played. A note more than 10 octaves from middle C is not learned.",
            default: PortDefault::Value(0.0),
            range: loom_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "played",
            label: "Played",
            signal: SignalType::Gate,
            description: "The gate of the notes to learn from. While Learn is on, each rising edge learns the note on Pitch.",
            default: PortDefault::Value(0.0),
            range: loom_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
    ],
    outputs: &[
        PortSpec {
            name: "pitch",
            label: "Pitch",
            signal: SignalType::Pitch,
            description: "The note it plays, held between steps. 0 until its first note.",
            default: PortDefault::Value(0.0),
            range: loom_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
        gate_output(
            "gate",
            "Gate",
            "Rises on each step and falls after the length. Low until it has learned a note.",
        ),
        gate_output(
            "trigger",
            "Trigger",
            "Fires once on each step. Silent until it has learned a note.",
        ),
    ],
    params: &[
        ParamSpec {
            name: "source",
            label: "Source",
            description: "Phase: the steps come from the phase. Clock: each clock plays one step, while the phase input has no cable.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Phase", "Clock"])
        .unplugged("phase", &["", "steps on each clock"], &["clock"]),
        ParamSpec {
            name: "steps",
            label: "Steps",
            description: "How many steps one phase cycle plays: 8 in a bar plays eighth notes in 4/4.",
            min: 1.0,
            max: MAX_STEPS as f32,
            default: 8.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer(),
        ParamSpec {
            name: "learn",
            label: "Learn",
            description: "On: each note played on Pitch and Played adds one move from the note before. Turning it on starts a new take, so no move joins two takes.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Off", "On"]),
        ParamSpec {
            name: "clear",
            label: "Clear",
            description: "Forgets every note and move it learned, once per press. Never saved.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Off", "On"])
        .transient(),
        ParamSpec {
            name: "length",
            label: "Length",
            description: "How much of each step the gate is high, read as the step starts.",
            min: 0.01,
            max: 1.0,
            default: 0.5,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent(),
        seed_param("Picks the line it plays from what it learned. The same seed and the same moves give the same line."),
    ],
    role: ModuleRole::Dsp(|_| Box::new(Markov::new())),
    panel: Panel::new(
        12,
        10,
        &[
            Widget::select(0, 0, "source"),
            Widget::number(6, 0, "steps").wide(6),
            Widget::toggle(0, 2, "learn"),
            Widget::knob(3, 2, "length"),
            Widget::momentary(6, 2, "clear"),
            Widget::readout_text(0, 6, 12, "notes", learned_text),
            Widget::readout_text(0, 8, 12, "saved", saved_text),
        ],
    ),
    displays: &[
        DisplaySpec {
            name: "notes",
            label: "Notes",
            description: "How many notes and moves it has learned, up to 16 notes. Not saved yet: closing or reopening the patch, or Panic, clears it.",
            kind: DisplayKind::Level,
            range: DisplayRange {
                min: 0.0,
                max: MAX_STATES as f32,
                unit: "",
                format: loom_core::DisplayFormat::Number { decimals: 0 },
            },
            text: Some(learned_text),
        },
        DisplaySpec {
            name: "moves",
            label: "Moves",
            description: "How many moves it has learned between notes.",
            kind: DisplayKind::Level,
            range: DisplayRange {
                min: 0.0,
                max: 65_535.0 * 256.0,
                unit: "",
                format: loom_core::DisplayFormat::Number { decimals: 0 },
            },
            text: None,
        },
        DisplaySpec {
            name: "note",
            label: "Note",
            description: "Which learned note it is playing, counted from 1 in the order learned; 0 before the first.",
            kind: DisplayKind::Level,
            range: DisplayRange {
                min: 0.0,
                max: MAX_STATES as f32,
                unit: "",
                format: loom_core::DisplayFormat::Number { decimals: 0 },
            },
            text: None,
        },
        DisplaySpec {
            name: "saved",
            label: "Saved",
            description: "Whether it has learned anything that is not saved. What it learns lives only while the patch is open: closing or reopening the patch, or Panic, clears it.",
            kind: DisplayKind::Level,
            range: DisplayRange {
                min: 0.0,
                max: 1.0,
                unit: "",
                format: loom_core::DisplayFormat::Number { decimals: 0 },
            },
            text: Some(saved_text),
        },
    ],
    data: &[],
    roles: &[],
};

/// Markov's streams: one lane, the picks.
pub(crate) const MARKOV_STREAMS: Streams = Streams::of(&MARKOV, 1);

/// A whole-number parameter's value as a count.
fn count(value: f32) -> u32 {
    // A cast from a float holds at the ends, and NaN gives 0.
    value.round().max(0.0) as u32
}

/// State for `loom.seq.markov`.
#[derive(Clone)]
struct Markov {
    source: bool,
    steps: u32,
    learn: bool,
    clear: bool,
    length: f32,
    /// The knob's base seed. Only `set_param` writes it.
    seed: u32,
    /// The seed the picks come from: the modulated seed while an assignment
    /// is active, otherwise the base.
    active: u32,
    /// The stereo channel and voice the picks come from.
    channel: Option<usize>,
    /// The picks' random stream.
    rng: Rng,
    /// The moves learned between notes, by the notes' order of learning.
    chain: Chain,
    /// The learned notes in cents from middle C, in the order learned.
    notes: [i32; MAX_STATES],
    /// How many of `notes` are learned.
    learned: usize,
    /// The note learned last in this take, which the next one moves from.
    /// `None` at the start of a take, and after a note that did not fit.
    last: Option<usize>,
    /// Learn on the frame before, so turning it on starts a take.
    learning: bool,
    /// Clear held on the frame before, so a press forgets once.
    clearing: bool,
    /// The learned note playing, or `None` before the first step after a
    /// start, a reset, or a Clear.
    current: Option<usize>,
    /// The pitch out, held between steps.
    pitch: f32,
    /// The steps, from the phase or the clock (shared with Automaton).
    follower: StepFollower,
    /// How long the step playing now holds its gate.
    hit: HitLength,
    /// The gate's level.
    gate: bool,
    clock: EdgeDetector,
    reset: EdgeDetector,
    played: EdgeDetector,
}

impl Markov {
    const SOURCE: usize = param_index!(MARKOV, "source");
    const STEPS: usize = param_index!(MARKOV, "steps");
    const LEARN: usize = param_index!(MARKOV, "learn");
    const CLEAR: usize = param_index!(MARKOV, "clear");
    const LENGTH: usize = param_index!(MARKOV, "length");
    const SEED: usize = param_index!(MARKOV, "seed");
    const PHASE_IN: usize = input_index!(MARKOV, "phase");

    /// At the default settings, with nothing learned.
    fn new() -> Self {
        let mut markov = Self {
            source: false,
            steps: 8,
            learn: false,
            clear: false,
            length: 0.5,
            seed: 1,
            active: 1,
            channel: Some(0),
            rng: MARKOV_STREAMS.rng(1, 0, 0),
            chain: Chain::default(),
            notes: [0; MAX_STATES],
            learned: 0,
            last: None,
            learning: false,
            clearing: false,
            current: None,
            pitch: 0.0,
            follower: StepFollower::new(),
            hit: HitLength::new(),
            gate: false,
            clock: EdgeDetector::new(),
            reset: EdgeDetector::new(),
            played: EdgeDetector::new(),
        };
        markov.restart_stream();
        markov
    }

    /// Starts the picks' stream again from the active seed, for the
    /// module's own channel and voice.
    fn restart_stream(&mut self) {
        let channel = *self.channel.get_or_insert(0);
        self.rng = MARKOV_STREAMS.rng(self.active, channel, 0);
    }

    /// Learns `pitch` as one note of the take: one more move from the note
    /// before, if there was one. A pitch more than 10 octaves from middle
    /// C, or not a number, is not learned, and the take goes on. A new note past the table is not learned,
    /// and the next note starts the chain again.
    fn learn_note(&mut self, pitch: f32) {
        if pitch.is_nan() || pitch.abs() > MAX_PITCH {
            return;
        }
        let cents = (pitch * CENTS_PER_UNIT).round() as i32;
        let known = self.notes[..self.learned].iter().position(|&note| note == cents);
        let index = match known {
            Some(index) => index,
            None if self.learned < MAX_STATES => {
                self.notes[self.learned] = cents;
                self.learned += 1;
                self.learned - 1
            }
            None => {
                self.last = None;
                return;
            }
        };
        if let Some(from) = self.last {
            self.chain.add(from, index);
        }
        self.last = Some(index);
    }

    /// Forgets every note and move, and goes silent until the next note
    /// is learned and played.
    fn forget(&mut self) {
        self.chain.clear();
        self.learned = 0;
        self.last = None;
        self.current = None;
        self.pitch = 0.0;
        self.gate = false;
    }

    /// The note for the step entered now: the first learned note after a
    /// start, a reset, or a Clear, then a pick from the current note's
    /// moves, or the same note again when it has none.
    fn next_note(&mut self) -> usize {
        let next = match self.current {
            None => 0,
            Some(from) => {
                let u = self.rng.draw();
                self.chain.pick(from, u).unwrap_or(from)
            }
        };
        self.current = Some(next);
        next
    }
}

impl Module for Markov {
    /// Takes the running state of another instance, what it learned and
    /// its stream included. A copy that runs on another channel starts its
    /// own stream there when it first runs (stereo spec, rule 27).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(other) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        *self = other.clone();
        true
    }

    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let transport = ctx.transport();
        let source = io.param(Self::SOURCE);
        let steps = io.param(Self::STEPS);
        let learn = io.param(Self::LEARN);
        let clear = io.param(Self::CLEAR);
        let length = io.param(Self::LENGTH);
        let seed = io.param(Self::SEED);
        let channel = (ctx.voice() - 1) * 2 + ctx.channel();
        if self.channel != Some(channel) {
            self.channel = Some(channel);
            self.restart_stream();
        }
        // A cable in `phase` drives the module in either mode (ADR-0066).
        let cabled = !io.uses_default(Self::PHASE_IN);
        let ([phase, clock, reset, pitch_in, played], [pitch_out, gate_out, trigger_out]) = io.split::<5, 3>();
        for i in 0..phase.len() {
            let clocked = !cabled && source.map_or(i, self.source, |v| v >= 0.5);
            let next_seed = seed.map_or(i, self.seed, seed_from);
            if next_seed != self.active {
                self.active = next_seed;
                self.restart_stream();
            }
            // Clear first, so a note learned on the frame of a press stays.
            let clearing = clear.map_or(i, self.clear, |v| v >= 0.5);
            if clearing && !self.clearing {
                self.forget();
            }
            self.clearing = clearing;
            let learning = learn.map_or(i, self.learn, |v| v >= 0.5);
            if learning && !self.learning {
                self.last = None;
            }
            self.learning = learning;
            // The detectors see every frame, so turning Learn on while a
            // note is held learns nothing until the next note.
            if self.played.rising(played[i]) && learning {
                self.learn_note(pitch_in[i]);
            }
            let clock_rose = self.clock.rising(clock[i]);
            let reset_rose = self.reset.rising(reset[i]);
            self.hit.clock(clock_rose);
            if reset_rose {
                self.current = None;
            }
            let steps = steps.map_or(i, self.steps, count).clamp(1, MAX_STEPS);
            let step_source = if clocked {
                StepSource::Clock {
                    clock: clock_rose,
                    reset: reset_rose,
                }
            } else {
                StepSource::Phase { follows_bar: !cabled }
            };
            let StepFrame::Running {
                enter, silent, cleared, ..
            } = self.follower.frame(phase[i], steps, step_source, transport, i)
            else {
                self.gate = false;
                pitch_out[i] = self.pitch;
                gate_out[i] = 0.0;
                trigger_out[i] = 0.0;
                continue;
            };
            if cleared {
                self.gate = false;
            }
            let mut fired = false;
            if enter.is_some() && self.learned > 0 {
                let note = self.next_note();
                self.pitch = self.notes[note] as f32 / CENTS_PER_UNIT;
                self.gate = !silent;
                fired = self.gate;
                if self.gate {
                    let length = length.map_or(i, self.length, |v| v).clamp(0.01, 1.0);
                    self.hit.start(clocked, phase[i], steps, length);
                }
            } else if self.gate && self.hit.falls(phase[i]) {
                self.gate = false;
            }
            pitch_out[i] = self.pitch;
            gate_out[i] = trigger(self.gate);
            trigger_out[i] = trigger(fired);
        }
    }

    /// How many notes and moves it has learned, the note it is on, counted
    /// from 1, or 0 before the first, and 1 while anything learned is not
    /// saved.
    fn displays(&self, values: &mut [f32]) {
        values[0] = self.learned as f32;
        values[1] = self.chain.moves() as f32;
        values[2] = self.current.map_or(0.0, |note| (note + 1) as f32);
        values[3] = if self.learned > 0 { 1.0 } else { 0.0 };
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::SOURCE => self.source = value >= 0.5,
            Self::STEPS => self.steps = count(value),
            Self::LEARN => self.learn = value >= 0.5,
            Self::CLEAR => self.clear = value >= 0.5,
            Self::LENGTH => self.length = value,
            Self::SEED => self.seed = seed_from(value),
            _ => {}
        }
    }

    /// Back to a new module: what it learned is forgotten (Panic clears it,
    /// module-test-harness.md, Reset returns a module to its start), the
    /// stream starts again, and the inputs' edges are forgotten.
    fn reset(&mut self) {
        self.forget();
        self.follower.reset();
        self.hit.reset();
        self.clock.reset();
        self.reset.reset();
        self.played.reset();
        self.learning = false;
        self.clearing = false;
        self.active = self.seed;
        self.restart_stream();
    }
}

#[cfg(test)]
mod tests;
