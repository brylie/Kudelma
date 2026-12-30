//! A stand-in source whose output a control opens (ADR-0114), and a patch that
//! plays a chord through it.

use crate::common::SAMPLE_RATE;
use kudelma_core::{
    Channels, EngineConfig, EngineParts, MidiControl, Module, ModuleDescriptor, ModuleId, ModuleRole, OutputKey,
    OutputSafety, Panel, ParamKey, ParamOptions, ParamSpec, PortDefault, PortIo, PortRange, PortSpec, ProcessContext,
    Registry, SignalType, create_engine, input, input_index, output, output_index, param, param_index,
};
use kudelma_modules::{
    filter::SVF, fx, io, level::SCALE, math, mix, osc::OSCILLATOR, phase::PHASE, test_modules, voice,
};
use kudelma_patch::Patch as File;
use kudelma_rt::Smoothed;
use std::sync::Arc;

/// `test.opening`: a saw that a second one, a third of a cycle on, moves
/// apart into two sides as `stereo` leaves 0.
pub static OPENING: ModuleDescriptor = ModuleDescriptor {
    id: "test.opening",
    version: 1,
    name: "Opening",
    category: "Test",
    family: kudelma_core::Family::Sources,
    description: "A source that a control makes stereo.",
    inputs: &[PortSpec {
        name: "pitch",
        label: "Pitch",
        signal: SignalType::Pitch,
        description: "The pitch.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::Downmix,
    }],
    outputs: &[PortSpec {
        name: "out",
        label: "Out",
        signal: SignalType::Audio,
        description: "The saw.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::StereoWhen("stereo"),
    }],
    params: &[
        ParamSpec {
            name: "stereo",
            label: "Stereo",
            description: "How far the sides are apart.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .smooth(0.005),
        ParamSpec {
            name: "level",
            label: "Level",
            description: "How loud it is.",
            min: 0.0,
            max: 1.0,
            default: 0.15,
            unit: "",
            options: ParamOptions::DEFAULT,
        },
    ],
    role: ModuleRole::Dsp(|config| {
        Box::new(Opening {
            phase: 0.0,
            level: 0.15,
            stereo: Smoothed::new(0.0, config.sample_rate, 0.005),
        })
    }),
    panel: Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

/// State for [`OPENING`].
pub struct Opening {
    phase: f64,
    level: f32,
    stereo: Smoothed,
}

impl Opening {
    const PITCH: usize = input_index!(OPENING, "pitch");
    const OUT: usize = output_index!(OPENING, "out");
    const STEREO: usize = param_index!(OPENING, "stereo");
}

impl Module for Opening {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let stereo = io.param(Self::STEREO);
        let [pitch, _] = io.stereo_input(Self::PITCH);
        let (left, mut right) = io.wide_output(Self::OUT);
        for (i, left) in left.iter_mut().enumerate() {
            let near = self.level * (2.0 * self.phase as f32 - 1.0);
            self.phase = (self.phase + 110.0 * f64::from(pitch[i] * 10.0).exp2() / f64::from(SAMPLE_RATE)).fract();
            *left = near;
            if let Some(right) = &mut right {
                let amount = stereo.at_or(i, self.stereo.tick());
                let far = self.level * (2.0 * ((self.phase + 0.33).fract() as f32) - 1.0);
                *left = near - amount * (far - near);
                right[i] = near + amount * (far - near);
            }
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if index == Self::STEREO {
            self.stereo.set_target(value);
        } else {
            self.level = value;
        }
    }

    fn reset(&mut self) {
        self.stereo.reset(self.stereo.target());
    }
}

/// The frame of the edit, and the length of a render.
pub const AT: usize = 9_600;
pub const FRAMES: usize = 24_000;
pub const BLOCKS: [usize; 3] = [1, 77, 512];

/// What stands after the source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum After {
    /// A filter for each voice, the voices summed, and a reverb.
    FilterReverb,
    /// The same with a delay before the reverb.
    DelayToo,
    /// A Pan, off its centre, straight to the output.
    Pan(f32),
    /// The first strip of a Stereo Mixer, at its centre.
    Mixer,
    /// The chord added to a source that is always stereo, then a Pan.
    JoinedPan,
    /// The voices summed and made quieter, with no filter.
    Bare,
}

/// What makes the chord.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Source {
    /// [`OPENING`].
    StandIn,
    /// The Oscillator on `shape` with `copies` copies, and a sync cable if
    /// `synced`.
    Oscillator { shape: f32, copies: f32, synced: bool },
}

/// What can move a knob on the audio thread.
#[derive(Debug, Clone, Copy)]
pub enum Mover {
    Midi,
    /// At depth 0, so it asks for stereo and moves nothing.
    Assignment,
}

/// An edit, and the frame it comes just before.
pub type Edit<'a> = (usize, &'a mut dyn FnMut(&mut Patch));

/// A patch that plays a chord through [`OPENING`].
pub struct Patch {
    pub parts: EngineParts,
    pub source: ModuleId,
    pub chord: ModuleId,
    /// The parameter that opens the source.
    pub knob: ParamKey,
}

impl Patch {
    /// Builds and commits the patch. With `ready` the output is stereo from
    /// the first frame: a MIDI mapping on the knob, that nothing plays.
    pub fn new(after: After, ready: bool, max_modules: usize) -> Self {
        Self::of(Source::StandIn, after, ready, max_modules)
    }

    /// An engine that knows the modules of the patch.
    fn engine(max_modules: usize) -> EngineParts {
        let mut registry = Registry::new();
        kudelma_modules::register_all(&mut registry).unwrap();
        registry.register(&test_modules::VOICES).unwrap();
        registry.register(&OPENING).unwrap();
        create_engine(Arc::new(registry), Self::config(max_modules))
    }

    /// The engine's settings, with nothing between the patch and the output.
    fn config(max_modules: usize) -> EngineConfig {
        EngineConfig {
            output_safety: OutputSafety::Off,
            max_modules,
            ..EngineConfig::with_sample_rate(SAMPLE_RATE)
        }
    }

    /// Moves the patch as it is, not saved, to a new engine, where every knob
    /// starts at its place.
    pub fn restart(&mut self) {
        self.parts = self.parts.controller.rebuild(Self::config(256)).unwrap();
    }

    /// The patch saved to a file and opened again, in an engine of its own.
    pub fn reopened(&self) -> Self {
        let old = self.parts.controller.graph();
        let text = File::from_graph("saved", old).to_ron().unwrap();
        let mut parts = Self::engine(256);
        File::from_ron(&text).unwrap().load_into(&mut parts.controller).unwrap();
        parts.controller.commit().unwrap();
        let same = |id: ModuleId| {
            let kind = old.node(id).unwrap().descriptor.id;
            let mut nodes = parts.controller.graph().nodes();
            nodes.find(|(_, node)| node.descriptor.id == kind).unwrap().0
        };
        let (source, chord) = (same(self.source), same(self.chord));
        Self {
            parts,
            source,
            chord,
            knob: self.knob,
        }
    }

    /// [`new`](Self::new) with the source `kind`.
    pub fn of(kind: Source, after: After, ready: bool, max_modules: usize) -> Self {
        let mut parts = Self::engine(max_modules);
        let c = &mut parts.controller;
        let chord = c.add_module(&test_modules::VOICES).unwrap();
        c.set(chord, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
        let (descriptor, pitch, sound, knob) = match kind {
            Source::StandIn => (
                &OPENING,
                input!(OPENING, "pitch"),
                output!(OPENING, "out"),
                param!(OPENING, "stereo"),
            ),
            Source::Oscillator { .. } => (
                &OSCILLATOR,
                input!(OSCILLATOR, "pitch"),
                output!(OSCILLATOR, "out"),
                param!(OSCILLATOR, "stereo"),
            ),
        };
        let source = c.add_module(descriptor).unwrap();
        c.connect_ports(chord, output!(test_modules::VOICES, "out"), source, pitch)
            .unwrap();
        if let Source::Oscillator { shape, copies, synced } = kind {
            c.set(source, param!(OSCILLATOR, "shape"), shape).unwrap();
            c.set(source, param!(OSCILLATOR, "unison"), copies).unwrap();
            if synced {
                let master = c.add_module(&PHASE).unwrap();
                c.set(master, param!(PHASE, "tune"), 7.0).unwrap();
                c.connect_ports(master, output!(PHASE, "phase"), source, input!(OSCILLATOR, "sync"))
                    .unwrap();
            }
        }
        let sum = c.add_module(&voice::MERGE).unwrap();
        if after == After::Bare {
            c.connect_ports(source, sound, sum, input!(voice::MERGE, "in")).unwrap();
        } else {
            let filter = c.add_module(&SVF).unwrap();
            c.set(filter, param!(SVF, "cutoff"), 700.0).unwrap();
            c.set(filter, param!(SVF, "resonance"), 0.7).unwrap();
            c.connect_ports(source, sound, filter, input!(SVF, "in")).unwrap();
            c.connect_ports(filter, output!(SVF, "low_pass"), sum, input!(voice::MERGE, "in"))
                .unwrap();
        }
        let mut last: (ModuleId, OutputKey) = (sum, output!(voice::MERGE, "out"));
        if after == After::Bare {
            // With no filter the chord is loud, and the output would clip it.
            let quiet = c.add_module(&SCALE).unwrap();
            c.set(quiet, param!(SCALE, "depth"), 0.1).unwrap();
            c.connect_ports(last.0, last.1, quiet, input!(SCALE, "in")).unwrap();
            last = (quiet, output!(SCALE, "out"));
        }
        if after == After::DelayToo {
            let delay = c.add_module(&fx::delay::DELAY).unwrap();
            c.connect_ports(last.0, last.1, delay, input!(fx::delay::DELAY, "in"))
                .unwrap();
            last = (delay, output!(fx::delay::DELAY, "out"));
        }
        if after == After::JoinedPan {
            let join = c.add_module(&mix::JOIN).unwrap();
            c.connect_ports(last.0, last.1, join, input!(mix::JOIN, "left"))
                .unwrap();
            let add = c.add_module(&math::ADD).unwrap();
            c.connect_ports(last.0, last.1, add, input!(math::ADD, "a")).unwrap();
            c.connect_ports(join, output!(mix::JOIN, "out"), add, input!(math::ADD, "b"))
                .unwrap();
            last = (add, output!(math::ADD, "out"));
        }
        let place = match after {
            After::Pan(position) => Some(position),
            After::JoinedPan => Some(0.0),
            _ => None,
        };
        if let Some(position) = place {
            let pan = c.add_module(&mix::PAN).unwrap();
            c.set(pan, param!(mix::PAN, "pan"), position).unwrap();
            c.connect_ports(last.0, last.1, pan, input!(mix::PAN, "in")).unwrap();
            last = (pan, output!(mix::PAN, "out"));
        } else if after == After::Mixer {
            let mixer = c.add_module(&mix::STEREO_MIXER).unwrap();
            c.connect_ports(last.0, last.1, mixer, input!(mix::STEREO_MIXER, "in1"))
                .unwrap();
            last = (mixer, output!(mix::STEREO_MIXER, "out"));
        } else if after != After::Bare {
            let reverb = c.add_module(&fx::reverb::REVERB).unwrap();
            c.connect_ports(last.0, last.1, reverb, input!(fx::reverb::REVERB, "in"))
                .unwrap();
            last = (reverb, output!(fx::reverb::REVERB, "out"));
        }
        let out = c.add_module(&io::AUDIO_OUT).unwrap();
        c.connect_ports(last.0, last.1, out, input!(io::AUDIO_OUT, "in"))
            .unwrap();
        let mut patch = Self {
            parts,
            source,
            chord,
            knob,
        };
        if ready {
            patch.map();
        }
        patch.parts.controller.commit().unwrap();
        assert_eq!(patch.is_open(), ready);
        patch
    }

    /// Puts a MIDI mapping on the knob, which is then ready to move.
    pub fn map(&mut self) {
        let control = MidiControl {
            channel: 0,
            controller: 20,
        };
        self.parts
            .controller
            .map_midi(control, self.source, self.knob.index())
            .unwrap();
    }

    /// Adds a mover to the knob, which stays at 0, and commits.
    pub fn add(&mut self, mover: Mover) {
        match mover {
            Mover::Midi => self.map(),
            Mover::Assignment => {
                let c = &mut self.parts.controller;
                let from = c.output(self.chord, output!(test_modules::VOICES, "out")).unwrap();
                c.add_assignment(from, self.source, self.knob.index(), 0.0).unwrap();
            }
        }
        self.parts.controller.commit().unwrap();
    }

    /// Takes the mover off again, and commits.
    pub fn remove(&mut self, mover: Mover) {
        let c = &mut self.parts.controller;
        match mover {
            Mover::Midi => {
                c.unmap_midi(self.source, self.knob.index()).unwrap();
            }
            Mover::Assignment => {
                let id = c.graph().assignments().next().unwrap().0;
                c.remove_assignment(id).unwrap();
            }
        }
        c.commit().unwrap();
    }

    pub fn turn(&mut self, value: f32) {
        self.parts.controller.set(self.source, self.knob, value).unwrap();
    }

    /// True while the source's output is stereo in the last schedule.
    pub fn is_open(&self) -> bool {
        let stereo = &self.parts.controller.last_report().stereo_outputs;
        stereo.iter().any(|output| output.module == self.source)
    }

    /// Plays [`FRAMES`] frames in buffers of up to `block`, with each edit
    /// just before its frame.
    pub fn render(&mut self, block: usize, edits: &mut [Edit<'_>]) -> [Vec<f32>; 2] {
        let mut sides = [vec![0.0; FRAMES], vec![0.0; FRAMES]];
        let mut at = 0;
        let mut edits = edits.iter_mut().peekable();
        while at < FRAMES {
            while let Some((_, edit)) = edits.next_if(|(frame, _)| *frame == at) {
                edit(self);
                self.parts.controller.collect_garbage();
            }
            let until = edits.peek().map_or(FRAMES, |(frame, _)| *frame);
            let end = (at + block).min(until);
            let [left, right] = &mut sides;
            self.parts.engine.process(&mut left[at..end], &mut right[at..end]);
            at = end;
        }
        sides
    }
}
