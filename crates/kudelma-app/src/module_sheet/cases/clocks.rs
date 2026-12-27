//! The cases of the modules that count bars and clocks: Phase Span and Clock
//! to Phase.

use super::Case;
use super::Set::{Choice, Number};

/// Phase Span's boxes: the ends of its row, a run that waits, one that is
/// over, and past the most boxes (module-faces.md, The bars of a span).
pub(super) const SPAN: &[Case] = &[
    Case::of("8 bars, playing: a narrow bar is white", &[("bars", Number(8.0))])
        .at(240.0)
        .driven(),
    Case::of("16 bars, playing", &[("bars", Number(16.0))])
        .at(300.0)
        .driven(),
    Case::of("32 bars, playing: one box with ticks", &[("bars", Number(32.0))])
        .at(300.0)
        .driven(),
    Case::of("Once, waiting for Start", &[("mode", Choice("Once"))])
        .driven()
        .holding("start", 0.0),
    Case::of("Once, 1 bar, done", &[("mode", Choice("Once")), ("bars", Number(1.0))])
        .at(300.0)
        .driven_for(2.0)
        .holding("start", 1.0),
    Case::of("1 bar, the handle hovered", &[("bars", Number(1.0))]).hovered("bars"),
    Case::of("4 bars, the handle focused", &[]).focused("bars"),
];

/// Clock to Phase's trace with no clock.
pub(super) const FROM_CLOCK: &[Case] = &[Case::of("No clock: stopped", &[]).driven().holding("clock", 0.0)];
