//! Unison against its theory: the level, the pitches and their centre, the
//! drift, the first places, and the way back to one copy.

use super::*;
use crate::hard_sync::Shape;
use crate::oscillator::sine;

/// The sample rate of these tests.
const RATE: f32 = 48_000.0;

/// `copies` copies, detuned by `detune` cents, with no drift.
fn still(copies: f32, detune: f64) -> Settings {
    Settings {
        copies,
        detune,
        drift: 0.0,
        ..Settings::DEFAULT
    }
}

/// The number `asked` for, smoothed as a caller smooths a parameter: by
/// 0.4% of the way each frame, and all of it once near.
fn smoothed(count: &mut f32, asked: f32) -> f32 {
    *count = if (asked - *count).abs() < 1e-3 {
        asked
    } else {
        *count + 0.004 * (asked - *count)
    };
    *count
}

/// Seconds as frames.
fn frames(seconds: f64) -> usize {
    (seconds * f64::from(RATE)) as usize
}

/// Every number of copies from 1 to 8, in steps of a tenth.
fn counts() -> impl Iterator<Item = f32> {
    (10..=80).map(|tenths| tenths as f32 / 10.0)
}

/// The mean power of `settings` copies of a sine at `hz`, over `seconds` and
/// eight seeds.
fn power(settings: Settings, hz: f64, seconds: f64) -> f64 {
    let step = hz / f64::from(RATE);
    let count = frames(seconds);
    let mut sum = 0.0;
    for seed in 1..=8 {
        let mut unison = Unison::new(RATE, seed);
        let mut phase = 0.0_f64;
        for _ in 0..count {
            let out: f64 = unison
                .tick(settings, step)
                .iter()
                .map(|copy| f64::from(copy.gain * sine((phase + copy.now) as f32)))
                .sum();
            sum += out * out;
            phase = (phase + step).fract();
        }
    }
    sum / (8 * count) as f64
}

/// The level of a sine made of `copies` at their places now, over that of
/// one sine: the length of the sum of their arrows.
fn level(copies: &Copies) -> f64 {
    let (x, y) = copies.iter().fold((0.0, 0.0), |(x, y), copy| {
        let (sin, cos) = (core::f64::consts::TAU * copy.now).sin_cos();
        (x + f64::from(copy.gain) * cos, y + f64::from(copy.gain) * sin)
    });
    f64::hypot(x, y)
}

/// From 1 to 8 copies, and between, the power stays that of one sine, within
/// half a decibel, over several beats.
#[test]
fn the_level_holds_at_every_number_of_copies() {
    for copies in [1.0, 1.3, 1.5, 1.8, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 6.4, 7.0, 7.5, 8.0] {
        // At 880 Hz and 50 cents the slowest beat is about 7 Hz.
        let decibels = 10.0 * (power(still(copies, 50.0), 880.0, 2.0) / 0.5).log10();
        assert!(decibels.abs() < 0.5, "{copies} copies: {decibels} dB");
    }
}

/// The squares of the gains add up to 1 at every number of copies, and stay
/// near it on the way from one to another.
#[test]
fn the_power_of_the_gains_stays_one() {
    for copies in counts() {
        let sum: f32 = Unison::new(RATE, 1)
            .tick(still(copies, 14.0), 0.004)
            .iter()
            .map(|copy| copy.gain * copy.gain)
            .sum();
        assert!((sum - 1.0).abs() < 1e-5, "{copies} copies: {sum}");
    }
    let (mut unison, mut count, mut farthest) = (Unison::new(RATE, 1), 1.0, 0.0_f32);
    for i in 0..frames(0.5) {
        let asked = [1.0, 8.0, 3.2, 1.0, 5.0, 2.7, 7.0, 1.0][i / 3_000 % 8];
        let sum: f32 = unison
            .tick(still(smoothed(&mut count, asked), 14.0), 0.004)
            .iter()
            .map(|copy| copy.gain * copy.gain)
            .sum();
        farthest = farthest.max((sum - 1.0).abs());
    }
    // The gains move on straight lines, which cut the corner of a circle: the
    // widest jump, from 1 copy to 8, dips by half a dB, for about a millisecond.
    assert!(farthest < 0.12, "{farthest}");
}

/// The centre of the pitches, weighted by power, is the oscillator's at every
/// number of copies, and the outer two reach the detune at each whole one.
#[test]
fn the_pitches_stay_centred() {
    let mut farthest = 0.0_f64;
    for copies in counts() {
        let mut unison = Unison::new(RATE, 1);
        unison.tick(still(copies, 100.0), 0.004);
        let shown = || (0..MOST_COPIES).filter_map(|copy| unison.shown(copy));
        let power: f64 = shown().map(|(_, level)| f64::from(level * level)).sum();
        let centre = shown()
            .map(|(cents, level)| cents * f64::from(level * level))
            .sum::<f64>()
            / power;
        farthest = farthest.max(centre.abs());
        if copies.fract() == 0.0 && copies > 1.0 {
            let cents: Vec<f64> = shown().map(|(cents, _)| cents).collect();
            assert_eq!(cents.first(), Some(&-100.0));
            assert_eq!(cents.last(), Some(&100.0));
            let gap = cents[1] - cents[0];
            assert!(
                cents.windows(2).all(|two| (two[1] - two[0] - gap).abs() < 1e-4),
                "{cents:?}"
            );
        }
    }
    assert!(farthest < 1e-3, "{farthest} cents of 100 off the pitch");
}

/// No pitch jumps while the number of copies sweeps, so a copy that comes in
/// moves the others smoothly.
#[test]
fn the_pitches_move_smoothly_as_copies_come_in() {
    let at = |copies: f32| {
        let mut unison = Unison::new(RATE, 1);
        unison.tick(still(copies, 100.0), 0.004);
        core::array::from_fn::<_, MOST_COPIES, _>(|copy| unison.shown(copy).map(|(cents, _)| cents))
    };
    let mut last = at(1.0);
    for hundredths in 101..=800 {
        let now = at(hundredths as f32 / 100.0);
        for (last, now) in last.iter().zip(&now) {
            if let (Some(last), Some(now)) = (last, now) {
                assert!((now - last).abs() < 2.1, "from {last} to {now} at {hundredths}");
            }
        }
        last = now;
    }
}

/// Each copy gathers the cycles its detune says, so after a second it is
/// ahead or behind by its beat in hertz.
#[test]
fn the_copies_beat_as_their_detune_says() {
    let (hz, detune) = (440.0, 14.0);
    let mut unison = Unison::new(RATE, 3);
    unison.tick(still(5.0, detune), hz / f64::from(RATE));
    let mut turned = [0.0; 5];
    for _ in 0..frames(1.0) {
        let copies = unison.tick(still(5.0, detune), hz / f64::from(RATE));
        assert_eq!(copies.iter().count(), 5);
        for (turned, copy) in turned.iter_mut().zip(copies.iter()) {
            let moved = copy.now - copy.before;
            *turned += moved - moved.round();
        }
    }
    for (k, turned) in turned.iter().enumerate() {
        let cents = detune * (k as f64 - 2.0) / 2.0;
        let beat = hz * (2.0_f64.powf(cents / 1200.0) - 1.0);
        assert!((turned - beat).abs() < 1e-6, "copy {k}: {turned} for {beat}");
    }
}

/// The drift at 0.3 has a standard deviation near 3 cents, is never past 6,
/// and moves slowly.
#[test]
fn the_drift_wanders_slowly_by_a_few_cents() {
    let settings = Settings {
        drift: 0.3,
        ..still(8.0, 0.0)
    };
    let (mut squares, mut count) = (0.0, 0.0);
    for seed in 1..=8 {
        let mut unison = Unison::new(RATE, seed);
        let mut last = [None; 8];
        for _ in 0..frames(10.0) / 32 {
            for _ in 0..32 {
                unison.tick(settings, 0.001);
            }
            for (k, last) in last.iter_mut().enumerate() {
                let (cents, _) = unison.shown(k).expect("eight copies play");
                assert!(cents.abs() <= 6.01, "{cents}");
                if let Some(last) = last.replace(cents) {
                    let most = 1.3 * Settings::DEFAULT.drift_speed / 1_500.0;
                    assert!((cents - last).abs() <= most * 1.001, "a step of {}", cents - last);
                }
                squares += cents * cents;
                count += 1.0;
            }
        }
    }
    let deviation = f64::sqrt(squares / count);
    assert!((2.2..3.2).contains(&deviation), "{deviation} cents");
}

/// The drift goes the same way at the same times at every sample rate, so
/// Drift speed is in cents a second whatever the rate.
#[test]
fn the_drift_is_the_same_at_every_sample_rate() {
    let settings = Settings {
        drift: 1.0,
        ..still(4.0, 0.0)
    };
    // Where four copies are at each tenth of a second.
    let path = |rate: f32| -> Vec<f64> {
        let mut unison = Unison::new(rate, 1);
        let mut path = Vec::new();
        for _ in 0..100 {
            for _ in 0..(rate / 10.0) as usize {
                unison.tick(settings, 0.001);
            }
            path.extend((0..4).filter_map(|copy| unison.shown(copy)).map(|(cents, _)| cents));
        }
        path
    };
    let at_48 = path(RATE);
    for rate in [44_100.0, 192_000.0] {
        let apart = at_48
            .iter()
            .zip(path(rate))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(apart < 0.05, "{rate} Hz: {apart} cents apart");
    }
}

/// A number of copies that jumps, as a square wave on Unison makes it, takes
/// the gains as long at every sample rate.
#[test]
fn the_gains_take_as_long_at_every_sample_rate() {
    for rate in [44_100.0, RATE, 192_000.0] {
        let mut unison = Unison::new(rate, 1);
        unison.tick(still(1.0, 14.0), 0.004);
        let there = |copies: &Copies| {
            copies.iter().count() == 8
                && copies
                    .iter()
                    .all(|copy| (copy.gain - 8.0_f32.sqrt().recip()).abs() < 1e-4)
        };
        let frames = (0..1_000)
            .take_while(|_| !there(&unison.tick(still(8.0, 14.0), 0.004)))
            .count();
        let seconds = frames as f64 / f64::from(rate);
        assert!((seconds / TICK_SECONDS - 1.0).abs() < 0.03, "{rate} Hz: {seconds} s");
    }
}

/// No place ever jumps, whatever the settings do, a copy that leaves and
/// comes back included.
#[test]
fn no_change_moves_a_place() {
    let mut unison = Unison::new(RATE, 5);
    let step = 0.01;
    for i in 0..frames(0.5) {
        let settings = Settings {
            copies: [6.0, 1.0, 3.5, 8.0][i / 1_100 % 4],
            detune: if i / 500 % 2 == 0 { 0.0 } else { MOST_DETUNE },
            drift: if i / 700 % 2 == 0 { 0.0 } else { 1.0 },
            drift_speed: DRIFT_SPEEDS[i / 900 % 2],
            stereo: 0.0,
        };
        for copy in unison.tick(settings, step).iter() {
            let moved = copy.now - copy.before;
            let moved = moved - moved.round();
            // 120 cents is 7.2% of a step.
            assert!(moved.abs() <= 0.072 * step, "frame {i}: {moved}");
        }
    }
}

/// A new seed moves no place while copies play, and changes how they drift.
/// While the plain wave plays, it starts the copies again where a new unison of
/// that seed does.
#[test]
fn a_new_seed_moves_no_place() {
    let settings = Settings {
        copies: 8.0,
        detune: 14.0,
        drift: 1.0,
        ..Settings::DEFAULT
    };
    let (mut kept, step) = (Unison::new(RATE, 5), 0.01);
    for _ in 0..1_000 {
        kept.tick(settings, step);
    }
    let mut other = kept;
    other.reseed(6);
    assert_eq!(kept.tick(settings, step), other.tick(settings, step), "a jump");
    let mut apart = false;
    for i in 0..frames(2.0) {
        let copies = other.tick(settings, step);
        apart |= copies != kept.tick(settings, step);
        for copy in copies.iter() {
            let moved = copy.now - copy.before;
            assert!((moved - moved.round()).abs() <= 0.072 * step, "frame {i}: {moved}");
        }
    }
    assert!(apart, "the new seed drifts its own way");

    let mut plain = Unison::new(RATE, 5);
    plain.reseed(6);
    assert_eq!(plain, Unison::new(RATE, 6));
}

/// While the number of copies glides, no gain steps.
#[test]
fn the_gains_glide_with_the_number() {
    let (mut unison, mut count) = (Unison::new(RATE, 1), 1.0);
    unison.tick(still(1.0, 14.0), 0.004);
    let mut last: Option<f32> = None;
    for i in 0..frames(1.0) {
        let asked = [1.0, 8.0, 1.0, 3.3, 4.0, 2.0][i / 3_000 % 6];
        let total = unison
            .tick(still(smoothed(&mut count, asked), 14.0), 0.004)
            .iter()
            .map(|copy| copy.gain)
            .sum();
        if let Some(last) = last.replace(total) {
            let moved = f32::abs(total - last);
            assert!(moved < 0.02, "frame {i}: {moved}");
        }
    }
}

/// Back at one copy, its place comes home without a jump, and then the plain
/// wave plays. A new start plays the same copies as the first.
#[test]
fn one_copy_comes_home_to_the_plain_wave() {
    let mut unison = Unison::new(RATE, 1);
    assert!(unison.is_plain());
    let first = unison.tick(still(4.0, 14.0), 0.004);
    assert_eq!(first.iter().count(), 4, "a new note has no glide");
    for _ in 0..20_000 {
        unison.tick(still(4.0, 14.0), 0.004);
    }
    let mut taken = 0;
    while !unison.is_plain() {
        for copy in unison.tick(still(1.0, 14.0), 0.004).iter() {
            let moved = copy.now - copy.before;
            assert!((moved - moved.round()).abs() < 0.01 * 0.004);
        }
        taken += 1;
        // Half a cycle at 5 cents of 192 Hz takes 0.9 s.
        assert!(taken < frames(1.0), "it never came home");
    }
    assert!(unison.tick(still(1.0, 14.0), 0.004).is_plain());
    unison.reset();
    assert_eq!(unison.tick(still(4.0, 14.0), 0.004), first);
}

/// A note starts at the level of one sine, within 1.5 dB up to three copies
/// and 2.5 dB for more, on every seed: no peak, and no hole.
#[test]
fn a_note_starts_at_the_level_of_one_sine() {
    for copies in counts() {
        let mut most = 0.0_f64;
        for seed in 1..=500 {
            let now = Unison::new(RATE, seed).tick(still(copies, 14.0), 0.004);
            most = most.max((20.0 * level(&now).log10()).abs());
        }
        let limit = if copies <= 3.0 { 1.5 } else { 2.5 };
        assert!(most < limit, "{copies} copies: {most} dB");
    }
}

/// Copies start at places of their own, which the seed picks.
#[test]
fn the_copies_start_apart() {
    let places = |seed| {
        let copies = Unison::new(RATE, seed).tick(still(8.0, 14.0), 0.004);
        core::array::from_fn::<f64, 8, _>(|k| copies.all[k].now)
    };
    let (one, two) = (places(1), places(2));
    assert_eq!(one, places(1));
    for k in 1..8 {
        assert_ne!(one[k], two[k]);
        for other in 0..k {
            assert_ne!(one[k], one[other]);
        }
    }
}

/// The table of turns is what its description says.
#[test]
fn the_turns_are_arc_tangents() {
    for (k, turn) in TURNS.iter().enumerate() {
        let exact = (1.0 / f64::sqrt((k + 1) as f64)).atan() / core::f64::consts::TAU;
        assert!((turn - exact).abs() < 1e-6, "{k}: {turn} for {exact}");
    }
}

/// The copies as one wave are the sum of the copies, and jump where one does.
#[test]
fn together_is_the_sum() {
    let copies = Unison::new(RATE, 1).tick(still(3.0, 14.0), 0.004);
    let together = Together {
        wave: Shape::Saw,
        copies,
    };
    let sum: f64 = copies
        .iter()
        .map(|copy| f64::from(copy.gain) * (2.0 * (0.3 + copy.now).fract() - 1.0))
        .sum();
    assert!((together.value(0.3) - sum).abs() < 1e-12);
    let place = copies.all[1].now;
    assert!(together.jumps(1.0 - place - 0.001, 1.0 - place + 0.001));
}

/// Wild settings and steps leave finite places and gains.
#[test]
fn wild_values_stay_finite() {
    let mut unison = Unison::new(f32::NAN, 1);
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e300, -1e300, 0.1] {
        for _ in 0..100 {
            let settings = Settings {
                copies: value as f32,
                detune: value,
                drift: value,
                drift_speed: value,
                stereo: value as f32,
            };
            for copy in unison.tick(settings, value).iter() {
                assert!((0.0..1.0).contains(&copy.now), "{copy:?}");
                assert!(copy.gain.is_finite(), "{copy:?}");
            }
        }
    }
}

/// At 0 both sides are the mono copies, to the bit, and the left side is the
/// mono one's code at every setting.
#[test]
fn with_no_stereo_both_sides_are_the_mono_one() {
    let mut unison = Unison::new(RATE, 3);
    for i in 0..20_000 {
        let copies = 1.0 + 7.0 * (i as f32 / 20_000.0);
        for copy in unison.tick(still(copies, 14.0), 0.004).iter() {
            assert_eq!(copy.gain.to_bits(), copy.right.to_bits());
        }
    }
}

/// At every number of copies each side alone has the power of the mono sum, so
/// the image leans to neither side, and the outer copies of a full stereo play
/// on one side alone.
#[test]
fn the_sides_keep_the_power_and_the_middle() {
    for tenth in 10..=80 {
        for stereo in [0.3, 1.0] {
            let settings = Settings {
                stereo,
                ..still(tenth as f32 / 10.0, 14.0)
            };
            let mut unison = Unison::new(RATE, 1);
            let copies = unison.tick(settings, 0.004);
            let power = |gain: fn(&CopyAt) -> f32| copies.iter().map(|copy| gain(copy).powi(2)).sum::<f32>();
            for side in [power(|copy| copy.gain), power(|copy| copy.right)] {
                assert!((side - 1.0).abs() < 1e-4, "{tenth}, {stereo}: {side}");
            }
            if stereo == 1.0 && tenth >= 20 {
                let outer = copies.iter().next().unwrap();
                assert!(outer.right < 1e-3 && outer.gain > 0.0, "{outer:?}");
            }
        }
    }
}

/// Over half a minute, with the copies at rest in their places, each side of a
/// sine measures as loud as the mono sum of it, not only by its gains.
#[test]
fn each_side_sounds_as_loud_as_mono() {
    let settings = Settings {
        stereo: 1.0,
        ..still(7.0, 14.0)
    };
    let mut unison = Unison::new(RATE, 1);
    let (mut power, mut phase) = ([0.0f64; 2], 0.0f64);
    let frames = (30.0 * RATE) as usize;
    let step = 440.0 / f64::from(RATE);
    for _ in 0..frames {
        let mut sides = [0.0; 2];
        for copy in unison.tick(settings, step).iter() {
            let value = (core::f64::consts::TAU * (phase + copy.now)).sin();
            sides[0] += f64::from(copy.gain) * value;
            sides[1] += f64::from(copy.right) * value;
        }
        for (power, side) in power.iter_mut().zip(sides) {
            *power += side * side;
        }
        phase = wrap(phase + step);
    }
    for power in power {
        // A sine's own power is a half.
        let level = 10.0 * (2.0 * power / frames as f64).log10();
        assert!(level.abs() < 0.2, "{level} dB");
    }
}

/// A stereo below 0 is the same spread with the sides changed over, to the
/// bit.
#[test]
fn a_negative_stereo_mirrors_the_sides() {
    let play = |stereo| {
        let mut unison = Unison::new(RATE, 3);
        let settings = Settings {
            stereo,
            ..still(3.4, 14.0)
        };
        let frames: Vec<Vec<CopyAt>> = (0..2_000)
            .map(|_| unison.tick(settings, 0.004).iter().copied().collect())
            .collect();
        frames.concat()
    };
    for (one, other) in play(0.7).iter().zip(play(-0.7)) {
        assert_eq!((one.gain, one.right, one.now), (other.right, other.gain, other.now));
    }
}
