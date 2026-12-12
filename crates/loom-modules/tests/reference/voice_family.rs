//! Reference renders of the voice family's modules.

use super::*;

/// Voice merge's five modes retain a deterministic reference across gate edges.
#[test]
fn voice_merge() {
    Harness::new(&loom_modules::voice::MERGE)
        .reference_outputs(&["out", "gate"])
        .seconds(0.1)
        .bundle_input(
            "in",
            (0..8)
                .map(|voice| {
                    Signal::from_fn(move |frame| (voice as f32 + 1.0) * 0.05 + (frame as f32 * 0.001).sin() * 0.01)
                })
                .collect(),
        )
        .bundle_input(
            "gate",
            (0..8)
                .map(|voice| Signal::from_fn(move |frame| if (frame / 120 + voice) % 3 == 0 { 1.0 } else { 0.0 }))
                .collect(),
        )
        .param_at(0.02, "mode", 1.0)
        .param_at(0.04, "mode", 2.0)
        .param_at(0.06, "mode", 3.0)
        .param_at(0.08, "mode", 4.0)
        .check(reference!("voice_merge"));
}

/// Voice merge with Hand-off set to Retrigger, on the same voices and
/// mode steps as `voice_merge`: each hand-off between held voices drops
/// `gate` for one sample (#804).
#[test]
fn voice_merge_retrigger() {
    Harness::new(&loom_modules::voice::MERGE)
        .reference_outputs(&["out", "gate"])
        .seconds(0.1)
        .param("hand_off", 1.0)
        .bundle_input(
            "in",
            (0..8)
                .map(|voice| {
                    Signal::from_fn(move |frame| (voice as f32 + 1.0) * 0.05 + (frame as f32 * 0.001).sin() * 0.01)
                })
                .collect(),
        )
        .bundle_input(
            "gate",
            (0..8)
                .map(|voice| Signal::from_fn(move |frame| if (frame / 120 + voice) % 3 == 0 { 1.0 } else { 0.0 }))
                .collect(),
        )
        .param_at(0.02, "mode", 1.0)
        .param_at(0.04, "mode", 2.0)
        .param_at(0.06, "mode", 3.0)
        .param_at(0.08, "mode", 4.0)
        .check(reference!("voice_merge_retrigger"));
}

/// Voice assigner: a mono pitch and gate step through 6 notes into 8 voices,
/// so each note's release overlaps the next on another voice.
#[test]
fn voice_assign() {
    Harness::new(&loom_modules::voice::ASSIGN)
        .reference_outputs(&["pitch", "gate", "velocity"])
        .seconds(0.1)
        .param("voices", 8.0)
        .param("mode", 0.0)
        .input("pitch", Signal::from_fn(|frame| (frame / 800) as f32 * 0.02))
        .input(
            "gate",
            Signal::from_fn(|frame| if frame % 800 < 500 && frame < 4800 { 1.0 } else { 0.0 }),
        )
        .input("velocity", Signal::from_fn(|frame| 0.5 + (frame / 800) as f32 * 0.05))
        .check(reference!("voice_assign"));
}

/// Voice split on an 8-voice bundle of tones, one pitch per voice. `first`
/// steps from 1 to 3 to 8, so the outputs move to later voices, and the ones
/// past voice 8 hold the default.
#[test]
fn voice_split() {
    Harness::new(&loom_modules::voice::SPLIT)
        .seconds(0.06)
        .bundle_input(
            "in",
            (0..8)
                .map(|voice| Signal::from_fn(move |frame| (frame as f32 * 0.01 * (voice as f32 + 1.0)).sin() * 0.25))
                .collect(),
        )
        .param_at(0.02, "first", 3.0)
        .param_at(0.04, "first", 8.0)
        .check(reference!("voice_split"));
}

/// Voice spread as voice 3 of 8, so every mode has an offset that is not 0:
/// Even, then Series, then Random with seed 7, on a slow sine. The amount
/// glides from 0.05 to 0.1 in Series, and the mode switches on the sample.
#[test]
fn voice_spread() {
    Harness::new(&loom_modules::voice::SPREAD)
        .seconds(0.06)
        .voice(3, 8)
        .input("in", Signal::from_fn(|frame| (frame as f32 * 0.002).sin() * 0.2))
        .param("amount", 0.05)
        .param("seed", 7.0)
        .param_at(0.02, "mode", 1.0)
        .param_at(0.03, "amount", 0.1)
        .param_at(0.04, "mode", 2.0)
        .check(reference!("voice_spread"));
}
