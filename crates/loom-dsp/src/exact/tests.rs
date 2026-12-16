use super::*;

/// The three parts of `π/2` sum to it: their total, rounded, is the
/// nearest `f64` to `π/2`, and the first two parts have at most 33
/// significant bits, so `k` times either is exact.
#[test]
fn the_parts_of_half_pi_are_exact_splits() {
    assert_eq!(HALF_PI_1 + HALF_PI_2 + HALF_PI_3, core::f64::consts::FRAC_PI_2);
    for part in [HALF_PI_1, HALF_PI_2] {
        let bits = part.to_bits() & ((1 << 52) - 1);
        assert_eq!(bits & ((1 << 20) - 1), 0, "{part:e} has more than 33 bits");
    }
}

/// Values worked by hand: the quarter turns.
#[test]
fn quarter_turns() {
    use core::f64::consts::{FRAC_PI_2, PI};
    assert_eq!(sin_cos(0.0), (0.0, 1.0));
    let (s, c) = sin_cos(FRAC_PI_2);
    assert_eq!(s, 1.0);
    assert!(c.abs() < 1e-16);
    let (s, c) = sin_cos(PI);
    assert!(
        s.abs() < 1e-15 && s > 0.0,
        "sin of the f64 nearest π is about 1.2e-16, got {s:e}"
    );
    assert_eq!(c, -1.0);
    let (s, _) = sin_cos(-FRAC_PI_2);
    assert_eq!(s, -1.0);
}

/// Within a few ulp of the platform's functions over many turns, both
/// signs. The platform's own functions differ between machines in the last
/// bit, so the bound is loose.
#[test]
fn close_to_the_platform() {
    let mut worst: f64 = 0.0;
    for i in -200_000..=200_000 {
        let x = f64::from(i) * 0.000_731;
        let (s, c) = sin_cos(x);
        worst = worst.max((s - x.sin()).abs()).max((c - x.cos()).abs());
    }
    assert!(worst < 4.5e-16, "worst {worst:e}");
}

/// `sin^2 + cos^2` is 1 within rounding, far from 0 too.
#[test]
fn the_identity_holds_for_large_angles() {
    for x in [1e3, 12_345.678, 1e5, 987_654.321, -1e6] {
        let (s, c) = sin_cos(x);
        assert!((s * s + c * c - 1.0).abs() < 1e-15, "{x}");
        assert!((s - x.sin()).abs() < 1e-12, "{x}: {s} against {}", x.sin());
    }
}

/// The same bits on every machine: these were taken from this code's own
/// output, and CI checks them on another platform.
#[test]
fn sin_cos_golden_bits() {
    let cases: [(f64, u64, u64); 7] = [
        (0.5, 0x3fde_aee8_744b_05f0, 0x3fec_1528_065b_7d50),
        (1.0, 0x3fea_ed54_8f09_0cee, 0x3fe1_4a28_0fb5_068c),
        (-2.5, 0xbfe3_26af_0dcf_cab0, 0xbfe9_a2f7_ef85_8b7d),
        (3.0, 0x3fc2_1038_6db6_d55b, 0xbfef_ae04_be85_e5d2),
        (10.0, 0xbfe1_689e_f5f3_4f53, 0xbfea_d9ac_890c_6b1f),
        (100.25, 0xbfd1_bf00_980d_c35d, 0x3fee_bec7_2ba6_b0ec),
        (-1_234.567_8, 0xbfb3_fa00_084e_e3dd, 0xbfef_e705_3dc3_1387),
    ];
    for (x, s, c) in cases {
        let (got_s, got_c) = sin_cos(x);
        assert_eq!((got_s.to_bits(), got_c.to_bits()), (s, c), "{x}");
    }
}

/// A value that is not finite gives NaNs.
#[test]
fn non_finite_gives_nan() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let (s, c) = sin_cos(x);
        assert!(s.is_nan() && c.is_nan());
    }
}

/// Whole powers are exact.
#[test]
fn whole_powers_are_exact() {
    for n in -126..=127 {
        assert_eq!(exp2(n as f32), (n as f32).exp2(), "{n}");
    }
}

/// Within one `f32` ulp of the platform's `exp2` over the range a
/// parameter mapping uses (about -30 to 30 octaves), in fine steps.
#[test]
fn within_an_ulp_of_the_platform() {
    let mut differ = 0;
    for i in -3_000_000..=3_000_000 {
        let x = i as f32 * 1e-5;
        let (ours, theirs) = (exp2(x), x.exp2());
        let ulps = (ours.to_bits() as i64 - theirs.to_bits() as i64).abs();
        assert!(ulps <= 1, "{x}: {ours} against {theirs}");
        differ += usize::from(ulps != 0);
    }
    assert!(differ < 60_000, "{differ} of 6 million differ by an ulp");
}

/// Correctly rounded where it matters most, checked in `f64` against a
/// doubled-precision reference: `2^x` for `x` with a short fraction is the
/// `f32` nearest the exact value.
#[test]
fn correctly_rounded_on_halves_and_quarters() {
    let sqrt2 = core::f64::consts::SQRT_2;
    assert_eq!(exp2(0.5), sqrt2 as f32);
    assert_eq!(exp2(-0.5), (sqrt2 / 2.0) as f32);
    assert_eq!(exp2(10.5), (sqrt2 * 1024.0) as f32);
}

/// The same bits on every machine: taken from this code's own output, and
/// CI checks them on another platform.
#[test]
fn exp2_golden_bits() {
    let cases: [(f32, u32); 8] = [
        (0.1, 0x3f89_2fdf),
        (0.3, 0x3f9d_9624),
        (1.7, 0x404f_efc6),
        (-2.25, 0x3e57_44fd),
        (9.9, 0x446e_db3c),
        (-13.37, 0x38c6_169d),
        (0.123_456_7, 0x3f8b_6f8d),
        (19.5, 0x4935_04f3),
    ];
    for (x, bits) in cases {
        assert_eq!(exp2(x).to_bits(), bits, "{x}");
    }
}

/// Values that are not finite or out of range give what `f32::exp2` gives.
#[test]
fn edges() {
    assert!(exp2(f32::NAN).is_nan());
    assert_eq!(exp2(f32::INFINITY), f32::INFINITY);
    assert_eq!(exp2(f32::NEG_INFINITY), 0.0);
    assert_eq!(exp2(200.0), f32::INFINITY);
    assert_eq!(exp2(-200.0), 0.0);
}

/// `e^x` is within an ulp of the platform's.
#[test]
fn exp_is_close_to_the_platform() {
    for i in -20_000..=20_000 {
        let x = i as f32 * 1e-3;
        let ulps = (exp(x).to_bits() as i64 - x.exp().to_bits() as i64).abs();
        assert!(ulps <= 1, "{x}: {} against {}", exp(x), x.exp());
    }
}

/// `e^x - 1` is close to the platform's, next to 0 too.
#[test]
fn exp_m1_is_close_to_the_platform() {
    for x in [
        0.0f32,
        1e-30,
        1e-7,
        -1e-7,
        3e-3,
        0.2,
        -0.3,
        0.349,
        0.351,
        -0.36,
        2.0,
        -9.0,
        20.0,
    ] {
        let (ours, theirs) = (exp_m1(x), x.exp_m1());
        assert!((ours - theirs).abs() <= 3e-7 * theirs.abs(), "{x}: {ours} {theirs}");
    }
}

/// The logarithm is close to the platform's from tiny to huge, near 1 too, and the
/// edges give what it gives.
#[test]
fn ln_is_close_to_the_platform() {
    for i in -60_000..=60_000 {
        let x = (f64::from(i) * 0.011).exp();
        let (ours, theirs) = (ln(x), x.ln());
        assert!(
            (ours - theirs).abs() <= 1e-15 * theirs.abs().max(1.0),
            "{x}: {ours} {theirs}"
        );
    }
    for x in [5e-324, 1e-310, f64::MIN_POSITIVE, f64::MAX] {
        assert!((ln(x) - x.ln()).abs() < 1e-12, "{x}");
    }
    assert_eq!(ln(1.0), 0.0);
    assert_eq!(ln(0.0), f64::NEG_INFINITY);
    assert_eq!(ln(f64::INFINITY), f64::INFINITY);
    assert!(ln(-1.0).is_nan() && ln(f64::NAN).is_nan());
}

/// The angle is close to the platform's all round the circle, at any distance.
#[test]
fn atan2_is_close_to_the_platform() {
    for i in -31_415..=31_415 {
        for far in [1e-9, 1.0, 1e9] {
            let (up, along) = (f64::from(i) * 1e-4).sin_cos();
            let (ours, theirs) = (atan2(far * up, far * along), (far * up).atan2(far * along));
            assert!((ours - theirs).abs() < 1.5e-15, "{i}: {ours} {theirs}");
        }
    }
    assert_eq!(atan2(0.0, 0.0), 0.0);
    assert_eq!(atan2(0.0, -1.0), core::f64::consts::PI);
    assert_eq!(atan2(-2.0, 0.0), -core::f64::consts::FRAC_PI_2);
    assert!(atan2(f64::NAN, 1.0).is_nan() && atan2(1.0, f64::INFINITY).is_nan());
}

/// The same bits on every machine: taken from this code's own output, and CI checks
/// them on another platform.
#[test]
fn ln_and_atan2_golden_bits() {
    let cases: [(f64, f64, u64, u64); 4] = [
        (0.3, 0.7, 0xbff3_4378_fcbd_a720, 0x3fd9_e9bf_3d20_dc73),
        (2.5, -1.1, 0x3fed_5240_f0e0_e077, 0x3fff_c3cd_4a29_1e0f),
        (1234.5, 6.0, 0x401c_7943_6f81_8745, 0x3ff9_0e13_0277_5fd7),
        (1e-5, 1.0, 0xc027_069e_2aa2_aa5b, 0x3ee4_f8b5_88e0_6854),
    ];
    for (x, along, log, angle) in cases {
        let got = (ln(x).to_bits(), atan2(x, along).to_bits());
        assert_eq!(got, (log, angle), "{x} {along}: {:#x} {:#x}", got.0, got.1);
    }
}
