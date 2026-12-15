//! Sine, cosine, and `2^x` from `+`, `-`, `*`, `/`, `floor`, and exponent
//! bits only, so every machine gives the same bits.
//!
//! # Sine and cosine
//!
//! The platform's `sin` and `cos` may differ in their last bit between
//! machines, and a chaotic system grows any difference until two machines
//! play two different sounds (living-systems.md, rule 1). These are written
//! out instead.
//!
//! **Reduction.** `x` is written as `k π/2 + r` with a whole number `k` and
//! `|r|` at most about `π/4`. `π/2` is split into three parts (W. J. Cody
//! and W. Waite, *Software Manual for the Elementary Functions*,
//! Prentice-Hall, 1980, chapter 8): the first two hold 33 significant bits
//! each, so `k` times either is exact while `|k|` is below 2^20, and the
//! third holds the rest. `r` is then exact to about 2^-100 relative to
//! `π/2`. Past `|x|` of about a million the reduction slowly loses bits,
//! but it stays the same on every machine.
//!
//! **Polynomials.** On `|r| <= π/4` the Taylor series of `sin` through
//! `r^17` and of `cos` through `r^18` leave out terms below 2^-55, under half
//! an ulp of the result (first principles: the first term left out bounds
//! the error of an alternating series whose terms shrink). The result is
//! within 2 ulp of the true value; tests compare with the platform's
//! functions loosely, because those differ between machines too.
//!
//! ```
//! use loom_dsp::exact::sin_cos;
//!
//! let (s, c) = sin_cos(0.0);
//! assert_eq!((s, c), (0.0, 1.0));
//! let (s, c) = sin_cos(1.0);
//! assert!((s - 0.841_470_984_807_896_5).abs() < 1e-15);
//! assert!((c - 0.540_302_305_868_139_8).abs() < 1e-15);
//! ```
//!
//! # `2^x`
//!
//! The platform's `exp2` is not fixed by IEEE 754 and may differ in its last
//! bit between machines. A logarithmic parameter's modulated value goes
//! through `2^x` (`ParamMapper::denormalize`), as does every pitch turned
//! into Hz and every level in dB turned into a gain, and a chaotic module grows a
//! last-bit difference into a different sound (modulation.md, Parameter
//! mapping, "The power of 2 is exact").
//! This one is the same everywhere.
//!
//! **Method** (first principles). `x = n + f` with `n` whole and `f` in
//! `[0, 1)`, both exact. `2^f = sqrt(2) 2^g` with `g = f - 1/2` in
//! `[-1/2, 1/2)`, and `2^g = e^h` with `h = g ln 2`, `|h| <= 0.347`. The Taylor
//! series of `e^h` through `h^13` leaves out terms below 2^-58, far under
//! half an `f32` ulp, and `2^n` is made from its exponent bits, exactly. The
//! sum is in `f64` and rounds to `f32` once at the end, so the result is the
//! correctly rounded `2^x` except where it lies within about 2^-50 of a
//! rounding boundary, and the same on every machine there too.
//!
//! ```
//! use loom_dsp::exact::exp2;
//!
//! assert_eq!(exp2(0.0), 1.0);
//! assert_eq!(exp2(3.0), 8.0);
//! assert_eq!(exp2(-1.0), 0.5);
//! ```

/// `2/π`, rounded to the nearest `f64`.
const TWO_OVER_PI: f64 = core::f64::consts::FRAC_2_PI;
/// The first 33 significant bits of `π/2`.
const HALF_PI_1: f64 = 1.570_796_326_734_125_6;
/// The next 33 significant bits of `π/2`.
const HALF_PI_2: f64 = 6.077_100_506_303_966e-11;
/// The rest of `π/2`, rounded to the nearest `f64`.
const HALF_PI_3: f64 = 2.022_266_248_795_950_6e-21;

/// Taylor coefficients of `sin` after `r`: `-1/3!`, `1/5!`, ... `1/17!`.
/// Each is one division of exact whole numbers, rounded once.
const SIN: [f64; 8] = [
    -1.0 / 6.0,
    1.0 / 120.0,
    -1.0 / 5_040.0,
    1.0 / 362_880.0,
    -1.0 / 39_916_800.0,
    1.0 / 6_227_020_800.0,
    -1.0 / 1_307_674_368_000.0,
    1.0 / 355_687_428_096_000.0,
];

/// Taylor coefficients of `cos` after `1 - r^2/2`: `1/4!`, `-1/6!`, ...
/// `-1/18!`.
const COS: [f64; 8] = [
    1.0 / 24.0,
    -1.0 / 720.0,
    1.0 / 40_320.0,
    -1.0 / 3_628_800.0,
    1.0 / 479_001_600.0,
    -1.0 / 87_178_291_200.0,
    1.0 / 20_922_789_888_000.0,
    -1.0 / 6_402_373_705_728_000.0,
];

/// `sum c[i] y^i` by Horner's rule.
#[inline]
fn horner(c: &[f64; 8], y: f64) -> f64 {
    c.iter().rev().fold(0.0, |sum, &coefficient| sum * y + coefficient)
}

/// The sine and cosine of `x`, in radians. A value that is not finite gives
/// two NaNs.
#[inline]
pub fn sin_cos(x: f64) -> (f64, f64) {
    if !x.is_finite() {
        return (f64::NAN, f64::NAN);
    }
    let k = (x * TWO_OVER_PI + 0.5).floor();
    let r = ((x - k * HALF_PI_1) - k * HALF_PI_2) - k * HALF_PI_3;
    let r2 = r * r;
    let s = r + r * r2 * horner(&SIN, r2);
    let c = 1.0 - 0.5 * r2 + r2 * r2 * horner(&COS, r2);
    // The quarter turn `k` falls in, from 0 to 3. `k` is whole, so the
    // remainder is exact.
    match (k - 4.0 * (k * 0.25).floor()) as u8 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// The sine of `x`, in radians ([`sin_cos`]).
#[inline]
pub fn sin(x: f64) -> f64 {
    sin_cos(x).0
}

/// The cosine of `x`, in radians ([`sin_cos`]).
#[inline]
pub fn cos(x: f64) -> f64 {
    sin_cos(x).1
}

/// `1/k!` for `k` from 0 to 13, each one division of exact whole numbers.
const TAYLOR: [f64; 14] = [
    1.0,
    1.0,
    1.0 / 2.0,
    1.0 / 6.0,
    1.0 / 24.0,
    1.0 / 120.0,
    1.0 / 720.0,
    1.0 / 5_040.0,
    1.0 / 40_320.0,
    1.0 / 362_880.0,
    1.0 / 3_628_800.0,
    1.0 / 39_916_800.0,
    1.0 / 479_001_600.0,
    1.0 / 6_227_020_800.0,
];

/// `2^x`, the same bits on every machine. A value that is not finite gives
/// what `f32::exp2` gives: NaN for NaN, infinity for infinity, and 0 for
/// minus infinity. A result past `f32`'s range is infinity or 0.
#[inline]
pub fn exp2(x: f32) -> f32 {
    exp2_wide(f64::from(x))
}

/// `2^x` for an `x` worked out in `f64`, such as `db × log2(10) / 20`,
/// rounded to `f32` once. Otherwise as [`exp2`].
#[inline]
pub fn exp2_wide(x: f64) -> f32 {
    if x.is_nan() {
        return f32::NAN;
    }
    if x >= 128.0 {
        return f32::INFINITY;
    }
    if x < -150.0 {
        return 0.0;
    }
    let n = x.floor();
    let h = (x - n - 0.5) * core::f64::consts::LN_2;
    let series = TAYLOR.iter().rev().fold(0.0, |sum, &c| sum * h + c);
    let fraction = core::f64::consts::SQRT_2 * series;
    // `n` is whole and from -150 to 127, so `2^n` is a normal `f64`, made
    // exactly from its exponent bits.
    let whole = f64::from_bits(((n as i64 + 1023) as u64) << 52);
    (fraction * whole) as f32
}

#[cfg(test)]
mod tests;
