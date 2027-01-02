//! Unit tests for Chord: whole-number parameters and the mode every
//! source starts in. The entry a step plays is `Pattern::chord_entry_at`'s, tested
//! in kudelma-core.

use super::{CHORD_SEQUENCER, ChordPlayer};
use crate::voice;
use kudelma_core::param_index;

/// A whole-number parameter is rounded into its range, and NaN reads its
/// default.
#[test]
fn whole_numbers_are_rounded_into_their_range() {
    let steps = param_index!(CHORD_SEQUENCER, "steps");
    let octave = param_index!(CHORD_SEQUENCER, "octave");
    assert_eq!(ChordPlayer::whole(steps, f32::NAN), 4);
    assert_eq!(ChordPlayer::whole(steps, 0.0), 1);
    assert_eq!(ChordPlayer::whole(steps, 99.0), 64);
    assert_eq!(ChordPlayer::whole(octave, -3.6), -4);
    assert_eq!(ChordPlayer::whole(octave, f32::INFINITY), 4);
}

/// Every source of notes starts in Poly, with no setting for how many voices
/// there are: Mode alone says it (polyphony, rule 12).
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "edge: reads every module's mode by its shared name (ADR-0080)"
)]
fn every_source_starts_in_poly_and_no_module_counts_voices() {
    let mut sources = 0;
    for descriptor in crate::ALL {
        assert!(descriptor.param_index("voices").is_none(), "{}", descriptor.id);
        let Some((index, count)) = descriptor.voice_count() else {
            continue;
        };
        let spec = &descriptor.params[index];
        assert_eq!((spec.name, spec.default), ("mode", voice::POLY), "{}", descriptor.id);
        assert_eq!(count.voices(spec, spec.default), 8, "{}", descriptor.id);
        sources += 1;
    }
    assert_eq!(sources, 10);
}

/// The descriptor's helpers, run here as well as when the descriptor is
/// built: `input` makes a `Downmix` input, `whole` a whole-number
/// parameter, and `port_default` reads an input's fixed default.
#[test]
fn the_descriptor_helpers_build_what_chord_declares() {
    use kudelma_core::{PortDefault, PortRange, SignalType};
    let clock = super::input(
        "clock",
        "Clock",
        "Each rising edge moves one step, in Clock mode while the phase input has no cable. With no cable in Clock, the module follows the song.",
        SignalType::Gate,
        PortDefault::Value(0.0),
        PortRange::Signal,
    );
    let declared = &CHORD_SEQUENCER.inputs[ChordPlayer::CLOCK_IN];
    assert_eq!(format!("{clock:?}"), format!("{declared:?}"));
    let steps = super::whole("steps", "Steps", "How many steps the lane plays.", 1.0, 64.0, 4.0);
    assert_eq!(steps, CHORD_SEQUENCER.params[ChordPlayer::STEPS]);
    assert_eq!(ChordPlayer::port_default(ChordPlayer::SELECT_IN), 0.0);
}

/// Chord's two outputs are Voice assigner's Pitch and Gate, word for word.
#[test]
fn the_outputs_are_voice_assigners_pitch_and_gate() {
    let theirs = &voice::ASSIGN.outputs[..2];
    assert_eq!(format!("{:?}", CHORD_SEQUENCER.outputs), format!("{theirs:?}"));
}
