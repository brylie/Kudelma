//! Reference renders of the note family's modules.

use super::*;

/// Reference render for `loom.mod.note-values`: one voice climbing a
/// semitone every 10 ms with its gate pulsing, so each name's gate lights
/// in turn and the count follows the gate.
#[test]
fn note_values() {
    Harness::new(&note::NOTE_VALUES)
        .seconds(0.13)
        .input("pitch", Signal::from_fn(|frame| (frame / 480) as f32 / 120.0))
        .input(
            "gate",
            Signal::from_fn(|frame| if frame % 480 < 360 { 1.0 } else { 0.0 }),
        )
        .check(reference!("note_values"));
}

/// Reference render for `loom.note.chord`: four chords in Clock mode, one
/// every 1,200 frames, the library item's progression, on 8 voices in
/// Oldest. The gate falls and rises again in the third chord, and the
/// velocity rises at each step.
#[test]
fn note_chord() {
    use loom_core::{Chord, ChordEntry, ChordRoot, ChordShape, Lane, NoteName, Pattern, SlotData};
    let chord = |root: &str, shape: &str, inversion: Option<u8>| {
        Some(ChordEntry::Chord(Chord {
            root: ChordRoot::Name(NoteName::parse(root).unwrap()),
            shape: ChordShape::parse(shape).unwrap(),
            inversion,
            octave_spread: None,
        }))
    };
    let steps = vec![
        chord("C", "major", Some(2)),
        chord("A", "minor", None),
        chord("F", "major", Some(1)),
        chord("G", "7", None),
    ];
    let lane = SlotData::Pattern(std::sync::Arc::new(
        Pattern::new(vec![Lane::Chords(steps)], Vec::new()).0,
    ));
    Harness::new(&loom_modules::note::CHORD)
        .reference_outputs(&["pitch", "gate", "velocity"])
        .seconds(0.1)
        .data("chords", lane)
        .param("read", 1.0)
        .input("clock", Signal::from_fn(|frame| trigger(frame % 1_200 == 0)))
        .input(
            "gate",
            Signal::from_fn(|frame| if (3_000..3_300).contains(&frame) { 0.0 } else { 1.0 }),
        )
        .input("velocity", Signal::from_fn(|frame| 0.5 + (frame / 1_200) as f32 * 0.1))
        .check(reference!("note_chord"));
}

/// Note Variation: twelve notes over a slow pitch wave in C major, each
/// with a chance to drop, up to 4 ms late, up to half as loud, and up to 2
/// scale steps away.
#[test]
fn note_variation() {
    Harness::new(&loom_modules::note::VARIATION)
        .reference_outputs(&["pitch", "gate", "velocity"])
        .seconds(0.1)
        .scale_tables(c_major_tables())
        .param("chance", 0.8)
        .param("delay", 0.004)
        .param("velocity", 0.5)
        .param("scale_steps", 2.0)
        .param("seed", 11.0)
        .input(
            "pitch",
            Signal::from_fn(|frame| 0.05 * (std::f32::consts::TAU * frame as f32 / 4_800.0).sin()),
        )
        .input(
            "gate",
            Signal::from_fn(|frame| if frame % 400 < 250 { 1.0 } else { 0.0 }),
        )
        .input("velocity", Signal::constant(0.9))
        .check(reference!("note_variation"));
}

/// Note repeat: three keys a fifth apart, Bounce with 5 repeats at a ratio
/// of 0.7 from a 15 ms gap, each copy one scale step up in C major.
#[test]
fn note_repeat() {
    Harness::new(&loom_modules::note::REPEAT)
        .reference_outputs(&["pitch", "gate", "velocity"])
        .seconds(0.1)
        .scale_tables(c_major_tables())
        .param("pattern", 2.0)
        .param("time", 0.015)
        .param("repeats", 5.0)
        .param("ratio", 0.7)
        .param("scale_steps", 1.0)
        .param("gate_length", 0.6)
        .bundle_input(
            "pitch",
            [0, 7, 14]
                .map(|semitones| Signal::constant(semitones as f32 / 120.0))
                .into(),
        )
        .bundle_input(
            "gate",
            (0..3)
                .map(|v| {
                    Signal::from_fn(move |frame| {
                        if (v * 1_500..v * 1_500 + 300).contains(&frame) {
                            1.0
                        } else {
                            0.0
                        }
                    })
                })
                .collect(),
        )
        .check(reference!("note_repeat"));
}

/// Arpeggiator: C, E, and G held, then A added, Up and down over two
/// octaves, one note per clock every 300 frames, Gate length 60 %.
#[test]
fn arpeggiator() {
    Harness::new(&loom_modules::note::ARPEGGIATOR)
        .reference_outputs(&["pitch", "gate", "velocity"])
        .seconds(0.1)
        .param("read", 1.0)
        .transport(TransportSettings::default())
        .param("pattern", 2.0)
        .param("octaves", 2.0)
        .param("gate_length", 0.6)
        .bundle_input(
            "pitch",
            [0, 4, 7, 9]
                .map(|semitones| Signal::constant(semitones as f32 / 120.0))
                .into(),
        )
        .bundle_input(
            "gate",
            (0..4)
                .map(|v| Signal::from_fn(move |frame| if v < 3 || frame >= 2_400 { 1.0 } else { 0.0 }))
                .collect(),
        )
        .bundle_input(
            "velocity",
            (0..4).map(|v| Signal::constant(0.4 + v as f32 * 0.15)).collect(),
        )
        .input(
            "clock",
            Signal::from_fn(|frame| if frame % 300 < 20 { 1.0 } else { 0.0 }),
        )
        .check(reference!("arpeggiator"));
}

/// Note hold: a climbing line of short keys on two input voices, Scaled by
/// 1.5, with `hold` high over the middle third, into 8 voices.
#[test]
fn note_hold() {
    Harness::new(&loom_modules::note::HOLD)
        .reference_outputs(&["pitch", "gate", "velocity"])
        .seconds(0.1)
        .param("length_mode", 3.0)
        .param("factor", 1.5)
        .bundle_input(
            "pitch",
            (0..2)
                .map(|v| Signal::from_fn(move |frame| ((frame / 600) * 2 + v) as f32 / 120.0))
                .collect(),
        )
        .bundle_input(
            "gate",
            (0..2)
                .map(|v| Signal::from_fn(move |frame| if (frame + v * 300) % 600 < 250 { 1.0 } else { 0.0 }))
                .collect(),
        )
        .input(
            "hold",
            Signal::from_fn(|frame| if (1_600..3_200).contains(&frame) { 1.0 } else { 0.0 }),
        )
        .check(reference!("note_hold"));
}

/// Strum: a C major triad struck three times on four input voices (the
/// fourth adds the octave), strummed 4 ms apart, Alternate, into 8 voices.
#[test]
fn strum() {
    let strikes = || Signal::from_fn(|frame| if frame % 1_600 < 1_000 { 1.0 } else { 0.0 });
    Harness::new(&loom_modules::note::STRUM)
        .reference_outputs(&["pitch", "gate", "velocity"])
        .seconds(0.1)
        .param("time", 0.004)
        .param("direction", 2.0)
        .bundle_input(
            "pitch",
            [0, 4, 7, 12]
                .map(|semitones| Signal::constant(semitones as f32 / 120.0))
                .into(),
        )
        .bundle_input("gate", (0..4).map(|_| strikes()).collect())
        .bundle_input(
            "velocity",
            (0..4).map(|v| Signal::constant(0.5 + v as f32 * 0.1)).collect(),
        )
        .check(reference!("strum"));
}

/// Note Filter: six notes climbing an octave each half-step of the range,
/// with soft and loud velocities, split by a range around middle C and a
/// velocity range from 50 %.
#[test]
fn note_filter() {
    Harness::new(&loom_modules::note::FILTER)
        .reference_outputs(&["gate", "rest"])
        .seconds(0.1)
        .param("lowest_note", -7.0)
        .param("highest_note", 7.0)
        .param("lowest_velocity", 0.5)
        .input("pitch", Signal::from_fn(|frame| ((frame / 800) as f32 - 2.5) * 0.04))
        .input(
            "gate",
            Signal::from_fn(|frame| if frame % 800 < 500 && frame < 4800 { 1.0 } else { 0.0 }),
        )
        .input(
            "velocity",
            Signal::from_fn(|frame| if (frame / 800) % 3 == 0 { 0.3 } else { 0.9 }),
        )
        .check(reference!("note_filter"));
}
