//! The ring and the mallet against what theory says of them.

use super::*;
use loom_analysis::tone;

const RATE: f32 = 48_000.0;

/// The sound of one mode for `seconds`, after a push of 1 in one sample.
fn rung(hz: f32, decay: f32, rate: f32, seconds: f32) -> Vec<f32> {
    let mut ring: Ring<2> = Ring::new(rate);
    ring.set(0, hz, decay, 0.5);
    (0..(seconds * rate) as usize)
        .map(|i| ring.tick(if i == 0 { 1.0 } else { 0.0 }, 1.0))
        .collect()
}

/// A mode rings at its pitch, at its gain, and falls by 60 dB in its time, at
/// low and high notes and at every rate.
#[test]
fn a_mode_rings_as_set() {
    for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
        for hz in [32.7, 440.0, 8000.0] {
            let sound = rung(hz, 0.8, rate, 1.0);
            let wide = f64::from(rate);
            let found = tone::partial_near(&sound, wide, f64::from(hz), 30.0).unwrap();
            assert!(tone::cents(found, f64::from(hz)).abs() < 0.5, "{hz} Hz: {found}");
            let size = |from: f32| {
                let start = (from * rate) as usize;
                let len = (0.1 * rate) as usize;
                sound[start..start + len].iter().map(|x| x * x).sum::<f32>().sqrt()
            };
            let fell = 20.0 * (size(0.1) / size(0.5)).log10();
            assert!((fell - 30.0).abs() < 0.3, "{hz} Hz fell {fell} dB in 0.4 s");
        }
    }
    let top = rung(440.0, 5.0, RATE, 0.1)
        .into_iter()
        .fold(0.0f32, |a, b| a.max(b.abs()));
    assert!((top - 0.5).abs() < 0.005);
}

/// A mode that is tuned while it rings keeps its height and makes no jump.
#[test]
fn a_moving_pitch_keeps_its_height() {
    let mut ring: Ring<1> = Ring::new(RATE);
    ring.set(0, 100.0, 1000.0, 1.0);
    let mut last = ring.tick(1.0, 1.0);
    let (mut top, mut step) = (0.0f32, 0.0f32);
    for i in 0..48_000 {
        ring.set(0, 100.0 + i as f32 / 48_000.0 * 300.0, 1000.0, 1.0);
        let now = ring.tick(0.0, 1.0);
        top = if i > 40_000 { top.max(now.abs()) } else { top };
        step = step.max((now - last).abs());
        last = now;
    }
    assert!((top - 1.0).abs() < 0.01, "{top}");
    assert!(step < TAU * 400.0 / RATE * 1.02, "{step}");
}

/// A mode too high for the rate is silent, and a stopped ring is at rest.
#[test]
fn silence_is_silent() {
    let mut ring: Ring<2> = Ring::new(RATE);
    ring.set(0, 23_000.0, 1.0, 1.0);
    ring.set(1, 400.0, 1.0, 1.0);
    ring.take(1, 0.0);
    assert!((0..100).all(|_| ring.tick(1.0, 1.0) == 0.0));
    ring.hit(1, 1.0);
    assert!(ring.tick(0.0, 1.0) != 0.0);
    ring.stop();
    assert_eq!(ring.tick(0.0, 1.0), 0.0);
    ring.hit(1, 1e-12);
    ring.rest();
    assert_eq!((ring.re[1], ring.im[1]), (0.0, 0.0));
}

/// One touch adds up to its strength at any rate, and takes half of what rang.
#[test]
fn a_touch_adds_up_to_its_strength() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for seconds in [0.0002, 0.001, 0.007] {
            let mut mallet = Mallet::new();
            assert_eq!(mallet.tick(), (0.0, 1.0));
            mallet.strike(seconds, 0.7, rate);
            let (mut sum, mut kept) = (0.0, 1.0);
            for _ in 0..4000 {
                let (push, keep) = mallet.tick();
                sum += push;
                kept *= keep;
            }
            assert!((sum - 0.7).abs() < 0.03, "{rate} {seconds}: {sum}");
            assert!((kept / LEFT - 1.0).abs() < 0.1, "{kept}");
        }
    }
}

/// What [`wakes`] says is what a mode does after the touch.
#[test]
fn a_touch_wakes_what_its_spectrum_says() {
    for (hz, seconds) in [
        (100.0, 0.003),
        (440.0, 0.002),
        (500.0, 0.002),
        (1000.0, 0.0015),
        (3000.0, 0.0002),
    ] {
        let mut ring: Ring<1> = Ring::new(RATE);
        ring.set(0, hz, 1000.0, 1.0);
        let mut mallet = Mallet::new();
        mallet.strike(seconds, 1.0, RATE);
        let mut top = 0.0f32;
        for i in 0..4800 {
            let out = ring.tick(mallet.tick().0, 1.0);
            top = if i > 1000 { top.max(out.abs()) } else { top };
        }
        let said = wakes(hz, seconds);
        assert!((top - said).abs() < 0.02, "{hz} Hz, {seconds} s: {top}, not {said}");
    }
    assert_eq!(wakes(0.01, 0.001), 1.0);
}

/// The ear's curve is the K-weighting of ITU-R BS.1770 within 1 dB.
#[test]
fn the_ear_is_the_k_weighting() {
    let loud = |hz: f32| {
        let tone: Vec<f32> = (0..48_000).map(|i| (TAU * hz * i as f32 / RATE).sin()).collect();
        tone::loudest(&tone, f64::from(RATE))
    };
    let middle = loud(500.0);
    for hz in [60.0, 125.0, 250.0, 1000.0, 2000.0, 4000.0, 8000.0] {
        let said = 20.0 * f64::from((heard(hz) / heard(500.0)).log10());
        let real = loud(hz) - middle;
        assert!((said - real).abs() < 1.0, "{hz} Hz: {said}, not {real}");
    }
}
