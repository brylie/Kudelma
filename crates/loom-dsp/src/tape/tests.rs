use super::*;

/// The wow and the flutter apart add up to the whole offset.
#[test]
fn the_wobble_parts_add_up() {
    let (mut whole, mut parts) = (Wobble::new(7, 0.25, 48_000.0), Wobble::new(7, 0.25, 48_000.0));
    for _ in 0..100_000 {
        let (wow, flutter) = parts.tick_parts();
        assert_eq!(whole.tick(), wow + flutter);
        assert!(wow.abs() <= 0.003 && flutter.abs() <= 0.000_05);
    }
}

/// The wobble's offset stays within 3.05 ms, and its slope, the pitch change,
/// within 1.1%, over minutes of random values (delay-effect.md, rule 20).
#[test]
fn the_wobble_is_bounded_in_reach_and_in_slope() {
    for (seed, start) in [(1, 0.0), (2, 0.25), (0xDEAD_BEEF, 0.0)] {
        let rate = 48_000.0;
        let mut wobble = Wobble::new(seed, start, rate);
        let mut last = wobble.tick();
        let mut most: f64 = 0.0;
        let mut steepest: f64 = 0.0;
        for _ in 0..(rate as usize * 120) {
            let now = wobble.tick();
            most = most.max(now.abs());
            steepest = steepest.max((now - last).abs() * f64::from(rate));
            last = now;
        }
        assert!(most <= WOBBLE_MOST, "reach {most}");
        assert!(steepest <= 0.011, "slope {steepest}");
        // It does move: a wobble that never moves would pass the bounds too.
        assert!(most > 0.001 && steepest > 0.003, "{most} {steepest}");
    }
}

/// The same seed gives the same wobble after a reset, and another seed or
/// start gives another.
#[test]
fn the_wobble_is_seeded() {
    let rate = 48_000.0;
    let run = |wobble: &mut Wobble| (0..10_000).map(|_| wobble.tick()).collect::<Vec<_>>();
    let mut a = Wobble::new(7, 0.0, rate);
    let first = run(&mut a);
    a.reset();
    assert_eq!(run(&mut a), first);
    assert_ne!(run(&mut Wobble::new(8, 0.0, rate)), first);
    assert_ne!(run(&mut Wobble::new(7, 0.25, rate)), first);
}

/// The stage's level in dB on a quiet sine at `hz`, once it has settled. The
/// sine is quiet, so the curve bends it by less than 0.001 dB.
fn stage_db(hz: f32, low_pass_hz: f32, high_pass_hz: f32, rate: f32) -> f64 {
    let loss = LossCoefficients::new(low_pass_hz, high_pass_hz, rate);
    let mut stage = Stage::new();
    let step = TAU * f64::from(hz) / f64::from(rate);
    let (from, frames) = (rate as usize / 2, rate as usize);
    let (mut played, mut dry) = (0.0, 0.0);
    for n in 0..from + frames {
        let x = 0.01 * (n as f64 * step).sin();
        let y = f64::from(stage.tick(x as f32, loss));
        if n >= from {
            played += y * y;
            dry += x * x;
        }
    }
    10.0 * (played / dry).log10()
}

/// The stage, the saturation's two-sample average with it, is 6 dB down at
/// the low-pass setting wherever that is at most a quarter of the rate, as a
/// low-pass at Q 0.5 alone is (delay-effect.md, rule 20).
#[test]
fn the_loss_with_its_average_is_6_db_down_at_its_cutoff() {
    for rate in [44_100.0_f32, 48_000.0, 96_000.0] {
        for hz in [3_000.0_f32, 6_000.0, 10_000.0] {
            let got = stage_db(hz, hz, 10.0, rate);
            assert!((got + 6.02).abs() < 0.02, "{hz} Hz at {rate} Hz: {got} dB");
        }
    }
}

/// The stage has no peak: above the high-pass each level is at most the one
/// below it, and none is above 0 dB. Also where the low-pass is above a
/// quarter of the rate, and where it is held at 0.45 of it: there the full
/// make-up would lift the top by 2 dB and more.
#[test]
fn the_loss_has_no_peak() {
    for rate in [8_000.0_f32, 44_100.0, 48_000.0] {
        for low_pass in [3_000.0_f32, 6_000.0, 15_000.0, 20_000.0] {
            let mut last = f64::INFINITY;
            for share in [0.05_f32, 0.1, 0.2, 0.25, 0.3, 0.35, 0.4, 0.425, 0.45, 0.475] {
                let got = stage_db(share * rate, low_pass, 2.0, rate);
                assert!(got < 0.0, "{share} of {rate} Hz, low-pass {low_pass}: {got} dB");
                assert!(
                    got < last,
                    "{share} of {rate} Hz, low-pass {low_pass}: {got} dB over {last} dB"
                );
                last = got;
            }
        }
    }
}

/// The high-pass is 3 dB down at its setting and falls by 6 dB an octave
/// below it.
#[test]
fn the_loss_takes_the_lowest_lows() {
    let at = |hz: f32| stage_db(hz, 6_000.0, 40.0, 48_000.0);
    assert!((at(40.0) + 3.01).abs() < 0.02, "{} dB", at(40.0));
    let octave = at(10.0) - at(5.0);
    assert!((octave - 6.0).abs() < 0.3, "{octave} dB an octave");
}

/// The Delay's Tape colour stage as it was before [`Stage`], its arithmetic
/// copied here unchanged as an oracle: the move must not change one bit of
/// the Delay's Tape mode, on any machine. A reference render allows a small
/// difference between machines, so it cannot show this alone.
mod old_stage {
    use crate::filter::{one_pole, svf};
    use crate::shaper;

    /// The old filters' settings and state.
    pub struct OldStage {
        loss_coefficients: svf::Coefficients,
        rumble_coefficients: one_pole::Coefficients,
        shaper: shaper::Waveshaper,
        loss: svf::Svf,
        rumble: one_pole::OnePole,
    }

    fn old_shaper() -> shaper::Waveshaper {
        let mut shaper = shaper::Waveshaper::new(shaper::Curve::Saturate);
        shaper.reset_to(0.0);
        shaper
    }

    fn tape_loss_damping(hz: f32, sample_rate: f32) -> f32 {
        (2.0 * (core::f32::consts::PI * hz / sample_rate).cos()).max(core::f32::consts::SQRT_2)
    }

    impl OldStage {
        /// As the old `Colour::new` and `Side`.
        pub fn new(sample_rate: f32) -> Self {
            let cutoff = 6_000.0_f32.min(0.45 * sample_rate);
            Self {
                loss_coefficients: svf::Coefficients::new(cutoff, tape_loss_damping(cutoff, sample_rate), sample_rate),
                rumble_coefficients: one_pole::Coefficients::new(40.0, sample_rate),
                shaper: old_shaper(),
                loss: svf::Svf::new(),
                rumble: one_pole::OnePole::new(),
            }
        }

        /// As the old `Delay::clear_colour`.
        pub fn reset(&mut self) {
            self.shaper = old_shaper();
            self.loss.reset();
            self.rumble.reset();
        }

        /// As the old `Delay::colour`.
        pub fn tick(&mut self, x: f32) -> f32 {
            let lost = self.loss.tick(self.shaper.tick(x) as f32, self.loss_coefficients).low;
            self.rumble.tick(lost, self.rumble_coefficients).high
        }
    }
}

/// [`Stage`] with the Delay's settings plays bit for bit as the Delay's old
/// colour stage, on noise from quiet to far above full scale, at rates from
/// 8 to 96 kHz, through a reset.
#[test]
fn the_stage_plays_exactly_as_the_delays_old_one() {
    for rate in [8_000.0_f32, 44_100.0, 48_000.0, 96_000.0] {
        let loss = LossCoefficients::new(6_000.0, 40.0, rate);
        let (mut new, mut old) = (Stage::new(), old_stage::OldStage::new(rate));
        let mut rng = crate::random::Rng::new(7);
        for n in 0..96_000 {
            if n == 50_000 {
                new.reset();
                old.reset();
            }
            // Quiet, then louder: the size sweeps from 0.001 to 10 and back.
            let size = 10.0_f32.powf(-1.0 - 2.0 * (n as f32 * 1e-3).cos());
            let x = size * (2.0 * rng.draw() - 1.0);
            assert_eq!(
                new.tick(x, loss).to_bits(),
                old.tick(x).to_bits(),
                "{rate} Hz, frame {n}"
            );
        }
    }
}

/// The saturation starts from 0, also after a reset, so its first output is
/// the average of the curve from 0 to the first input, not the curve at it.
#[test]
fn the_saturation_starts_from_silence() {
    let mut saturation = Saturation::new();
    // The mean of tanh from 0 to 1: ln(cosh 1).
    let mean = 1.0_f64.cosh().ln() as f32;
    assert!((saturation.tick(1.0) - mean).abs() < 1e-6);
    saturation.tick(-3.0);
    saturation.reset();
    assert!((saturation.tick(1.0) - mean).abs() < 1e-6);
}

/// The wobble as it was before its random part became [`crate::random::Drift`],
/// copied here unchanged as an oracle: the refactor must not move one bit of
/// the Delay's wobble, on any machine (B5a, M1). Compared on the same machine,
/// so a difference in the platform's sine cannot hide a change.
mod oracle {
    use crate::random::Rng;
    use core::f64::consts::{PI, TAU};

    const WOW_HZ: f64 = 0.4;
    const WOW_SECONDS: f64 = 0.0015;
    const FLUTTER_HZ: f64 = 6.0;
    const FLUTTER_SECONDS: f64 = 0.000_05;

    /// The old `Wobble`, field for field.
    #[derive(Clone, Copy)]
    pub struct OldWobble {
        wow: f64,
        flutter: f64,
        along: f64,
        from: f64,
        to: f64,
        rng: Rng,
        seed: u32,
        start: f64,
        step: f64,
    }

    impl OldWobble {
        /// As the old `Wobble::new`.
        pub fn new(seed: u32, start: f64, sample_rate: f32) -> Self {
            let mut wobble = Self {
                wow: 0.0,
                flutter: 0.0,
                along: 0.0,
                from: 0.0,
                to: 0.0,
                rng: Rng::new(seed),
                seed,
                start,
                step: 1.0 / f64::from(sample_rate),
            };
            wobble.reset();
            wobble
        }

        /// As the old `Wobble::reset`.
        pub fn reset(&mut self) {
            self.rng = Rng::new(self.seed);
            self.wow = (1.0 - self.start).rem_euclid(1.0);
            self.flutter = self.wow;
            self.along = 0.0;
            self.from = self.draw();
            self.to = self.draw();
        }

        fn draw(&mut self) -> f64 {
            f64::from(self.rng.draw()) * 2.0 - 1.0
        }

        /// As the old `Wobble::tick`.
        pub fn tick(&mut self) -> f64 {
            let (wow, flutter) = self.tick_parts();
            wow + flutter
        }

        /// As the old `Wobble::tick_parts`.
        pub fn tick_parts(&mut self) -> (f64, f64) {
            let joined = self.from + (self.to - self.from) * (1.0 - (PI * self.along).cos()) / 2.0;
            let wow = WOW_SECONDS * (TAU * self.wow).sin() + WOW_SECONDS * joined;
            let flutter = FLUTTER_SECONDS * (TAU * self.flutter).sin();
            self.wow = wrap(self.wow + WOW_HZ * self.step);
            self.flutter = wrap(self.flutter + FLUTTER_HZ * self.step);
            self.along += self.step;
            if self.along >= 1.0 {
                self.along -= 1.0;
                self.from = self.to;
                self.to = self.draw();
            }
            (wow, flutter)
        }
    }

    fn wrap(cycles: f64) -> f64 {
        if cycles >= 1.0 { cycles - 1.0 } else { cycles }
    }
}

/// The Delay's two wobbles, its seeds and starting phases, play bit for bit
/// as the oracle for 5 s, from `tick` and from `tick_parts`, through a reset
/// at 2.5 s, and a copy made at 3.3 s plays on as the original's copy does.
#[test]
fn the_wobble_plays_exactly_as_the_oracle() {
    use oracle::OldWobble;
    let bits = |(wow, flutter): (f64, f64)| (wow.to_bits(), flutter.to_bits());
    for rate in [48_000.0f32, 44_100.0] {
        let frames = (5.0 * rate) as usize;
        let (reset_at, copy_at) = ((2.5 * rate) as usize, (3.3 * rate) as usize);
        for (seed, start) in [(0x0DE1_A7ED, 0.0), (0x0DE1_A7EE, 0.25)] {
            let (mut new, mut old) = (Wobble::new(seed, start, rate), OldWobble::new(seed, start, rate));
            let (mut new_parts, mut old_parts) = (new, old);
            let mut copies: Option<(Wobble, OldWobble)> = None;
            for n in 0..frames {
                if n == reset_at {
                    new.reset();
                    old.reset();
                    new_parts.reset();
                    old_parts.reset();
                }
                if n == copy_at {
                    copies = Some((new, old));
                }
                assert_eq!(
                    new.tick().to_bits(),
                    old.tick().to_bits(),
                    "{rate} Hz, seed {seed:#x}, frame {n}"
                );
                assert_eq!(
                    bits(new_parts.tick_parts()),
                    bits(old_parts.tick_parts()),
                    "{rate} Hz, seed {seed:#x}, frame {n}"
                );
                if let Some((copy, old_copy)) = &mut copies {
                    assert_eq!(copy.tick().to_bits(), old_copy.tick().to_bits(), "copy, frame {n}");
                }
            }
            assert!(copies.is_some());
        }
    }
}
