//! Small sums that the instruments share: one-pole filters by their time, and
//! knobs whose middle is an instrument's usual setting.

/// The share of the way to its target a one-pole filter moves in each sample, for
/// a time constant of `seconds`.
pub(crate) fn per_sample(seconds: f32, rate: f32) -> f32 {
    1.0 - (-1.0 / (seconds * rate)).exp()
}

/// The share of a one-pole filter that does at `rate` what `share` does at
/// 48 kHz.
pub(crate) fn at_rate(share: f32, rate: f32) -> f32 {
    if rate == 48_000.0 {
        return share;
    }
    1.0 - (1.0 - share).powf(48_000.0 / rate)
}

/// The way through three points as `at` goes from 0 to 1, the second at half.
pub(crate) fn through([from, half, to]: [f32; 3], at: f32) -> f32 {
    if at < 0.5 {
        from + (half - from) * 2.0 * at
    } else {
        half + (to - half) * (2.0 * at - 1.0)
    }
}

#[cfg(test)]
mod tests;
