//! `loom.osc.wavetable`: an oscillator that reads a wavetable, band-limited
//! by its levels (`docs/design/wavetables.md`).
//!
//! It has the oscillators' own phase, phase cable, and `phase_mod`, but no
//! `sync` input: the edge fix of hard sync needs a known shape, and a loaded
//! table has none. A Phase Reset module ahead of the `phase` input restarts
//! it instead.

use crate::own_phase::{self, OWN_OCTAVE, OWN_TUNE, OwnPhasePorts, PHASE_PORT, PITCH_PORT, PM_PORT, PitchedPhase};
use loom_core::{
    BufferSpec, Channels, DataDefault, DataKind, DataSlotSpec, DisplayKind, DisplayRange, DisplaySpec, Module,
    ModuleDescriptor, ModuleRole, Panel, ParamOptions, ParamSpec, PortDefault, PortIo, PortSpec, ProcessContext,
    SignalType, Widget, data_index, param_index,
};
use loom_core::{FillsRole, roles};
use loom_dsp::wavetable::reader::Reader;
use loom_rt::Smoothed;

/// `loom.osc.wavetable`: a wavetable at its pitch, or read from a phase cable.
pub static WAVETABLE: ModuleDescriptor = ModuleDescriptor {
    id: "loom.osc.wavetable",
    version: 1,
    name: "Wavetable",
    category: "Oscillator",
    family: loom_core::Family::Sources,
    description: "Plays a wavetable at the pitch: a row of single cycles, with Position choosing which one plays and mixing two neighbours between them. Clean on high notes. With nothing loaded it plays the built-in table Basic. A Phase module on the Phase input drives it with a cable, and Phase mod moves where the wave is read. It has no Sync input: to restart it on a trigger, put a Phase Reset ahead of its Phase input.",
    inputs: &[PITCH_PORT, PHASE_PORT, PM_PORT],
    outputs: &[PortSpec {
        name: "out",
        label: "Out",
        signal: SignalType::Audio,
        description: "The wave, as the table holds it.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    params: &[
        OWN_TUNE,
        OWN_OCTAVE,
        ParamSpec {
            name: "position",
            label: "Position",
            description: "Which frame of the table plays: 0 is the first, 1 the last, and between them two neighbours are mixed.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .smooth(0.005),
    ],
    role: ModuleRole::Dsp(|config| {
        Box::new(Wavetable {
            phase: PitchedPhase::new(config.sample_rate),
            reader: Reader::new(config.sample_rate),
            position: Smoothed::new(
                0.0,
                config.sample_rate,
                WAVETABLE.params[Wavetable::POSITION].options.smooth_seconds,
            ),
            read: 0.0,
        })
    }),
    panel: Panel::new(
        9,
        3,
        &[
            own_phase::TUNING_KNOBS[0],
            own_phase::TUNING_KNOBS[1],
            Widget::knob(6, 0, "position"),
        ],
    ),
    displays: &[DisplaySpec {
        name: "position",
        label: "Read position",
        description: "The frame read now, from 0 to 1, with modulation.",
        kind: DisplayKind::Level,
        range: DisplayRange {
            min: 0.0,
            max: 1.0,
            unit: "",
            format: loom_core::DisplayFormat::Number { decimals: 2 },
        },
        text: None,
    }],
    data: &[DataSlotSpec {
        name: "table",
        label: "Table",
        description: "The wavetable. With nothing loaded, it plays the built-in table Basic.",
        kind: DataKind::Buffer(BufferSpec {
            channels: 1,
            max_seconds: 1.0,
            frame_length: Some(loom_core::WAVETABLE_FRAME),
            wavetable: true,
        }),
        saved: true,
        default: DataDefault::Builtin(loom_core::Builtin::Basic),
        shown_when: None,
    }],
    roles: &[FillsRole::of(&roles::SOURCE)],
};

/// State for `loom.osc.wavetable`.
#[derive(Clone)]
struct Wavetable {
    phase: PitchedPhase,
    reader: Reader,
    /// The base position, smoothed over 5 ms (wavetables.md, the oscillator).
    position: Smoothed,
    /// The position read last, from 0 to 1, with modulation: the `position`
    /// display value.
    read: f32,
}

impl Wavetable {
    const PORTS: OwnPhasePorts = OwnPhasePorts::unsynced(&WAVETABLE);
    const POSITION: usize = param_index!(WAVETABLE, "position");
    const TABLE: usize = data_index!(WAVETABLE, "table");
}

impl Module for Wavetable {
    /// Takes the running state of another instance, the reader's ramp with
    /// it (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let table = io.wavetable(Self::TABLE);
        let modulated = io.param(Self::POSITION);
        let (phase_in, out) = own_phase::split(io, Self::PORTS);
        for (i, out) in out.iter_mut().enumerate() {
            let position = modulated.at_or(i, self.position.tick());
            let phase = phase_in.at(i, &mut self.phase);
            // A slot whose levels are not built yet plays nothing; its phase
            // and smoothing still move, so it comes in where it would be.
            *out = table
                .as_ref()
                .map_or(0.0, |table| self.reader.tick(table, phase, position));
            // The reader reads a position that is not a number as 0.
            self.read = if position.is_nan() {
                0.0
            } else {
                position.clamp(0.0, 1.0)
            };
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if !Self::PORTS.set_param(&mut self.phase, index, value) && index == Self::POSITION {
            self.position.set_target(value);
        }
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        if index == Self::POSITION {
            self.position.gliding()
        } else {
            None
        }
    }

    /// The position read now, from 0 to 1, with modulation.
    fn displays(&self, values: &mut [f32]) {
        values[0] = self.read;
    }

    fn reset(&mut self) {
        let target = self.position.target();
        self.position.reset(target);
        self.read = target.clamp(0.0, 1.0);
        self.phase.reset();
        self.reader.reset();
    }
}

#[cfg(test)]
mod tests;
