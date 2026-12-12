//! Reference renders of the pitch family's modules.

use super::*;

/// Reference render for `loom.pitch.scale`: four scales on different roots,
/// stepped by `next`, with one reset, and one reset on the same frame as a
/// next, which gives the first scale.
#[test]
fn pitch_scale() {
    Harness::new(&pitch::SCALE)
        .frames(2_400)
        .param("scales", 4.0)
        .param("root2", 7.0)
        .param("root3", 5.0)
        .param("root4", 2.0)
        .input(
            "clock",
            Signal::from_fn(|frame| trigger(frame >= 100 && frame % 200 < 10)),
        )
        .input(
            "reset",
            Signal::from_fn(|frame| trigger([1_050, 2_000].contains(&frame))),
        )
        .check(reference!("pitch_scale"));
}

/// Reference render for `loom.pitch.quantise`: a slow wave over two octaves
/// around middle C snapped to C major, with hysteresis, and its `changed`
/// pulses.
#[test]
fn pitch_quantise() {
    Harness::new(&pitch::QUANTISE)
        .frames(4_800)
        .scale_tables(c_major_tables())
        .input(
            "in",
            Signal::from_fn(|frame| 0.1 * (std::f32::consts::TAU * frame as f32 / 4_800.0).sin()),
        )
        .check(reference!("pitch_quantise"));
}

/// Reference render for `loom.pitch.math`: a slow wave over two octaves
/// moved 2 steps up C major, a fifth up by the ratio 3 over 2, with an
/// octave down and a 50-cent spread, and a stepped pitch added.
#[test]
fn pitch_math() {
    Harness::new(&pitch::MATH)
        .reference_outputs(&["pitch", "low", "high"])
        .frames(4_800)
        .scale_tables(c_major_tables())
        .param("scale_steps", 2.0)
        .param("ratio_top", 3.0)
        .param("ratio_bottom", 2.0)
        .param("octave", -1.0)
        .param("spread", 50.0)
        .input(
            "pitch",
            Signal::from_fn(|frame| 0.1 * (std::f32::consts::TAU * frame as f32 / 4_800.0).sin()),
        )
        .input("add", Signal::from_fn(|frame| (frame / 1_200) as f32 / 120.0))
        .check(reference!("pitch_math"));
}

/// Reference render for `loom.pitch.quantise` in On trigger mode: the same
/// wave, sampled and held every 300 frames.
#[test]
fn pitch_quantise_on_trigger() {
    Harness::new(&pitch::QUANTISE)
        .frames(4_800)
        .scale_tables(c_major_tables())
        .param("mode", 1.0)
        .input(
            "in",
            Signal::from_fn(|frame| 0.1 * (std::f32::consts::TAU * frame as f32 / 4_800.0).sin()),
        )
        .input("trigger", Signal::from_fn(|frame| trigger(frame % 300 < 10)))
        .check(reference!("pitch_quantise_on_trigger"));
}
