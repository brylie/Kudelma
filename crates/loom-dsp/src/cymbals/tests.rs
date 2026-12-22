use super::*;

/// Plays `seconds` of the cymbal with `settings`, struck once at the start.
fn play(settings: &Settings, velocity: f32, seconds: f32) -> Vec<f32> {
    let rate = 48_000.0;
    let mut hat = Cymbal::new(rate, 7);
    (0..(seconds * rate) as usize)
        .map(|i| hat.tick(settings, (i == 0).then_some(velocity)))
        .collect()
}

/// The level from `from` to `to` seconds, in decibels.
fn level(samples: &[f32], from: f32, to: f32) -> f32 {
    let part = &samples[(from * 48_000.0) as usize..(to * 48_000.0) as usize];
    let power = part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32;
    10.0 * (power + 1e-20).log10()
}

/// A closed hi-hat dies far sooner than an open one.
#[test]
fn closed_is_shorter_than_open() {
    let closed = play(&Settings::usual(Instrument::HiHat), 1.0, 1.0);
    let open = play(
        &Settings {
            pedal: 0.0,
            ..Settings::usual(Instrument::HiHat)
        },
        1.0,
        1.0,
    );
    let closed_drop = level(&closed, 0.0, 0.02) - level(&closed, 0.4, 0.5);
    let open_drop = level(&open, 0.0, 0.02) - level(&open, 0.4, 0.5);
    assert!(
        closed_drop > open_drop + 20.0,
        "closed {closed_drop} dB, open {open_drop} dB"
    );
}

/// Every sample is finite and below full scale, for every pedal and place.
#[test]
fn stays_bounded() {
    for pedal in [0.0, 0.5, 0.7, 1.0] {
        for place in [0.0, 1.0] {
            let settings = Settings {
                pedal,
                place,
                ..Settings::usual(Instrument::HiHat)
            };
            let out = play(&settings, 1.0, 0.5);
            assert!(
                out.iter().all(|x| x.is_finite() && x.abs() < 1.0),
                "pedal {pedal} place {place}"
            );
        }
    }
}

/// Half-way, the plates sizzle against each other.
#[test]
fn half_open_sizzles() {
    let mut hat = Cymbal::new(48_000.0, 7);
    let half = Settings {
        pedal: 0.6,
        ..Settings::usual(Instrument::HiHat)
    };
    let mut most: f32 = 0.0;
    for i in 0..4800 {
        hat.tick(&half, (i == 0).then_some(1.0));
        most = most.max(hat.sizzles());
    }
    assert!(most > 0.01, "sizzle {most}");
}

/// Closing the pedal on a ringing open hat claps the plates and stops the ring.
#[test]
fn closing_chokes() {
    let rate = 48_000.0;
    let mut hat = Cymbal::new(rate, 7);
    let open = Settings {
        pedal: 0.0,
        ..Settings::usual(Instrument::HiHat)
    };
    let closed = Settings::usual(Instrument::HiHat);
    let mut out = Vec::new();
    for i in 0..(rate as usize) {
        let settings = if i < 12_000 { &open } else { &closed };
        out.push(hat.tick(settings, (i == 0).then_some(1.0)));
    }
    // The pedal closes at 0.25 s; a quarter second later the ring is gone.
    let before = level(&out, 0.2, 0.25);
    let after = level(&out, 0.45, 0.5);
    assert!(before - after > 30.0, "before {before} dB, after {after} dB");
}

/// The pedal at each sample of a close: open for 0.1 s, then the moves of
/// `foot` from that time on, held at its last value.
fn foot_moves(foot: impl Fn(f32) -> f32) -> f32 {
    let rate = 48_000.0;
    let mut hat = Cymbal::new(rate, 7);
    (0..(0.6 * rate) as usize)
        .map(|i| {
            let t = i as f32 / rate;
            let pedal = if t < 0.1 { 0.0 } else { foot(t - 0.1) };
            hat.tick(
                &Settings {
                    pedal,
                    ..Settings::usual(Instrument::HiHat)
                },
                None,
            )
        })
        .fold(0.0_f32, |most, x| most.max(x.abs()))
}

/// Only a quick, long close claps hard: the chick. A slow close, a nudge
/// across the pressed point, a slow staircase, and one small step of a controller hardly do, while a foot
/// held half-way and then slammed does (cymbal.md, rule 2).
#[test]
fn only_a_quick_close_claps() {
    let slam = foot_moves(|t| if t < 0.005 { 0.0 } else { 1.0 });
    let quick = foot_moves(|t| (t / 0.01).min(1.0));
    let slow = foot_moves(|t| (t / 0.4).min(1.0));
    assert!(quick > 0.8 * slam, "a 10 ms close {quick} against a slam {slam}");
    let nudge = foot_moves(|t| if t < 0.2 { 0.88 } else { 0.92 });
    let stairs = foot_moves(|t| (0.6 + (t / 0.04).floor() * 0.05).min(1.0));
    let step = foot_moves(|t| if t < 0.2 { 0.896 } else { 0.904 });
    let held_then_slammed = foot_moves(|t| if t < 0.2 { 0.5 } else { 1.0 });
    for (name, peak) in [("slow", slow), ("nudge", nudge), ("stairs", stairs), ("step", step)] {
        assert!(peak < 0.2 * slam, "{name} {peak} against a slam {slam}");
    }
    assert!(
        held_then_slammed > 0.5 * slam,
        "held then slammed {held_then_slammed} against {slam}"
    );
}

/// Every cymbal's table of where the modes lie rises, starts at no mode and
/// ends at every mode, and puts each mode inside it.
#[test]
fn the_modes_fill_their_table() {
    for instrument in Instrument::ALL {
        let kind = instrument.kind();
        assert_eq!(kind.modes.first().map(|&(_, n)| n), Some(0.0));
        assert_eq!(kind.modes.last().map(|&(_, n)| n), Some(MODES as f32));
        assert!(kind.modes.windows(2).all(|w| w[1].0 > w[0].0 && w[1].1 > w[0].1));
        let mut last = 0.0;
        for (k, hz) in kind.naturals().into_iter().enumerate() {
            assert!(hz > last && hz <= kind.highest(), "mode {k} at {hz}");
            last = hz;
        }
    }
}

/// The cheap damping a moving pedal uses gives each mode the turn that
/// mixing the open and the closed loss gives, in its angle and its shrink.
#[test]
fn the_quick_damping_rings_as_long() {
    let rate = 48_000.0;
    let mut hat = Cymbal::new(rate, 1);
    let settings = Settings::usual(Instrument::HiHat);
    let _ = hat.tick(&settings, Some(0.5));
    for (ring, press) in [(1.0, 0.0), (1.0, 1.0), (2.0, 0.3), (0.5, 0.7)] {
        for k in [0, LOW - 1, LOW, MODES / 2, MODES - 1] {
            let [open, closed] = hat.losses[k];
            let seconds = LN_1000 / (rate * ((1.0 - press) * open / ring + press * closed));
            let (cos, sin) = hat.damp(k, ring, press, 0.0);
            let (want_cos, want_sin) = turn(hat.hz[k], seconds, rate).unwrap_or((0.0, 0.0));
            assert!((cos - want_cos).abs() < 1e-6, "mode {k}: cos {cos} against {want_cos}");
            assert!((sin - want_sin).abs() < 1e-6, "mode {k}: sin {sin} against {want_sin}");
        }
    }
}

/// How bright a stretch of sound is: the level of its slope against its
/// level, which grows with the share of high tones.
fn brightness(samples: &[f32], from: f32, to: f32) -> f32 {
    let part = &samples[(from * 48_000.0) as usize..(to * 48_000.0) as usize];
    let slope: f32 = part.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
    let power: f32 = part.iter().map(|x| x * x).sum();
    (slope / (power + 1e-20)).sqrt()
}

/// On closed plates, a harder stroke rings brighter after it lands, not
/// only in its first milliseconds, as in both recorded hats (cymbal.md,
/// the pressed hiss).
#[test]
fn a_harder_stroke_rings_brighter_closed() {
    let closed = Settings::usual(Instrument::HiHat);
    let soft = brightness(&play(&closed, 0.3, 0.2), 0.02, 0.15);
    let hard = brightness(&play(&closed, 1.0, 0.2), 0.02, 0.15);
    assert!(hard > 1.1 * soft, "hard {hard} against soft {soft}");
}

/// The chick swells: the rims meet over a few milliseconds, so a slammed
/// pedal with no stroke takes several milliseconds to reach its loudest, as
/// both recorded hats do (cymbal.md, the chick).
#[test]
fn the_chick_swells() {
    let rate = 48_000.0;
    let mut hat = Cymbal::new(rate, 7);
    let out: Vec<f32> = (0..(0.2 * rate) as usize)
        .map(|i| {
            let pedal = if i < (0.1 * rate) as usize { 0.0 } else { 1.0 };
            hat.tick(
                &Settings {
                    pedal,
                    ..Settings::usual(Instrument::HiHat)
                },
                None,
            )
        })
        .collect();
    // The level over each millisecond from the slam on.
    let ms: Vec<f32> = out[(0.1 * rate) as usize..]
        .chunks(48)
        .map(|c| c.iter().map(|x| x * x).sum::<f32>())
        .collect();
    let loudest = ms
        .iter()
        .enumerate()
        .fold((0, 0.0), |b, (i, &p)| if p > b.1 { (i, p) } else { b });
    assert!(loudest.0 >= 4, "loudest {} ms after the slam", loudest.0);
}

/// The level of a band of `samples` around `hz`, over each 10 ms from 0.2 to
/// 1.2 s, in dB, with its straight fall taken away.
fn drift_of(samples: &[f32], hz: f32) -> Vec<f32> {
    let mut band = svf::Svf::new();
    // About a third of an octave wide.
    let filter = svf::Coefficients::new(hz, 0.25, 48_000.0);
    let passed: Vec<f32> = samples.iter().map(|&x| band.tick(x, filter).band).collect();
    let levels: Vec<f32> = passed[9600..57_600]
        .chunks(480)
        .map(|c| 10.0 * (c.iter().map(|x| x * x).sum::<f32>() / 480.0 + 1e-20).log10())
        .collect();
    let n = levels.len() as f32;
    let mean_t = (n - 1.0) / 2.0;
    let mean = levels.iter().sum::<f32>() / n;
    let slope = levels
        .iter()
        .enumerate()
        .map(|(t, l)| (t as f32 - mean_t) * (l - mean))
        .sum::<f32>()
        / levels
            .iter()
            .enumerate()
            .map(|(t, _)| (t as f32 - mean_t).powi(2))
            .sum::<f32>();
    levels
        .iter()
        .enumerate()
        .map(|(t, l)| l - mean - slope * (t as f32 - mean_t))
        .collect()
}

/// Open, the top of the wash drifts, and its bands drift on their own, not
/// together, which would sound like a tremolo (cymbal.md, the wash's drift).
#[test]
fn the_wash_drifts_band_by_band() {
    let open = play(
        &Settings {
            pedal: 0.0,
            ..Settings::usual(Instrument::HiHat)
        },
        0.6,
        1.3,
    );
    let top = drift_of(&open, 16_000.0);
    let next = drift_of(&open, 11_000.0);
    let spread = |d: &[f32]| (d.iter().map(|x| x * x).sum::<f32>() / d.len() as f32).sqrt();
    assert!(spread(&top) > 1.5, "the top band strays {} dB", spread(&top));
    let together =
        top.iter().zip(&next).map(|(a, b)| a * b).sum::<f32>() / (spread(&top) * spread(&next) * top.len() as f32);
    assert!(together.abs() < 0.6, "the bands drift together: {together}");
}
