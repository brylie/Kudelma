//! Tests for the Phaser's face: its curve, its sweep, and its strip are the
//! sound's own (module-faces.md, A curve that moves by itself).

use super::*;
use kudelma_core::testing::run;
use kudelma_core::{Module, ModuleConfig};
use kudelma_dsp::filter::phaser::notch_hz;

const RATE: f32 = 48_000.0;

/// The module's defaults with `changes`.
fn params(changes: &[(usize, f32)]) -> Vec<f32> {
    let mut params: Vec<f32> = PHASER.params.iter().map(|spec| spec.default).collect();
    for &(index, value) in changes {
        params[index] = value;
    }
    params
}

/// The face's motion.
fn motion() -> ResponseMotion {
    FACE.motion().expect("the curve moves by itself")
}

/// With Feedback at 0 and half Mix, the curve's notches are at the closed
/// form's places, and each is far below the curve a little beside it.
#[test]
fn the_notches_are_where_the_closed_form_puts_them() {
    for (choice, stages) in [(0.0, 2), (1.0, 4), (5.0, 12)] {
        let params = params(&[(Phaser::STAGES, choice), (Phaser::FEEDBACK, 0.0)]);
        for k in 0..stages / 2 {
            let hz = notch_hz(k, params[Phaser::CENTRE], stages, RATE).expect("a notch");
            let (at, beside) = (magnitude(&params, 0, hz, RATE), magnitude(&params, 0, hz * 1.05, RATE));
            assert!(at < -60.0, "{stages} stages, notch {k}: {at} dB");
            assert!(beside > at + 20.0, "{stages} stages, beside notch {k}: {beside} dB");
        }
    }
}

/// The readings the module publishes, put back through the face, give the
/// frequency its stages used: a cable holds the phase at a quarter cycle, so
/// the left side is at the sweep's top end, and the right, half a cycle on,
/// at its low end.
#[test]
fn the_readings_give_the_frequency_the_stages_used() {
    let params = params(&[(Phaser::OFFSET, 180.0)]);
    let mut module = Phaser::new(&ModuleConfig {
        sample_rate: RATE,
        max_block: 512,
    });
    for (index, value) in params.iter().enumerate() {
        module.set_param(index, *value);
    }
    module.reset();
    let (input, phase, mut out) = (vec![0.0; 512], vec![0.25; 512], vec![0.0; 512]);
    run(
        &mut module,
        RATE,
        &[&input, &phase],
        &[true, true],
        &mut [&mut out],
        &[],
    );
    let mut read = [0.0; 2];
    module.displays(&mut read);
    assert!((read[0] - 1.0).abs() < 1e-3, "{read:?}");
    assert_eq!(read[1], ResponseMotion::LEAST, "never 0, which means it has not run");
    let (centre, octaves) = (params[Phaser::CENTRE], params[Phaser::DEPTH]);
    let high = (motion().at)(&params, read[0]);
    assert!((high / (centre * octaves.exp2()) - 1.0).abs() < 0.01, "{high}");
    let middle = (motion().at)(&params, 0.5);
    assert!((middle / centre - 1.0).abs() < 1e-5, "{middle}");
}

/// A still picture has the left side at Centre and the right where Stereo
/// offset puts it: with it, at 0, and at the top end, at 90 degrees.
#[test]
fn a_still_picture_shows_the_offset() {
    assert_eq!(rest(&params(&[(Phaser::OFFSET, 0.0)])), [0.5, 0.5]);
    let [left, right] = rest(&params(&[(Phaser::OFFSET, 90.0)]));
    assert_eq!(left, 0.5);
    assert!((right - 1.0).abs() < 1e-3, "{right}");
}

/// The chain has done half its turn at its own frequency, and the strip has
/// one dot for each notch, whatever Feedback is.
#[test]
fn the_strip_has_a_dot_for_each_notch() {
    for (choice, notches) in [(0.0, 1), (1.0, 2), (5.0, 6)] {
        for feedback in [0.0, -0.9] {
            let params = params(&[(Phaser::STAGES, choice), (Phaser::FEEDBACK, feedback)]);
            assert_eq!(opposite(&params, RATE).len(), notches);
            let half = turn(&params, params[Phaser::CENTRE], RATE);
            assert!((half - 0.5).abs() < 1e-3, "{half}");
        }
    }
}

/// The words count the notches, one for each two stages.
#[test]
fn the_words_count_the_notches() {
    assert_eq!(count_words(&params(&[(Phaser::STAGES, 0.0)])), "2 stages, 1 notch");
    assert_eq!(count_words(&params(&[])), "4 stages, 2 notches");
}
