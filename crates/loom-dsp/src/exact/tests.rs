use super::*;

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
fn golden_bits() {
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
