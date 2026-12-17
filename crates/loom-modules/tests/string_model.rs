//! The built-in String model (MT-SRC-10; sound-source-built-ins.md): a
//! burst of noise rings in the Comb Filter's damped loop, after Karplus and
//! Strong. The patch is the one in its example, which a test in `loom-app`
//! keeps equal to the built-in file.

use crate::common;

use common::{Note, SAMPLE_RATE, patch_path, render};
use loom_core::{EngineConfig, OutputSafety, create_engine};
use loom_patch::Patch;

/// The id of the built-in's tile in the example.
const TILE: u32 = 5;

/// The example patch with `params` set on the String model's tile.
fn patch(params: &[(&str, f32)]) -> Patch {
    let mut patch = common::load_patch(&patch_path("string-model.ron"));
    let tile = patch.modules.iter_mut().find(|m| m.id == TILE).expect("the tile");
    for &(name, value) in params {
        tile.params.insert(name.into(), value.into());
    }
    patch
}

/// The left side of `patch` over `seconds`, with `note` held from frame
/// 480 for as long as `held` frames, output safety off.
fn play(patch: &Patch, note: u8, held: usize, seconds: f32) -> Vec<f32> {
    let config = EngineConfig {
        output_safety: OutputSafety::Off,
        ..EngineConfig::with_sample_rate(SAMPLE_RATE)
    };
    let mut parts = create_engine(loom_modules::registry(), config);
    patch.load_into(&mut parts.controller).expect("the patch loads");
    let frames = (seconds * SAMPLE_RATE) as usize;
    let notes = [Note {
        note,
        on: 480,
        off: 480 + held,
    }];
    let (left, _) = render(&mut parts, frames, 512, &notes);
    assert!(left.iter().all(|x| x.is_finite()), "a sample is not finite");
    left
}

/// The root mean square of `x[from..to]`, in seconds.
fn rms(x: &[f32], from: f32, to: f32) -> f32 {
    let span = &x[(from * SAMPLE_RATE) as usize..(to * SAMPLE_RATE) as usize];
    (span.iter().map(|v| v * v).sum::<f32>() / span.len() as f32).sqrt()
}

/// The magnitude of `x` at `hz`, by one bin of a Fourier sum.
fn magnitude(x: &[f32], hz: f64) -> f64 {
    let w = core::f64::consts::TAU * hz / f64::from(SAMPLE_RATE);
    let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (n, v)| {
        let v = f64::from(*v);
        (re + v * (w * n as f64).cos(), im - v * (w * n as f64).sin())
    });
    (re * re + im * im).sqrt()
}

/// The period of `x` in frames near `guess`, from the peak of its
/// autocorrelation, refined between frames by a parabola.
fn period(x: &[f32], guess: f64) -> f64 {
    let lag = |k: usize| x.iter().zip(&x[k..]).map(|(a, b)| f64::from(a * b)).sum::<f64>();
    let low = (guess * 0.9) as usize;
    let high = (guess * 1.1) as usize;
    let best = (low..=high).max_by(|a, b| lag(*a).total_cmp(&lag(*b))).unwrap();
    let (a, b, c) = (lag(best - 1), lag(best), lag(best + 1));
    best as f64 + 0.5 * (a - c) / (a - 2.0 * b + c)
}

/// The string rings at the note's pitch: A4 has a period of 48000 / 440
/// frames, within 0.2% (Karplus and Strong; the Comb Filter keeps its loop
/// in tune as Damping darkens it, filters.md rule 18).
#[test]
fn the_string_rings_at_the_notes_pitch() {
    let out = play(&patch(&[]), 69, 24_000, 0.5);
    let ring = &out[4_800..14_400];
    let expected = f64::from(SAMPLE_RATE) / 440.0;
    let found = period(ring, expected);
    assert!(
        (found / expected - 1.0).abs() < 0.002,
        "period {found}, expected {expected}"
    );
}

/// A pluck dies away, and at one Ring a higher note dies sooner, as on a
/// real string: it goes round the loop more often each second.
#[test]
fn higher_notes_die_sooner() {
    let fall = |note: u8| {
        let out = play(&patch(&[]), note, 480, 1.0);
        rms(&out, 0.6, 0.7) / rms(&out, 0.05, 0.15)
    };
    let (low, high) = (fall(45), fall(69));
    assert!(low < 1.0 && high < 1.0, "both fall: {low}, {high}");
    assert!(high < 0.5 * low, "A4 falls to {high}, A2 to {low}");
}

/// With no note the output is silent: the Low-Pass Gate stays closed.
#[test]
fn with_no_note_it_is_silent() {
    let out = play(&patch(&[]), 60, 0, 0.2);
    assert!(out[..480].iter().all(|v| *v == 0.0));
}

/// Sustain keeps the string sounding while the gate is held: at full
/// Sustain a held note is still loud after a second, and without it the
/// pluck has died away.
#[test]
fn sustain_keeps_a_held_note_sounding() {
    let level = |sustain: f32| {
        let out = play(&patch(&[("Sustain", sustain)]), 57, 96_000, 1.5);
        rms(&out, 1.2, 1.4) / rms(&out, 0.05, 0.15)
    };
    let (plucked, sustained) = (level(0.0), level(1.0));
    assert!(sustained > 0.5, "sustained {sustained}");
    assert!(plucked < 0.2 * sustained, "plucked {plucked}, sustained {sustained}");
}

/// Pick cuts the harmonics a string plucked there lacks: at Pick 6 (a
/// third of the way along) the third harmonic is far weaker than at Pick
/// 16, near the end, while the second harmonic stays (Jaffe and Smith).
#[test]
fn pick_cuts_the_harmonics_of_the_pick_point() {
    let harmonics = |pick: f32| {
        let out = play(&patch(&[("Pick", pick)]), 57, 480, 0.3);
        let ring = &out[1_000..13_000];
        (magnitude(ring, 2.0 * 220.0), magnitude(ring, 3.0 * 220.0))
    };
    let (second_third, third_third) = harmonics(6.0);
    let (second_end, third_end) = harmonics(16.0);
    let third = third_third / third_end;
    let second = second_third / second_end;
    assert!(third < 0.25, "third harmonic kept {third}");
    assert!(second > 0.5, "second harmonic kept {second}");
}

/// A pluck is about as loud at any Ring and note: the Makeup gain undoes
/// the comb's input scaling of 1 - Ring. Measured, a pluck peaks between
/// 0.34 and 0.74 from A2 to A5 and Ring 80% to 99%; the test allows 0.3 to
/// 0.8, so it holds the band without hanging on the last digit.
#[test]
fn a_pluck_is_as_loud_at_any_ring_and_note() {
    for ring in [0.8, 0.9, 0.97, 0.99] {
        for note in [45, 57, 69, 81] {
            let out = play(&patch(&[("Ring", ring)]), note, 480, 0.2);
            let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!((0.3..0.8).contains(&peak), "Ring {ring}, note {note}: peak {peak}");
        }
    }
}
