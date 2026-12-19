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
    for i in 0..PARTS {
        let (plain, body) = wood.tick(if i == 0 { 1.0 } else { 0.0 });
        assert_eq!(plain != 0.0, i == PARTS - 1, "{i}: {plain}");
        assert_eq!(body != 0.0, i == PARTS - 1, "{i}: {body}");
        if i == PARTS - 1 {
            assert!((plain - 1.0).abs() < 0.02, "{plain}");
        }
    }
}

/// The wave without the body loses what lies below the body's low cut, so the slow
/// push of a bow that turns is not heard, while a tone in the range passes.
#[test]
fn the_plain_wave_has_no_slow_push() {
    for body in [VIOLIN, VIOLA, CELLO, BASS, GAMBA, ERHU] {
        let mut wood = Wood::new(&body, 48_000.0);
        // A push that stays: a bow that goes one way.
        let left = (0..48_000).map(|_| wood.tick(1.0).0).last().expect("a second");
        assert!(left.abs() < 1e-3, "{left}");
        let Some(Part::LowCut(cut)) = low_cut(&body) else {
            panic!("a low cut")
        };
        let mut wood = Wood::new(&body, 48_000.0);
        let loudest = |hz: f32, wood: &mut Wood| {
            (0..48_000)
                .map(|i| wood.tick((TAU * hz * i as f32 / 48_000.0).sin()).0.abs())
                .skip(24_000)
                .fold(0.0, f32::max)
        };
        let (below, above) = (loudest(cut / 4.0, &mut wood), loudest(cut * 2.0, &mut wood));
        assert!(below < 0.1 && above > 0.9, "{cut} Hz: {below}, {above}");
    }
}

/// A body dies away at every sample rate, also at low ones where its cut is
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

/// A new body for a string that a bow pushes to one side gives no thump: it starts
/// where the string rests.
#[test]
fn a_new_body_starts_where_the_string_rests() {
    for body in [VIOLIN, VIOLA, CELLO, BASS, GAMBA, ERHU] {
        let mut old = Wood::new(&body, 48_000.0);
        for _ in 0..48_000 {
            let _ = old.tick(0.5);
        }
        let mut new = Wood::after(&sized(&body, 1.1), 48_000.0, &old);
        let loudest = (0..4_800)
            .map(|_| new.tick(0.5))
            .fold(0.0f32, |top, (plain, body)| top.max(plain.abs()).max(body.abs()));
        assert!(loudest < 1e-3, "{loudest}");
        let mut fresh = Wood::new(&sized(&body, 1.1), 48_000.0);
        let thump = (0..4_800).map(|_| fresh.tick(0.5).0.abs()).fold(0.0, f32::max);
        assert!(thump > 0.3, "{thump}");
    }
}
