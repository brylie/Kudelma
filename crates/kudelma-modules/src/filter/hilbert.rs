//! `core.filter.quarter-cycle-pair`: the Quarter-Cycle Pair (MT-FILTER-10), two outputs with
//! the same level and phases 90 degrees apart, and their envelope. Spec:
//! `docs/design/filters.md`, Quarter-Cycle Pair, rules 41 to 45. The algorithm is
//! [`kudelma_dsp::filter::hilbert`].

use kudelma_core::{
    Channels, CircleDraw, DisplayKind, DisplayRange, DisplaySpec, FaceDraw, FaceKind, FaceSpec, Module,
    ModuleDescriptor, ModuleRole, Panel, PanelRead, PortDefault, PortIo, PortRange, PortSpec, ProcessContext,
    SignalType, Widget,
};
use kudelma_dsp::filter::hilbert::Hilbert as Pair;

/// `core.filter.quarter-cycle-pair`.
pub static HILBERT: ModuleDescriptor = ModuleDescriptor {
    id: "core.filter.quarter-cycle-pair",
    version: 1,
    name: "Quarter-Cycle Pair",
    category: "Filter",
    family: kudelma_core::Family::FiltersAndEffects,
    description: "A Hilbert pair: splits a signal into two outputs with the same level and a phase 90 degrees apart, for frequency shifting and for an envelope that does not ripple.",
    inputs: &[PortSpec {
        name: "in",
        label: "In",
        signal: SignalType::Audio,
        description: "The audio to split.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    outputs: &[
        PortSpec {
            name: "out0",
            label: "0°",
            signal: SignalType::Audio,
            description: "The input, with its phase moved.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "out90",
            label: "90°",
            signal: SignalType::Audio,
            description: "The same, 90 degrees behind the 0° output at every frequency in the band.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "envelope",
            label: "Envelope",
            signal: SignalType::Modulation,
            description: "The input's amplitude, the length of the 0° and 90° outputs together, without the ripple of a rectifier.",
            default: PortDefault::Value(0.0),
            range: PortRange::Span(0.0, 1.0),
            channels: Channels::PerChannel,
        },
    ],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(Hilbert::new())),
    panel: Panel::new(11, 7, &[Widget::face(0, 0, 11, 7, &CIRCLE_FACE)]).spoken(spoken_line),
    displays: &[
        DisplaySpec {
            name: "level",
            label: "Level",
            description: "How loud the sound is: the Envelope output.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
        DisplaySpec {
            name: "turn",
            label: "Turn",
            description: "How far the two outputs have gone round their circle, a thousand times slower than the sound.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
    ],
    data: &[],
    roles: &[],
};

/// The two outputs as one dot on a circle, whose size is the envelope
/// (module-faces.md, The circle face).
static CIRCLE_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Circle,
    handles: &[],
    shows: &[],
    reads: &["level", "turn"],
    mode: None,
    draws: FaceDraw::Circle(CircleDraw {
        level: "level",
        turn: "turn",
        names: ["0°", "90°", "Envelope"],
    }),
};

/// How many turns of the sound are one turn of the picture (rule 45).
const SLOWED: u16 = 1_000;

/// "Quarter-Cycle Pair. 90 degrees from 20 Hz up." (rule 45).
fn spoken_line(_read: &PanelRead<'_>) -> String {
    "Quarter-Cycle Pair. 90 degrees from 20 Hz up.".to_string()
}

/// State for `core.filter.quarter-cycle-pair`: one channel.
#[derive(Clone)]
struct Hilbert {
    pair: Pair,
    /// The turns of the sound since the picture's last whole turn, below
    /// [`SLOWED`]: the `turn` display value. A whole number, so it never
    /// drifts.
    turns: u16,
    /// True when the last sample was in the circle's upper half.
    upper: bool,
    /// The last sample's envelope: the `level` display value.
    level: f32,
}

impl Hilbert {
    fn new() -> Self {
        Self {
            pair: Pair::new(),
            turns: 0,
            upper: true,
            level: 0.0,
        }
    }

    /// Counts a turn when the point crosses the circle's right end: up is one
    /// more, and down one back, so a point that only shakes there counts
    /// nothing.
    #[inline]
    fn count(&mut self, real: f32, imaginary: f32) {
        let upper = imaginary >= 0.0;
        if upper != self.upper && real > 0.0 {
            let step = if upper { 1 } else { SLOWED - 1 };
            self.turns = (self.turns + step) % SLOWED;
        }
        self.upper = upper;
    }
}

impl Module for Hilbert {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(other) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        self.pair = other.pair;
        self.turns = other.turns;
        self.upper = other.upper;
        self.level = other.level;
        true
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        // `split` binds by position: `in`, then `real`, `imaginary`, and
        // `envelope`.
        let ([input], [real, imaginary, envelope]) = io.split::<1, 3>();
        for i in 0..input.len() {
            let outputs = self.pair.tick(super::guard_ringing(input[i]));
            real[i] = outputs.real;
            imaginary[i] = outputs.imaginary;
            envelope[i] = outputs.envelope();
            self.count(outputs.real, outputs.imaginary);
        }
        if let Some(&last) = envelope.last() {
            self.level = last;
        }
    }

    fn reset(&mut self) {
        self.pair.reset();
        self.turns = 0;
        self.upper = true;
        self.level = 0.0;
    }

    /// How loud the sound is, and how far the slowed picture has turned.
    fn displays(&self, values: &mut [f32]) {
        if let [level, turn] = values {
            *level = self.level;
            *turn = f32::from(self.turns) / f32::from(SLOWED);
        }
    }
}

#[cfg(test)]
mod tests;
