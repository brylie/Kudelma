//! `2^x` from `+`, `-`, `*`, `/`, `floor`, and exponent bits only, so every
//! machine gives the same bits.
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
