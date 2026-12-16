//! What the wooden body does to a steady wave.

use super::*;

/// How much louder a wave at `hz` comes out, in decibels.
fn gain(hz: f32, rate: f32) -> f32 {
    let mut wood = Wood::new(&VIOLA, rate);
    let mut top = 0.0f32;
    for i in 0..rate as usize {
        let (_, out) = wood.tick((f64::from(TAU) * f64::from(hz) * i as f64 / f64::from(rate)).sin() as f32);
        if i > rate as usize / 2 {
            top = top.max(out.abs());
        }
    }
    20.0 * top.log10()
}

/// Its peaks stand above the dip between them, and both ends are cut.
#[test]
fn the_body_has_its_peaks() {
    let dip = gain(585.0, 48_000.0);
    for hz in [245.0, 360.0, 450.0, 780.0, 2100.0] {
        let peak = gain(hz, 48_000.0);
        assert!(peak > dip + 6.0, "{hz} Hz: {peak} dB, and {dip} dB in the dip");
    }
    assert!(gain(40.0, 48_000.0) < -15.0);
    assert!(gain(12_000.0, 48_000.0) < -10.0);
}

/// It is the same body at every sample rate.
#[test]
fn the_body_is_the_same_at_every_rate() {
    for hz in [100.0, 245.0, 450.0, 585.0, 1000.0, 2100.0, 5000.0] {
        let here = gain(hz, 48_000.0);
        for rate in [44_100.0, 96_000.0] {
            let there = gain(hz, rate);
            assert!((here - there).abs() < 1.0, "{hz} Hz at {rate}: {there}, not {here}");
        }
    }
}

/// The wave without the body comes out as late as the one with it.
#[test]
fn both_waves_come_out_together() {
    let mut wood = Wood::new(&VIOLA, 48_000.0);
    for i in 0..20 {
        let (plain, body) = wood.tick(if i == 0 { 1.0 } else { 0.0 });
        assert_eq!(plain, if i == PARTS - 1 { 1.0 } else { 0.0 }, "{i}");
        assert_eq!(body != 0.0, i >= PARTS - 1, "{i}: {body}");
    }
}

/// A body dies away at every sample rate the lab takes, even where its cut is
/// above half of the rate.
#[test]
fn every_body_is_stable_at_every_rate() {
    for body in [VIOLIN, VIOLA, CELLO, BASS, GAMBA, ERHU] {
        for rate in [8_000.0, 11_025.0, 12_000.0, 16_000.0, 48_000.0, 192_000.0] {
            let mut wood = Wood::new(&sized(&body, 0.9), rate);
            let sound: Vec<f32> = (0..rate as usize)
                .map(|i| wood.tick(if i == 0 { 1.0 } else { 0.0 }).1)
                .collect();
            let end = &sound[sound.len() - 100..];
            assert!(end.iter().all(|x| x.abs() < 1e-3), "{rate}: {}", end[0]);
        }
    }
}
