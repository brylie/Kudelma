//! The step answer in the app (module-faces.md, The step answer): one step up
//! and one down, and what a module that limits its input's speed makes of
//! them. A time trace draws it while its input has no cable.

use kudelma_canvas::{FaceCurve, FacePicture, FaceValue, WavePicture};
use kudelma_core::{FaceSpec, ModuleDescriptor, Node, StepDraw};
use kudelma_style::SignalRole;

/// Where the step goes up and where it comes down, as shares of the axis.
const EDGES: [f32; 2] = [0.06, 0.54];

/// The most of the axis one slope takes: it then ends before the step's next
/// edge, or the axis's end.
const LONGEST: f32 = 0.44;

/// The times up and down at `params`, in seconds.
fn times(d: &ModuleDescriptor, step: StepDraw, params: &[f32]) -> [f32; 2] {
    step.times
        .map(|name| d.param_index(name).and_then(|i| params.get(i)).copied().unwrap_or(1.0))
}

/// How long the axis is at `params`, in seconds: the shortest of 1, 2, 5,
/// 10, and so on, that leaves room for both slopes, so it does not move with
/// every small change.
pub(crate) fn seconds(d: &ModuleDescriptor, step: StepDraw, params: &[f32]) -> f32 {
    let [up, down] = times(d, step, params);
    let needs = f64::from(up.max(down)) / f64::from(LONGEST);
    let decade = 10f64.powi(needs.log10().floor() as i32);
    // A hair of room, so a length that is one of the steps keeps it.
    let steps = [1.0, 2.0, 5.0, 10.0].map(|step| step * decade);
    let fits = steps.into_iter().find(|&step| step >= needs * (1.0 - 1e-6));
    fits.unwrap_or(steps[3]) as f32
}

/// The answer to the step on an axis of `axis` seconds, as points. A slope too slow for the axis is cut where the step
/// turns, and the way down starts from the height it reached.
fn answer([up, down]: [f32; 2], axis: f32) -> Vec<[f32; 2]> {
    let [rises, falls] = EDGES;
    let reached = ((falls - rises) * axis / up).min(1.0);
    let top = [rises + reached * up / axis, reached];
    let left = (reached - (1.0 - falls) * axis / down).max(0.0);
    let foot = [falls + (reached - left) * down / axis, left];
    vec![[0.0, 0.0], [rises, 0.0], top, [falls, reached], foot, [1.0, left]]
}

/// The answer at the parameters `live`, on the axis of the ones at `set` or
/// the one a drag `held`, to draw dashed; empty where it lies on the set one.
pub(crate) fn live_points(
    d: &ModuleDescriptor,
    step: StepDraw,
    (set, live): (&[f32], &[f32]),
    held: Option<f32>,
) -> Vec<[f32; 2]> {
    let axis = held.unwrap_or_else(|| seconds(d, step, set));
    let [a, b] = [set, live].map(|params| answer(times(d, step, params), axis));
    // A difference under a thousandth of the face is not seen.
    let same = a
        .iter()
        .zip(&b)
        .all(|(p, q)| (p[0] - q[0]).abs() < 1e-3 && (p[1] - q[1]).abs() < 1e-3);
    if same { Vec::new() } else { b }
}

/// Both times in words: "Rise 50 ms", "fall 50 ms".
fn settings(step: StepDraw, node: &Node) -> Vec<String> {
    let specs = step.times.into_iter().enumerate();
    specs
        .filter_map(|(n, name)| {
            let index = node.descriptor.param_index(name)?;
            let spec = node.spec(index)?;
            let label = [spec.label.to_string(), spec.label.to_lowercase()];
            let words = super::value_words(&spec, node.params[index]);
            Some(format!("{} {words}", label[n]))
        })
        .collect()
}

/// The still picture and its words: "One step up and down, 200 ms across.
/// Rise 50 ms, fall 50 ms." `held` is the axis while a drag of a
/// knob holds it, so the slope alone moves.
pub(crate) fn value(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    step: StepDraw,
    node: &Node,
    held: Option<f32>,
) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let axis = held.unwrap_or_else(|| seconds(d, step, &node.params));
    let points = answer(times(d, step, &node.params), axis);
    let across = d
        .param_index(step.times[0])
        .and_then(|i| node.spec(i))
        .map(|spec| crate::param::format(&spec, axis))
        .unwrap_or_default();
    let parts = vec![
        format!("{}.", super::name(d, face, &node.params)),
        format!("One step up and down, {across} across."),
        format!("{}.", settings(step, node).join(", ")),
    ];
    let [rises, falls] = EDGES;
    let under = vec![
        [0.0, 0.0],
        [rises, 0.0],
        [rises, 1.0],
        [falls, 1.0],
        [falls, 0.0],
        [1.0, 0.0],
    ];
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    for value in points.iter().flatten() {
        value.to_bits().hash(&mut hasher);
    }
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        curves: vec![FaceCurve {
            hue: None,
            name: String::new(),
            output: 0,
            points,
            columns: Vec::new(),
        }],
        picture: FacePicture::Wave(WavePicture {
            signal: d
                .outputs
                .first()
                .map_or(SignalRole::Modulation, |port| crate::scene::signal_role(port.signal)),
            zero: 0.0,
            under,
            ..WavePicture::default()
        }),
        ..FaceValue::default()
    }
}

#[cfg(test)]
mod tests;
