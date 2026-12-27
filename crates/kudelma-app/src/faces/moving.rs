//! A response curve that moves by itself, in the app (module-faces.md, A
//! curve that moves by itself): its still picture, and where it is now from
//! the display values its module publishes.

use super::*;
use kudelma_canvas::{MovingLines, MovingPicture};
use kudelma_core::{MotionForm, ResponseMotion};

/// What the strip of the phase says at its left end.
const STRIP: &str = "Phase: the copy is opposite at each dot";

/// Pieces of the phase's line, enough for its bend at the widest face.
const PIECES: u8 = 48;

/// Two readings nearer than this are one place: less than a step of the
/// light thread's 256.
const SAME: f32 = 2e-3;

/// How far beside a turn of a sweep's curve its close points stand, in the
/// room between two even points.
const BESIDE: [f32; 4] = [-0.25, -0.0625, 0.0625, 0.25];

/// Points close beside each of a sweep's `turns`, as places along the axis;
/// none for another curve. *Why:* a full notch goes far below the axis in a
/// width much smaller than the room between two even points. A straight line
/// from an even point would cross the floor well before the notch, so its
/// two sides would stand apart there as two lines.
pub(super) fn beside(face: &FaceSpec, turns: &[f32]) -> Vec<f32> {
    let sweeps = matches!(face.motion().map(|motion| motion.form), Some(MotionForm::Sweep { .. }));
    let turns = if sweeps { turns } else { &[] };
    let room = 1.0 / (CURVE_POINTS - 1) as f32;
    let places = turns.iter().flat_map(|turn| BESIDE.map(|share| turn + share * room));
    places.filter(|place| (0.0..=1.0).contains(place)).collect()
}

/// `params` with the module at `reading` of its motion.
pub(crate) fn params_at(d: &ModuleDescriptor, motion: ResponseMotion, params: &[f32], reading: f32) -> Vec<f32> {
    let mut at = params.to_vec();
    if let Some(value) = d.param_index(motion.param).and_then(|i| at.get_mut(i)) {
        *value = (motion.at)(params, reading);
    }
    at
}

/// The curve of the face's first response at `params`.
fn curve(d: &ModuleDescriptor, face: &FaceSpec, params: &[f32], context: &ResponseContext<'_>) -> Vec<[f32; 2]> {
    let lines = curve_lines(d, face, params, context, &|_| false, true);
    lines.into_iter().next().map_or_else(Vec::new, |line| line.points)
}

/// A sweep's lines at the parameters `params`, with its two sides at
/// `readings`; `None` for a face that does not sweep. The two sides are one
/// curve where they are at one place.
pub(crate) fn lines(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    params: &[f32],
    readings: [f32; 2],
    context: &ResponseContext<'_>,
) -> Option<MovingLines> {
    let motion = face.motion()?;
    let MotionForm::Sweep { turn, opposite, .. } = motion.form else {
        return None;
    };
    let rate = context.sample_rate;
    let sides = readings.map(|reading| params_at(d, motion, params, reading));
    let apart = (readings[0] - readings[1]).abs() > SAME;
    let shown = if apart { &sides[..] } else { &sides[..1] };
    let left = &sides[0];
    let place = |x: f32| [x, 1.0 - turn(left, axis_hz(x), rate)];
    Some(MovingLines {
        curves: shown.iter().map(|side| curve(d, face, side, context)).collect(),
        phase: (0..=PIECES).map(|i| place(f32::from(i) / f32::from(PIECES))).collect(),
        opposite: on_axis(opposite(left, rate)).map(place).collect(),
    })
}

/// The still picture of a curve that moves by itself, at the knobs' values
/// `params`; `None` for a face whose curve does not.
pub(super) fn picture(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    params: &[f32],
    context: &ResponseContext<'_>,
) -> Option<MovingPicture> {
    let motion = face.motion()?;
    let faint = motion.faint.iter();
    let faint = faint.map(|&reading| curve(d, face, &params_at(d, motion, params, reading), context));
    let (rest, words) = match motion.form {
        MotionForm::Sweep { rest, words, .. } => (
            lines(d, face, params, rest(params), context),
            [STRIP.to_string(), words(params)],
        ),
        MotionForm::Opening => (None, Default::default()),
    };
    Some(MovingPicture {
        faint: faint.collect(),
        path: path(d, face, motion, params, context),
        rest,
        words,
    })
}

/// The way of the handle that stands on the curve, over the whole of its
/// parameter: where it stands, and the curve's height there.
fn path(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    motion: ResponseMotion,
    params: &[f32],
    context: &ResponseContext<'_>,
) -> Vec<[f32; 2]> {
    let (Some(stand), FaceDraw::ResponseCurve { magnitude, axis, .. }) = (face.stand(), face.draws) else {
        return Vec::new();
    };
    (0..=PIECES)
        .filter_map(|i| {
            let at = params_at(d, motion, params, f32::from(i) / f32::from(PIECES));
            let (_, hz) = (stand.at)(&at, context, None)?;
            let level = height(magnitude(&at, 0, hz, context.sample_rate), axis.range());
            Some([axis_position(hz), level.clamp(0.0, 1.0)])
        })
        .collect()
}

/// The band of a curve that opens, with reduced motion: from the handle's
/// place to the places it had over the last second, whose lowest and highest
/// readings are `range`. `None` where it stayed at what is set, or before
/// the module has run.
pub(crate) fn band(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    params: &[f32],
    range: [f32; 2],
    context: &ResponseContext<'_>,
) -> Option<[f32; 2]> {
    let (motion, stand) = (face.motion()?, face.stand()?);
    let set = *params.get(d.param_index(motion.param)?)?;
    let [low, high] = range;
    // A reading of 0 is from before the module ran, so it is no place the
    // gate was at. The first second after a start holds one.
    let low = if low > 0.0 { low } else { set };
    if high <= 0.0 || high.max(set) - low.min(set) < 0.01 {
        return None;
    }
    let place = |open: f32| {
        Some(axis_position(
            (stand.at)(&params_at(d, motion, params, open), context, None)?.1,
        ))
    };
    Some([place(low.min(set))?, place(high.max(set))?])
}

/// How far a module that opens is open now, in words: "Now 50% open." `None`
/// where that is what is set, or on another face.
pub(crate) fn words(d: &ModuleDescriptor, face: &FaceSpec, node: &Node, reading: Option<f32>) -> Option<String> {
    let motion = face.motion()?;
    let reading = reading.filter(|reading| *reading > 0.0)?;
    match motion.form {
        MotionForm::Sweep { .. } => {
            let hz = (motion.at)(&node.params, reading);
            let spec = &d.params[d.param_index(motion.param)?];
            Some(format!("Now {}.", value_words(spec, hz)))
        }
        MotionForm::Opening => {
            let set = node.params[d.param_index(motion.param)?];
            let apart = (reading - set).abs() >= 0.01;
            apart.then(|| format!("Now {:.0}% open.", reading * 100.0))
        }
    }
}

#[cfg(test)]
mod tests;
