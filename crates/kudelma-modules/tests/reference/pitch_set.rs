//! Reference renders of the pitch set's modules.

use super::*;
use kudelma_core::{input, output, param};

/// Reference render for `core.pitch.scale`: four scales on different roots,
/// stepped by `next`, with one reset, and one reset on the same frame as a
/// next, which gives the first scale.
#[test]
fn pitch_scale() {
    Harness::new(&pitch::SCALE)
        .frames(2_400)
        .param(param!(pitch::SCALE, "scales"), 4.0)
        .param(param!(pitch::SCALE, "root2"), 7.0)
        .param(param!(pitch::SCALE, "root3"), 5.0)
        .param(param!(pitch::SCALE, "root4"), 2.0)
        .input(
            input!(pitch::SCALE, "trigger"),
            Signal::from_fn(|frame| trigger(frame >= 100 && frame % 200 < 10)),
        )
        .input(
            input!(pitch::SCALE, "reset"),
            Signal::from_fn(|frame| trigger([1_050, 2_000].contains(&frame))),
        )
        .check(reference!("pitch_scale"));
}

/// Reference render for `core.pitch.quantise`: a slow wave over two octaves
/// around middle C snapped to C major, with hysteresis, and its `changed`
/// pulses.
#[test]
fn pitch_quantise() {
    Harness::new(&pitch::QUANTISE)
        .frames(4_800)
        .scale_tables(c_major_tables())
        .input(
            input!(pitch::QUANTISE, "in"),
            Signal::from_fn(|frame| 0.1 * (std::f32::consts::TAU * frame as f32 / 4_800.0).sin()),
        )
        .check(reference!("pitch_quantise"));
}

/// Reference render for `core.pitch.math`: a slow wave over two octaves
/// moved 2 steps up C major, a fifth up by the ratio 3 over 2, with an
/// octave down and a 50-cent spread, and a stepped pitch added.
#[test]
fn pitch_math() {
    Harness::new(&pitch::MATH)
        .reference_outputs(&[
            output!(pitch::MATH, "pitch"),
            output!(pitch::MATH, "low"),
            output!(pitch::MATH, "high"),
        ])
        .frames(4_800)
        .scale_tables(c_major_tables())
        .param(param!(pitch::MATH, "scale_steps"), 2.0)
        .param(param!(pitch::MATH, "ratio_top"), 3.0)
        .param(param!(pitch::MATH, "ratio_bottom"), 2.0)
        .param(param!(pitch::MATH, "octave"), -1.0)
        .param(param!(pitch::MATH, "spread"), 50.0)
        .input(
            input!(pitch::MATH, "pitch"),
            Signal::from_fn(|frame| 0.1 * (std::f32::consts::TAU * frame as f32 / 4_800.0).sin()),
        )
        .input(
            input!(pitch::MATH, "add"),
            Signal::from_fn(|frame| (frame / 1_200) as f32 / 120.0),
        )
        .check(reference!("pitch_math"));
}

/// Reference render for `core.pitch.glide`: four notes, the third of which
/// comes during a slide, with a vibrato that passes through.
#[test]
fn pitch_glide() {
    let harness = Harness::new(&pitch::GLIDE)
        .frames(4_800)
        .param(param!(pitch::GLIDE, "time"), 0.02)
        .input(
            input!(pitch::GLIDE, "pitch"),
            Signal::from_fn(|frame| {
                let note = match frame {
                    0..600 => 0.0,
                    600..2_000 => 7.0,
                    2_000..2_500 => -5.0,
                    _ => 12.0,
                };
                (note + 0.3 * (std::f32::consts::TAU * frame as f32 / 800.0).sin()) / 120.0
            }),
        );
    harness.check(reference!("pitch_glide"));
    // A live edit in the middle of a slide goes on with the same sound.
    assert!(harness.check_copy_state(1_000));
}

/// Reference render for `core.pitch.quantise` in On trigger mode: the same
/// wave, sampled and held every 300 frames.
#[test]
fn pitch_quantise_on_trigger() {
    Harness::new(&pitch::QUANTISE)
        .frames(4_800)
        .scale_tables(c_major_tables())
        .param(param!(pitch::QUANTISE, "mode"), 1.0)
        .input(
            input!(pitch::QUANTISE, "in"),
            Signal::from_fn(|frame| 0.1 * (std::f32::consts::TAU * frame as f32 / 4_800.0).sin()),
        )
        .input(
            input!(pitch::QUANTISE, "trigger"),
            Signal::from_fn(|frame| trigger(frame % 300 < 10)),
        )
        .check(reference!("pitch_quantise_on_trigger"));
}

/// Reference render for `core.pitch.chord`: a root cable that walks up a
/// semitone every 400 frames from C4, a Minor 7 shape in drop 2 with a gate
/// high for the second half, so all four voices of both outputs move.
#[test]
fn pitch_chord() {
    Harness::new(&pitch::CHORD)
        .frames(2_400)
        .param(param!(pitch::CHORD, "shape"), 8.0)
        .param(param!(pitch::CHORD, "drop"), 1.0)
        .input(
            input!(pitch::CHORD, "root"),
            Signal::from_fn(|frame| (frame / 400) as f32 / 120.0),
        )
        .input(
            input!(pitch::CHORD, "gate"),
            Signal::from_fn(|frame| if frame >= 1_200 { 1.0 } else { 0.0 }),
        )
        .check(reference!("pitch_chord"));
}
