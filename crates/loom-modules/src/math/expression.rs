//! Expression (MT-MATH-04): a short formula the player types, worked out on
//! up to four inputs at each frame (docs/design/expression.md). The language
//! itself is in `loom_core::formula`.

use loom_core::formula::{self, FormulaError};
use loom_core::{
    Channels, DataDefault, DataKind, DataSlotSpec, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec, Module,
    ModuleDescriptor, ModuleRole, Panel, PanelRead, PortDefault, PortIo, PortSpec, ProcessContext, SignalType,
    TextSpec, Widget, data_index,
};

/// The formula of a new Expression: it passes input A.
const DEFAULT_FORMULA: &str = "a";

/// An input of the formula, named as the formula names it.
const fn input(name: &'static str, label: &'static str) -> PortSpec {
    PortSpec {
        name,
        label,
        signal: SignalType::Modulation,
        description: "A value the formula reads by this input's name. 0 with no cable.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }
}

/// `loom.math.expression`: the formula in its `formula` slot, at each frame.
pub static EXPRESSION: ModuleDescriptor = ModuleDescriptor {
    id: "loom.math.expression",
    version: 1,
    name: "Expression",
    category: "Math",
    family: loom_core::Family::LogicAndMath,
    description: "Works out a short formula you type, such as a * b + 0.1, on inputs a, b, c, and d at each sample. \
                  It knows + - * / % ^, comparisons, and, or, not, c ? x : y, pi, and functions such as sin, min, \
                  clamp, and mix, and outputs 0 while the formula has an error.",
    inputs: &[input("a", "A"), input("b", "B"), input("c", "C"), input("d", "D")],
    outputs: &[PortSpec {
        name: "out",
        label: "Out",
        signal: SignalType::Modulation,
        description: "The formula's value. It never reaches infinity, and is 0 while the formula has an error.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    params: &[],
    role: ModuleRole::Dsp(|_| Box::new(Expression { last: 0.0 })),
    panel: Panel::new(12, 2, &[Widget::readout_text(0, 0, 12, "out", readout_text)]).spoken(spoken_line),
    displays: &[DisplaySpec {
        name: "out",
        label: "Out",
        description: "The output's value, for the readout.",
        kind: DisplayKind::Level,
        range: DisplayRange {
            min: -1.0,
            max: 1.0,
            unit: "",
            format: DisplayFormat::Number { decimals: 2 },
        },
        text: None,
    }],
    data: &[DataSlotSpec {
        name: "formula",
        label: "Formula",
        description: "The formula, of at most 256 characters. Its default, a, passes input a.",
        kind: DataKind::Text(TextSpec {
            max_chars: formula::MAX_CHARS,
            formula: true,
        }),
        saved: true,
        default: DataDefault::Text(DEFAULT_FORMULA),
    }],
    roles: &[],
};

/// The formula text a panel reads: the slot's, or the declared default
/// while the slot is at its default.
fn formula_text<'a>(read: &PanelRead<'a>) -> &'a str {
    let slot = read.data.get(Expression::FORMULA);
    slot.and_then(loom_core::SlotData::text).unwrap_or(DEFAULT_FORMULA)
}

/// The formula's error, if it has one. Runs on the UI thread.
fn error_of(text: &str) -> Option<FormulaError> {
    formula::compile(text).err()
}

/// The readout: "a * b + 0.1 = 0.30", or the formula's error (rule 16).
fn readout_text(read: &PanelRead<'_>) -> String {
    let text = formula_text(read);
    match error_of(text) {
        Some(error) => error.to_string(),
        None => format!("{} = {:.2}", text.trim(), out_of(read)),
    }
}

/// The tile's spoken line: "Expression: a * b + 0.1. Out 0.30" (rule 16).
pub(crate) fn spoken_line(read: &PanelRead<'_>) -> String {
    let text = formula_text(read);
    match error_of(text) {
        Some(error) => format!("Expression: {error}"),
        None => format!("Expression: {}. Out {:.2}", text.trim(), out_of(read)),
    }
}

/// The output's value from the display, 0 before the first reading.
fn out_of(read: &PanelRead<'_>) -> f32 {
    read.displays.first().copied().unwrap_or(0.0)
}

/// Stateless but for the last output, which the readout shows.
#[derive(Clone)]
struct Expression {
    /// The last frame's output, of the first channel.
    last: f32,
}

impl Expression {
    const FORMULA: usize = data_index!(EXPRESSION, "formula");
}

impl Module for Expression {
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let program = io.program(Self::FORMULA);
        let ([a, b, c, d], [out]) = io.split::<4, 1>();
        for (i, out) in out.iter_mut().enumerate() {
            *out = program.run([a[i], b[i], c[i], d[i]]);
        }
        if let Some(&last) = out.last() {
            self.last = last;
        }
    }

    fn displays(&self, values: &mut [f32]) {
        values[0] = self.last;
    }

    fn reset(&mut self) {
        self.last = 0.0;
    }
}

#[cfg(test)]
mod tests;
