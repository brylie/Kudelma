//! The Waveform face of the Oscillator (module-faces.md, Waveform): one still
//! cycle of the chosen wave, with each voice's note as text.

mod cloud;

use kudelma_core::{
    CopiesDraw, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec, FaceDraw, FaceKind, FaceSpec, Handle, SlotData,
    WaveCycle, WaveformDraw, Widget, param_index,
};
use kudelma_dsp::oscillator::{self, Basic};

/// The `note` display: the pitch each voice plays, with the knobs counted.
/// Not a number while a phase cable drives the wave (oscillators.md, Face).
pub(super) const NOTE: DisplaySpec = DisplaySpec {
    name: "note",
    label: "Note",
    description: "The note each voice plays, with Tune and Octave counted. Empty while a Phase cable drives the wave.",
    // Each voice publishes its note, for one note a voice on the face
    // (telemetry.md, Voice values).
    kind: DisplayKind::Voices,
    range: DisplayRange {
        min: -1.0,
        max: 1.0,
        unit: "",
        format: DisplayFormat::Note,
    },
    text: None,
};

/// The displays of an oscillator with a face: its voices' notes.
pub(super) const NOTE_DISPLAYS: &[DisplaySpec] = &[NOTE];

/// An oscillator's face starts at phase 0: the saw's jump is there already.
fn from_zero(_: &[f32]) -> f32 {
    0.0
}

/// An oscillator's face always keeps the row for its notes, so the wave
/// stands still when a note starts.
fn always(_: &[f32]) -> bool {
    true
}

/// The Oscillator's face: one cycle of the chosen shape, whose name the
/// face's name ends with, and Width as a handle on the pulse's falling edge.
pub(super) static OSCILLATOR_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Waveform,
    handles: &[Handle::along("width")],
    reads: &[],
    mode: Some("shape"),
    draws: FaceDraw::Waveform(WaveformDraw {
        wave: WaveCycle::Params(shape_cycle),
        handle: width_handle,
        start: from_zero,
        range: [-1.0, 1.0],
        phase: None,
        out: None,
        notes: Some("note"),
        row: always,
        words: None,
        words_left: false,
        under: None,
        note: None,
        place: None,
        said: &["width"],
        copies: Some(("unison", &["detune", "stereo", "drift", "drift_speed"])),
        capture: None,
        stack: None,
    }),
};

/// The strip of the copies that Unison plays (module-faces.md, The copies
/// strip).
static COPIES_STRIP: FaceSpec = FaceSpec {
    kind: FaceKind::Copies,
    handles: &[],
    reads: &[],
    mode: None,
    draws: FaceDraw::Copies(CopiesDraw {
        cloud: cloud::cloud,
        follows: &["unison", "detune", "drift"],
        ripples: cloud::ripples,
        ripples_follow: ["drift", "drift_speed"],
    }),
};

/// The Oscillator's panel: its face across the tile, 4 units high with the
/// notes row, then Shape and Unison, then Tune, Octave, and Width. Width shows
/// only on Pulse. Shape and Unison have their row alone, so neither moves
/// under the pointer (oscillators.md, The Oscillator). The copies stand
/// at the bottom, then Detune and Stereo, which say where each one is, and
/// Drift and Drift speed, which say how it moves. They are there while Unison
/// is above 1 or something is assigned to it, so nothing above them ever moves.
pub(super) static OSCILLATOR_WIDGETS: [Widget; 11] = [
    Widget::face(0, 0, 11, 4, &OSCILLATOR_FACE),
    Widget::select(0, 4, "shape").wide(7),
    Widget::number(7, 4, "unison").wide(4),
    Widget::knob(8, 7, "width"),
    Widget::knob(0, 7, "tune"),
    Widget::number(3, 7, "octave").wide(4),
    Widget::face(0, 10, 11, 2, &COPIES_STRIP).shown_above_min("unison"),
    Widget::knob(2, 12, "detune"),
    Widget::knob(6, 12, "stereo"),
    Widget::knob(2, 15, "drift"),
    Widget::knob(6, 15, "drift_speed"),
];

/// The parameter `index` of the Oscillator at `params`, or its default.
fn param_at(params: &[f32], index: usize) -> f32 {
    params
        .get(index)
        .copied()
        .unwrap_or(super::OSCILLATOR.params[index].default)
}

/// The Oscillator's width at `params`, limited as the engine limits it.
fn width_now(params: &[f32]) -> f32 {
    super::basic::limited_width(param_at(params, param_index!(super::OSCILLATOR, "width")))
}

/// The chosen shape at `t`, as the Oscillator plays it at a low note,
/// without the ripple beside a jump.
fn shape_cycle(params: &[f32], _data: &[SlotData], t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let shape = super::basic::shape_number(param_at(params, param_index!(super::OSCILLATOR, "shape")));
    match Basic::from_index(shape) {
        Basic::Sine => oscillator::sine(t),
        Basic::Triangle => oscillator::triangle(t, 0.0),
        Basic::Saw => 2.0 * t - 1.0,
        Basic::Pulse if t < width_now(params) => 1.0,
        Basic::Pulse => -1.0,
    }
}

/// Where the Width handle stands: on the falling edge, at the centre line.
fn width_handle(params: &[f32], _n: usize) -> [f32; 2] {
    [width_now(params), 0.0]
}

#[cfg(test)]
mod tests;
