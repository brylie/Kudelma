//! The cloud behind the Oscillator's copies: where each one spends its time
//! while it drifts (module-faces.md, The copies strip).
//!
//! The places the copies stand at come from the code the sound uses, and so
//! does how far Drift takes them. How the share of time becomes light, and the
//! soft edges above and below, are drawing. It runs on the control thread, when
//! Unison, Detune, or Drift is set.

use crate::osc::OSCILLATOR;
use kudelma_core::{CopiesCloud, param_index};
use kudelma_dsp::unison::{MOST_COPIES, MOST_DRIFT, Stand};

/// The points across and down. They are blended evenly between, and the cloud
/// has no detail finer than two units.
const COLUMNS: usize = 99;
const ROWS: usize = 17;
/// How many places of a column are looked at. A cloud narrower than a column
/// then still has its share of light in it.
const LOOKS: usize = 8;

/// Half the axis, in world units: what a cloud's width is measured by.
const HALF: f32 = 98.0;
/// Where the axis bends, in cents, and its end over that.
const BEND: f32 = 10.0;
const SPAN: f32 = 12.0;

/// How often a drifting copy is at each distance from its place, from the
/// middle to the end of its reach, as a share of the middle: the middles of 20
/// equal steps. Measured on [`kudelma_dsp::unison::Unison`] over many seeds, and
/// the mean of slow and fast drifts, which differ little.
const TIME: [f32; 20] = [
    1.0,
    1.002,
    0.992,
    0.98,
    0.963,
    0.947,
    0.914,
    0.887,
    0.859,
    0.833,
    0.793,
    0.751,
    0.705,
    0.664,
    0.61,
    0.566,
    0.494,
    0.421,
    0.331,
    0.194,
];
/// The outer part of the reach over which the light fades out.
const FADE: f32 = 0.35;

/// The width, in world units, past which a wider cloud gets dimmer.
const WIDE: f32 = 40.0;
/// How soon clouds over each other come to the most light.
const FILL: f32 = 1.15;

/// The Drift over which the ripples come in.
const RIPPLES_FULL: f32 = 0.1;
/// The Drift speeds, in cents a second, at which the ripples begin to fade and
/// at which they are gone: quick bands with ripples flicker.
const RIPPLES_FADE: [f32; 2] = [10.0, 25.0];

/// The pitch at `place` along the axis, from 0 to 1, in cents: the axis the
/// strip draws, read backwards.
fn cents_at(place: f32) -> f32 {
    let side = 2.0 * place - 1.0;
    (BEND * ((side.abs() * SPAN.ln_1p()).exp() - 1.0)).copysign(side)
}

/// How many world units a cent takes on the axis at `cents`.
fn units_per_cent(cents: f32) -> f32 {
    HALF / SPAN.ln_1p() / (BEND + cents.abs())
}

/// How often a copy is at `away` from its place, as a share of its reach, with
/// soft ends.
fn time_at(away: f32) -> f32 {
    let away = away.abs();
    if away >= 1.0 {
        return 0.0;
    }
    let at = (away * TIME.len() as f32 - 0.5).max(0.0);
    let from = (at as usize).min(TIME.len() - 2);
    let time = TIME[from] + (TIME[from + 1] - TIME[from]) * (at - from as f32);
    let end = ((1.0 - away) / FADE).min(1.0);
    time.max(0.0) * end * end * (3.0 - 2.0 * end)
}

/// One copy's part of the cloud.
struct Part {
    /// Its place and its reach, in cents.
    home: f32,
    reach: f32,
    /// Its light at its place: less for one that is part way in, and for a
    /// wide one, which spreads the same time over more places.
    light: f32,
}

impl Part {
    /// Its light at `cents`. The axis draws the outer pitches closer together,
    /// so a place there holds more of the time.
    fn at(&self, cents: f32) -> f32 {
        let closer = units_per_cent(self.home) / units_per_cent(cents);
        self.light * time_at((cents - self.home) / self.reach) * closer.sqrt()
    }
}

/// Each copy's part of the cloud at `params`. None without Drift, and with one
/// copy, which stands on the pitch.
fn parts(params: &[f32]) -> Vec<Part> {
    let at = |index: usize| super::param_at(params, index);
    let unison = at(param_index!(OSCILLATOR, "unison"));
    let detune = at(param_index!(OSCILLATOR, "detune"));
    let reach = at(param_index!(OSCILLATOR, "drift")) * MOST_DRIFT as f32;
    (0..MOST_COPIES)
        .map(|copy| Stand::of(copy, unison))
        .filter(|stand| stand.level > 0.0 && stand.drifts * reach > 0.0)
        .map(|stand| {
            let (home, reach) = (stand.offset * detune, stand.drifts * reach);
            let light = 2.0 * stand.level / (1.0 + reach * units_per_cent(home) / WIDE);
            Part { home, reach, light }
        })
        .collect()
}

/// The stretches of pitch that `parts` cover, from low to high, those that
/// touch as one.
fn stretches(parts: &[Part]) -> Vec<[f32; 2]> {
    let mut ends: Vec<[f32; 2]> = parts
        .iter()
        .map(|part| [part.home - part.reach, part.home + part.reach])
        .collect();
    ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut joined: Vec<[f32; 2]> = Vec::new();
    for [from, to] in ends {
        match joined.last_mut() {
            Some(last) if from <= last[1] => last[1] = last[1].max(to),
            _ => joined.push([from, to]),
        }
    }
    joined
}

/// How bright a column of light `light` is at `down`, from -1 at the top to 1
/// at the foot: brightest on the axis, and taller where there is more of it.
fn shade(light: f32, down: f32) -> f32 {
    let across = down / (0.26 + 0.42 * light);
    light.powf(0.8) * (-1.6 * across * across).exp() * (1.0 - down.powi(6))
}

/// The cloud at `params`.
pub(super) fn cloud(params: &[f32]) -> CopiesCloud {
    let parts = parts(params);
    if parts.is_empty() {
        return CopiesCloud::default();
    }
    let place = |column: f32| column / (COLUMNS - 1) as f32;
    let light: Vec<f32> = (0..COLUMNS)
        .map(|column| {
            let looks = (0..LOOKS).map(|look| {
                let aside = (look as f32 + 0.5) / LOOKS as f32 - 0.5;
                let cents = cents_at(place(column as f32 + aside).clamp(0.0, 1.0));
                parts.iter().map(|part| part.at(cents)).sum::<f32>()
            });
            1.0 - (-FILL * looks.sum::<f32>() / LOOKS as f32).exp()
        })
        .collect();
    let points = (0..ROWS)
        .flat_map(|row| {
            let down = 2.0 * row as f32 / (ROWS - 1) as f32 - 1.0;
            light
                .iter()
                .enumerate()
                .map(move |(column, light)| [shade(*light, down), place(column as f32)])
        })
        .collect();
    CopiesCloud {
        columns: COLUMNS,
        points,
        light,
        reach: stretches(&parts),
    }
}

/// How much of the ripples shows at a Drift and a Drift speed: none without
/// Drift, and none when the copies are quick.
pub(super) fn ripples([drift, speed]: [f32; 2]) -> f32 {
    let [fades, gone] = RIPPLES_FADE;
    (drift / RIPPLES_FULL).clamp(0.0, 1.0) * ((gone - speed) / (gone - fades)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests;
