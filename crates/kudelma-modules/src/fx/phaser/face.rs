//! The Phaser's face: the response of the dry sound and the swept stages
//! together, moving with the sweep, under the phase that makes its notches
//! (`docs/design/phaser.md`, rule 10). It uses the sound's own chain and
//! sweep, so the picture is the sound.

use super::{HIGHEST_SHARE, LOWEST_HZ, PHASER, Phaser, held, spoken_line, stage_count, swept_hz};
use kudelma_core::{FaceDraw, FaceKind, FaceSpec, Handle, MotionForm, ResponseAxis, ResponseContext, ResponseMotion};
use kudelma_dsp::filter::phaser::{MOST_FEEDBACK, loop_turned_hz, mixed_db, phase, turned_hz};

/// The face: the curve with one handle, for Centre and Feedback.
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::ResponseCurve,
    handles: &[Handle::both("centre", "feedback")],
    reads: &["sweep_left", "sweep_right"],
    mode: None,
    draws: FaceDraw::ResponseCurve {
        responses: &["out"],
        magnitude,
        axis: ResponseAxis::Level([-48.0, 24.0]),
        every_response: false,
        peaks: Some(turning_places),
        turns: None,
        whole: None,
        follows_scale: false,
        motion: Some(ResponseMotion {
            param: "centre",
            at: |params, reading| {
                let value = |index: usize| params.get(index).copied().unwrap_or(PHASER.params[index].default);
                swept_hz(value(Phaser::CENTRE), value(Phaser::DEPTH), 2.0 * reading - 1.0)
            },
            faint: &[0.0, 1.0],
            form: MotionForm::Sweep {
                rest,
                turn,
                opposite,
                words: count_words,
            },
        }),
        ring: None,
        stand: None,
        line: Some(spoken_line),
    },
};

/// Both sides at the start of a sweep: the left at Centre, and the right
/// ahead of it by Stereo offset.
fn rest(params: &[f32]) -> [f32; 2] {
    let offset = params.get(Phaser::OFFSET).copied().unwrap_or(0.0) / 360.0;
    [0.5, 0.5 + 0.5 * kudelma_dsp::oscillator::sine(offset)]
}

/// "4 stages, 2 notches": each two stages make one.
pub(super) fn count_words(params: &[f32]) -> String {
    let stages = stage_count(params.get(Phaser::STAGES).copied().unwrap_or(1.0));
    let notches = if stages == 2 { "notch" } else { "notches" };
    format!("{stages} stages, {} {notches}", stages / 2)
}

/// The stages' frequency and their number, as the module sets them, with the
/// sweep at `centre`.
fn chain(params: &[f32], sample_rate: f32) -> Option<(f32, usize)> {
    let hz = held(
        *params.get(Phaser::CENTRE)?,
        800.0,
        LOWEST_HZ,
        HIGHEST_SHARE * sample_rate,
    );
    Some((hz, stage_count(*params.get(Phaser::STAGES)?)))
}

/// The level of the mixed sound at `at_hz`, before Output, which would only
/// move the whole curve.
fn magnitude(params: &[f32], _response: usize, at_hz: f32, sample_rate: f32) -> f32 {
    let (Some((hz, stages)), Some(&feedback), Some(&mix)) = (
        chain(params, sample_rate),
        params.get(Phaser::FEEDBACK),
        params.get(Phaser::MIX),
    ) else {
        return f32::NAN;
    };
    let feedback = held(feedback, 0.0, -MOST_FEEDBACK, MOST_FEEDBACK);
    let mix = held(mix, 0.0, 0.0, 1.0);
    mixed_db(hz, stages, feedback, mix, at_hz, sample_rate)
}

/// Where the curve turns: a notch or a peak wherever the copy is opposite to
/// the dry sound or in step with it, and a peak wherever Feedback adds to
/// itself. *Why both:* the feedback comes one sample late, so its peaks stand
/// a little under the places where the copy is in step.
fn turning_places(params: &[f32], context: &ResponseContext<'_>) -> Vec<f32> {
    let rate = context.sample_rate;
    let Some((hz, stages)) = chain(params, rate) else {
        return Vec::new();
    };
    let mut places: Vec<f32> = (1..stages).filter_map(|n| turned_hz(n, hz, stages, rate)).collect();
    let feedback = params.get(Phaser::FEEDBACK).copied().unwrap_or(0.0);
    if feedback != 0.0 {
        let first = if feedback > 0.0 { 2 } else { 1 };
        let peaks = (first..=stages).step_by(2);
        places.extend(peaks.filter_map(|n| loop_turned_hz(n, hz, stages, rate)));
        places.sort_by(f32::total_cmp);
    }
    places
}

/// How much of its whole turn the chain has done at `at_hz`.
fn turn(params: &[f32], at_hz: f32, sample_rate: f32) -> f32 {
    chain(params, sample_rate).map_or(0.0, |(hz, stages)| {
        phase(hz, stages, at_hz, sample_rate) / (-core::f32::consts::PI * stages as f32)
    })
}

/// Where the copy is opposite to the dry sound.
fn opposite(params: &[f32], sample_rate: f32) -> Vec<f32> {
    let Some((hz, stages)) = chain(params, sample_rate) else {
        return Vec::new();
    };
    let odd = (1..stages).step_by(2);
    odd.filter_map(|n| turned_hz(n, hz, stages, sample_rate)).collect()
}

#[cfg(test)]
mod tests;
