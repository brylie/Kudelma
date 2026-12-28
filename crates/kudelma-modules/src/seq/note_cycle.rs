//! Note Cycle (MT-ARR-01): plays one phrase of stored notes, once or round and
//! round (`docs/design/note-cycle.md`, ADR-0111).
//!
//! Each frame runs in this order: the edges of Play and Reset, the place in the
//! phrase (`place.rs`), the ends and starts of notes there
//! ([`NotePlayer`]), and the outputs of the voices.

use crate::rand::{Streams, seed_from, seed_param};
use crate::voice::{OLDEST, UNUSED_PITCH, VOICE_OUTPUTS, allocator_mode_of_three, mode_param_of_three, voices_param};
use heard::Heard;
use kudelma_core::signal::{EdgeDetector, trigger};
use kudelma_core::{
    BlockFlag, Channels, DataDefault, DataKind, DataSlotSpec, DisplayKind, DisplayRange, DisplaySpec, FaceDraw,
    FaceKind, FaceSpec, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Note, NoteEvent, NotePlayer, Notes, Panel,
    ParamOptions, ParamSpec, PhraseDraw, PhraseState, PortDefault, PortIo, PortRange, PortSpec, ProcessContext,
    SignalType, Widget, data_index, input_index, output_index, param_index,
};
use kudelma_dsp::random::Rng;
use kudelma_dsp::voice::{Allocator, MAX_VOICES, Note as Voiced, NoteId};
use place::{Gate, Move, Own, Settings, Swept};

mod heard;
mod phrase;
mod place;

/// What an unplugged Phase plays, whatever Loop says.
const OWN_PHASE: &str = "its own phase, one turn in {length}";

/// The most bars a phrase has.
const BARS_MAX: f32 = 64.0;

/// The Note Cycle's face: its phrase, where it plays, and the notes that sound.
static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Notes,
    handles: &[],
    shows: &[],
    reads: &["moving"],
    mode: None,
    draws: FaceDraw::Phrase(PhraseDraw {
        clip: "clip",
        length: "length",
        round: "loop",
        moving: "moving",
    }),
};

/// `core.seq.note-cycle` (MT-ARR-01): plays one phrase of stored notes.
pub static NOTE_CYCLE: ModuleDescriptor = ModuleDescriptor {
    id: "core.seq.note-cycle",
    version: 1,
    name: "Note Cycle",
    category: "Sequencer",
    family: kudelma_core::Family::TimeAndRhythm,
    description: "Plays one phrase of stored notes, round and round or once.",
    inputs: &[
        PortSpec {
            name: "phase",
            label: "Phase",
            signal: SignalType::Phase,
            description: "One turn plays the whole phrase, forward or backward, also while the transport is stopped.",
            default: PortDefault::OwnPhase,
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "play",
            label: "Play",
            signal: SignalType::Gate,
            description: "A trigger plays the phrase once. With Loop on, a gate plays it round and round while it is high. With Loop off, a gate plays it once, to its end, also when the gate falls. With a phase cable, the notes sound while it is high.",
            default: PortDefault::Value(1.0),
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "reset",
            label: "Reset",
            signal: SignalType::Gate,
            description: "A rising edge starts the phrase from its beginning while Play is high, and ends it otherwise. It also starts the chances again. With no cable, the transport's return to bar 1 resets it. With a phase cable, a cable here does nothing.",
            default: PortDefault::TransportReset,
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
    ],
    outputs: &[
        VOICE_OUTPUTS[0],
        VOICE_OUTPUTS[1],
        VOICE_OUTPUTS[2],
        PortSpec {
            name: "end",
            label: "End",
            signal: SignalType::Gate,
            description: "Fires one sample each time the phrase comes to its end while it plays, and each time a phase cable wraps.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
    ],
    params: &[
        ParamSpec {
            name: "length",
            label: "Length",
            description: "How long the phrase is, in bars. Notes past it stay in the phrase and are silent.",
            min: 1.0,
            max: BARS_MAX,
            default: 2.0,
            unit: "bars",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .reads_whole("bar"),
        ParamSpec {
            name: "loop",
            label: "Loop",
            description: "On, the phrase goes round while Play is high. Off, it plays once.",
            min: 0.0,
            max: 1.0,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Off", "On"])
        .unplugged("phase", &[OWN_PHASE, OWN_PHASE], &["reset"])
        .cable_does("moves through the phrase"),
        voices_param(8.0),
        mode_param_of_three(OLDEST),
        seed_param("Picks which notes with a chance below 100% play. The same seed plays the same way each time."),
    ],
    role: ModuleRole::Dsp(|config| Box::new(NoteCycle::new(config))),
    panel: Panel::new(
        18,
        9,
        &[
            Widget::face(0, 0, 18, 6, &FACE),
            Widget::number(0, 6, "length").wide(6),
            Widget::toggle(7, 6, "loop"),
            Widget::number(12, 6, "voices").wide(6),
            Widget::light(0, 0, "gate").beside("gate"),
            Widget::light(0, 0, "ended").beside("end"),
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
            name: "ended",
            label: "Ended",
            description: "Flashes when the phrase comes to its end.",
            kind: DisplayKind::Trigger,
            range: DisplayRange::UNIT,
            text: None,
        },
        DisplaySpec {
            name: "moving",
            label: "Moving",
            description: "1 while the place in the phrase moves, or a note starts or ends.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
    ],
    data: &[DataSlotSpec {
        name: "clip",
        label: "Phrase",
        description: "The notes of the phrase.",
        kind: DataKind::Notes,
        default: DataDefault::Notes(&phrase::PHRASE),
        saved: true,
        shown_when: None,
    }],
    roles: &[],
};

/// The Note Cycle's streams: one lane, the chances of its notes.
pub(crate) const NOTE_CYCLE_STREAMS: Streams = Streams::of(&NOTE_CYCLE, 1);

/// The notes the module holds: the player of the clip, the voices, and the
/// chances.
struct Voices {
    player: NotePlayer,
    allocator: Allocator,
    chances: Rng,
}

impl Voices {
    /// Plays one frame of `clip`, whose loop is `length` quarter notes long.
    fn play(&mut self, clip: &Notes, length: f64, play: Move) {
        let Self {
            player,
            allocator,
            chances,
        } = self;
        let mut event = |event: NoteEvent| match event {
            NoteEvent::Start { note, .. } => {
                // Drawn for each note, so one with a chance of 1 moves the
                // others' draws no differently than any other does.
                let plays = chances.draw() < note.chance;
                if plays {
                    allocator.note_on(Voiced {
                        id: id_of(note.pitch),
                        pitch: note.pitch,
                        velocity: note.velocity,
                        pressure: 0.0,
                        timbre: 0.0,
                    });
                }
                plays
            }
            NoteEvent::End { pitch, .. } => {
                allocator.note_off(id_of(pitch));
                true
            }
        };
        let mut playing = player.with(clip, length);
        match play {
            Move::Silent => playing.stop(event),
            Move::Start { from, origin, to } => {
                playing.jump_to(from, origin, &mut event);
                playing.go_to(to, event);
            }
            Move::Go { to } => playing.go_to(to, event),
            Move::Wait { to } => playing.end_to(to, event),
        }
    }
}

/// A note is known by its pitch: two notes of one pitch are one voice
/// (`docs/design/module-data.md`, Notes). Adding 0 makes -0 the same pitch as 0.
fn id_of(pitch: f32) -> NoteId {
    NoteId(u64::from((pitch + 0.0).to_bits()))
}

/// State for `core.seq.note-cycle`.
struct NoteCycle {
    rate: f32,
    bars: f64,
    loops: bool,
    mode: usize,
    seed: u32,
    /// The seed the chances were last started from.
    active: u32,
    play: EdgeDetector,
    reset: EdgeDetector,
    own: Own,
    swept: Swept,
    /// Whether Phase had a cable in the last call.
    cabled: bool,
    voices: Voices,
    /// The note that the player hears as they draw it.
    heard: Heard,
    lit: BlockFlag,
    ended: BlockFlag,
    /// The place in the phrase, in quarter notes.
    place: f32,
    /// What the read-out says since the last call.
    shown: PhraseState,
    /// Whether the read-out changed in the last call.
    moving: bool,
    /// Moves on when the read-out changes.
    version: u32,
}

impl NoteCycle {
    const PHASE_IN: usize = input_index!(NOTE_CYCLE, "phase");
    const PLAY_IN: usize = input_index!(NOTE_CYCLE, "play");
    const RESET_IN: usize = input_index!(NOTE_CYCLE, "reset");
    const PITCH_OUT: usize = output_index!(NOTE_CYCLE, "pitch");
    const GATE_OUT: usize = output_index!(NOTE_CYCLE, "gate");
    const VELOCITY_OUT: usize = output_index!(NOTE_CYCLE, "velocity");
    const END_OUT: usize = output_index!(NOTE_CYCLE, "end");
    const LENGTH: usize = param_index!(NOTE_CYCLE, "length");
    const LOOP: usize = param_index!(NOTE_CYCLE, "loop");
    const MODE: usize = param_index!(NOTE_CYCLE, "mode");
    const SEED: usize = param_index!(NOTE_CYCLE, "seed");
    const CLIP: usize = data_index!(NOTE_CYCLE, "clip");

    fn new(config: &ModuleConfig) -> Self {
        Self {
            rate: config.sample_rate,
            bars: 2.0,
            loops: true,
            mode: 0,
            seed: 1,
            active: 1,
            play: EdgeDetector::new(),
            reset: EdgeDetector::new(),
            own: Own::new(),
            swept: Swept::default(),
            cabled: false,
            voices: Voices {
                player: NotePlayer::new(),
                allocator: Allocator::new(1),
                chances: NOTE_CYCLE_STREAMS.rng(1, 0, 0),
            },
            heard: Heard::default(),
            lit: BlockFlag::default(),
            ended: BlockFlag::default(),
            place: 0.0,
            shown: PhraseState::default(),
            moving: false,
            version: 0,
        }
    }

    /// A Length value in whole bars.
    fn bars(value: f32) -> f64 {
        f64::from(value.round().clamp(1.0, BARS_MAX))
    }

    /// A Mode value as a choice.
    fn mode(value: f32) -> usize {
        value.round().clamp(0.0, 2.0) as usize
    }

    /// Starts the chances from `seed` again.
    fn restart(&mut self, seed: u32) {
        self.active = seed;
        self.voices.chances = NOTE_CYCLE_STREAMS.rng(seed, 0, 0);
    }

    /// The place, and the notes that a voice plays now: not one that a newer
    /// note took the voice of.
    fn state(&self) -> PhraseState {
        let mut state = PhraseState::default();
        state.place = self.place;
        let voices = self.voices.allocator.voices();
        for (index, pitch) in self.voices.player.sounding() {
            let plays = |voice: &kudelma_dsp::voice::Voice| {
                voice.gate && voice.note.is_some_and(|note| note.id == id_of(pitch))
            };
            if voices.iter().any(plays) {
                state.sound(index);
            }
        }
        state
    }
}

impl Module for NoteCycle {
    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let capacity = io.output_width(Self::PITCH_OUT).voices.clamp(1, MAX_VOICES);
        let transport = *ctx.transport();
        let bar = transport.quarters_per_bar();
        let clip = io.notes(Self::CLIP);
        let phase_cabled = !io.uses_default(Self::PHASE_IN);
        let play_cabled = !io.uses_default(Self::PLAY_IN);
        if phase_cabled != self.cabled {
            self.cabled = phase_cabled;
            self.swept = Swept::default();
            self.own.resume();
        }
        let [length, loops, mode, seed] = [Self::LENGTH, Self::LOOP, Self::MODE, Self::SEED].map(|at| io.param(at));
        for frame in 0..io.frames() {
            let seed = seed.map_or(frame, self.seed, seed_from);
            if seed != self.active {
                self.restart(seed);
            }
            let settings = Settings {
                length: length.map_or(frame, self.bars, Self::bars) * bar,
                loops: loops.map_or(frame, self.loops, |value| value >= 0.5),
                rate: self.rate,
            };
            let was_high = self.play.is_high();
            let rose = self.play.rising(io.input(Self::PLAY_IN)[frame]);
            let high = self.play.is_high();
            let gate = Gate {
                cabled: play_cabled,
                high,
                rose,
                fell: was_high && !high,
            };
            let reset = self.reset.rising(io.input(Self::RESET_IN)[frame]);
            // A Phase cable leaves the Reset input unused. The song's own reset
            // still counts, so the song plays the same each time from bar 1.
            if reset && !phase_cabled || frame == 0 && transport.was_reset() {
                self.restart(seed);
            }
            let step = if phase_cabled {
                let phase = io.input(Self::PHASE_IN)[frame];
                self.own.wait_out(gate);
                self.swept.frame(&transport, frame, settings, gate, phase)
            } else {
                self.own.frame(&transport, frame, settings, gate, reset)
            };
            let mode = allocator_mode_of_three(mode.map_or(frame, self.mode, Self::mode));
            let voices = &mut self.voices;
            voices.allocator.configure(capacity, mode, 1);
            voices.allocator.begin_frame(None);
            self.heard.frame(&mut voices.allocator, self.rate);
            voices.play(clip, settings.length, step.play);
            self.place = (f64::from(step.phase) * settings.length) as f32;
            self.ended.record(step.ended);
            io.output(Self::END_OUT)[frame] = trigger(step.ended);
            for (voice, state) in voices.allocator.voices().iter().enumerate() {
                let note = state.note;
                self.lit.record(state.gate);
                io.voice_output(Self::PITCH_OUT, voice, 0)[frame] = note.map_or(UNUSED_PITCH, |note| note.pitch);
                io.voice_output(Self::GATE_OUT, voice, 0)[frame] = if state.gate { 1.0 } else { 0.0 };
                io.voice_output(Self::VELOCITY_OUT, voice, 0)[frame] = note.map_or(0.0, |note| note.velocity);
            }
        }
        // A phrase that stands still costs the app nothing.
        let state = self.state();
        self.moving = state != self.shown;
        self.shown = state;
        self.version = self.version.wrapping_add(u32::from(self.moving));
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::LENGTH => self.bars = Self::bars(value),
            Self::LOOP => self.loops = value >= 0.5,
            Self::MODE => self.mode = Self::mode(value),
            Self::SEED => self.seed = seed_from(value),
            _ => {}
        }
    }

    fn hear(&mut self, note: Note) {
        self.heard.ask(note);
    }

    fn reset(&mut self) {
        // In place, as a panic resets on the audio thread and a new player
        // allocates. Every field is named, so a new one does not build until it
        // is reset or kept.
        let Self {
            rate: _,
            bars: _,
            loops: _,
            mode: _,
            seed,
            active: _,
            play,
            reset,
            own,
            swept,
            cabled,
            voices,
            heard,
            lit,
            ended,
            place,
            shown,
            moving,
            version,
        } = self;
        *play = EdgeDetector::new();
        *reset = EdgeDetector::new();
        *own = Own::new();
        *swept = Swept::default();
        *cabled = false;
        voices.player.reset();
        voices.allocator = Allocator::new(1);
        *heard = Heard::default();
        *lit = BlockFlag::default();
        *ended = BlockFlag::default();
        *place = 0.0;
        *shown = PhraseState::default();
        *moving = false;
        *version = version.wrapping_add(1);
        let seed = *seed;
        self.restart(seed);
    }

    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(other) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        // Each field by itself, as a clone of the player allocates. Every one is
        // named, so a new field does not build until it is copied.
        let Self {
            rate,
            bars,
            loops,
            mode,
            seed,
            active,
            play,
            reset,
            own,
            swept,
            cabled,
            voices,
            heard,
            lit,
            ended,
            place,
            shown,
            moving,
            version,
        } = other;
        let Voices {
            player,
            allocator,
            chances,
        } = voices;
        self.voices.player.clone_from(player);
        self.voices.allocator.clone_from(allocator);
        self.voices.chances.clone_from(chances);
        self.rate.clone_from(rate);
        self.bars.clone_from(bars);
        self.loops.clone_from(loops);
        self.mode.clone_from(mode);
        self.seed.clone_from(seed);
        self.active.clone_from(active);
        self.play.clone_from(play);
        self.reset.clone_from(reset);
        self.own.clone_from(own);
        self.swept.clone_from(swept);
        self.cabled.clone_from(cabled);
        self.heard.clone_from(heard);
        self.lit.clone_from(lit);
        self.ended.clone_from(ended);
        self.place.clone_from(place);
        self.shown.clone_from(shown);
        self.moving.clone_from(moving);
        self.version.clone_from(version);
        true
    }

    fn readout_version(&self) -> u32 {
        self.version
    }

    fn readout(&self, words: &mut [u32]) {
        self.shown.write(words);
    }

    fn displays(&self, values: &mut [f32]) {
        values[0] = self.lit.take();
        values[1] = self.ended.take();
        values[2] = f32::from(u8::from(self.moving));
    }
}
