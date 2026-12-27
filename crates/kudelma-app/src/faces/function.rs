//! What a function curve draws: the module's own function of A at the B it
//! reads now, and the dot at A and Out (module-faces.md, The function
//! curve). The curve comes from the function the audio code uses, so the
//! picture and the sound cannot differ.

use super::FaceReadings;
use kudelma_canvas::{FacePicture, FaceValue, FunctionLive, FunctionPicture, PanelValues, WidgetValue};
use kudelma_core::{Controller, FaceSpec, FunctionDraw, FunctionShape, ModuleDescriptor, ModuleId, Node};

/// The even steps that the curve is worked out at: about one for each
/// pixel of a tile's plot.
const STEPS: usize = 180;

/// How far beside a jump its two sides are read, as a share of the axis.
const BESIDE: f32 = 1e-5;

/// How far a point may stand off the line through its neighbours before the
/// curve keeps it, as a share of the plot: well under a pixel.
const OFF_LINE: f32 = 5e-4;

/// The least change of the curve that is drawn again, in pixels.
const LEAST_CHANGE: f32 = 0.1;

/// Two steps of a rounding closer than this, in pixels, are drawn as one
/// straight line through them.
const LEAST_STEP: f32 = 3.0;

/// The places in one step of a rounding that its middle is worked out from.
const STEP_PARTS: usize = 16;

/// The face's name: "Function, Power curve".
pub(crate) fn name(d: &ModuleDescriptor, face: &FaceSpec, params: &[f32]) -> String {
    let choice = face.mode.and_then(|mode| {
        let index = d.param_index(mode)?;
        d.params[index].choice_name(*params.get(index)?)
    });
    match choice {
        Some(choice) => format!("{}, {choice} curve", d.name),
        None => format!("{} {}", d.name, face.kind.words()),
    }
}

/// What the module reads now: its parameters as they play, and its two
/// inputs, `None` where nothing has arrived yet.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Now {
    /// The parameters, with what an assignment makes of them.
    params: Vec<f32>,
    /// The input across.
    a: Option<f32>,
    /// The second input.
    b: Option<f32>,
}

/// What module `id` reads now: each input from the probe on the output its
/// cable comes from, or its normal with no cable.
pub(crate) fn now(
    controller: &Controller,
    (id, node): (ModuleId, &Node),
    draw: &FunctionDraw,
    readings: &FaceReadings,
) -> Now {
    let input = |name: &str| {
        super::number_line::input_now(controller.graph(), (id, node.descriptor), name, readings)
            .filter(|value| value.is_finite())
    };
    Now {
        params: super::notes::live_params(controller, id, node).unwrap_or_else(|| node.params.clone()),
        a: input(draw.a),
        b: input(draw.b),
    }
}

/// A place on an axis, from 0 to 1 inside it.
fn place(value: f32, [low, high]: [f32; 2]) -> f32 {
    (value - low) / (high - low)
}

/// An axis's end as it is written: a whole number.
fn end(value: f32) -> String {
    crate::param::with_minus_signs(&format!("{value:.0}"))
}

/// The still picture: the axes of the function that plays.
fn picture(d: &ModuleDescriptor, draw: &FunctionDraw, params: &[f32]) -> FunctionPicture {
    let shape = (draw.shape)(params);
    let input = d.input_index(draw.a).map(|port| d.inputs[port].label);
    let output = d.output_index(draw.output).map(|port| &d.outputs[port]);
    let zero = |[low, high]: [f32; 2]| (low < 0.0 && high > 0.0).then(|| place(0.0, [low, high]));
    FunctionPicture {
        signal: output.map_or(kudelma_style::SignalRole::Modulation, |port| {
            crate::scene::signal_role(port.signal)
        }),
        across: [
            end(shape.across[0]),
            format!("{} {}", input.unwrap_or_default(), end(shape.across[1])),
        ],
        up: [
            end(shape.up[0]),
            format!("{} {}", output.map_or("", |port| port.label), end(shape.up[1])),
        ],
        zero: [zero(shape.across), zero(shape.up)],
    }
}

/// The face's value with nothing read yet: its axes and its name.
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, draw: &FunctionDraw, params: &[f32]) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let parts = vec![format!("{}.", name(d, face, params))];
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for param in params {
        param.to_bits().hash(&mut hasher);
    }
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        picture: FacePicture::Function(picture(d, draw, params)),
        ..FaceValue::default()
    }
}

/// Where the function jumps on its axis, left to right, its two ends too: a
/// step can start at the last place, and its line is then upright there as
/// everywhere. `None` where two
/// jumps stand closer than [`LEAST_STEP`] on a plot `width` pixels wide.
fn jumps(draw: &FunctionDraw, shape: &FunctionShape, (params, b): (&[f32], f32), width: f32) -> Option<Vec<f32>> {
    let [low, high] = shape.across;
    let Some([first, apart]) = (draw.jumps)(params, b) else {
        return Some(Vec::new());
    };
    if apart <= 0.0 {
        return Some(Vec::from_iter((low < first && first < high).then_some(first)));
    }
    if apart / (high - low) * width < LEAST_STEP {
        return None;
    }
    let from = ((low - first) / apart).floor() as i32;
    let to = ((high - first) / apart).ceil() as i32;
    let beside = (high - low) * BESIDE;
    let all = (from..=to).map(|k| first + k as f32 * apart);
    let inside = all.filter(|&at| low - beside < at && at < high + beside);
    Some(inside.map(|at| at.clamp(low, high)).collect())
}

/// The curve at `b`, as lines through places on the axes, cut at the plot's
/// top and foot. A jump is an upright line that joins its two sides, unless
/// they leave the plot in opposite directions. Steps too close to see are
/// one straight line through them.
pub(crate) fn curve(draw: &FunctionDraw, params: &[f32], b: f32, width: f32) -> Vec<Vec<[f32; 2]>> {
    let shape = (draw.shape)(params);
    let [low, high] = shape.across;
    let up = |a: f32| place((draw.apply)(params, a, b), shape.up);
    let Some(jumps) = jumps(draw, &shape, (params, b), width) else {
        let step = (draw.jumps)(params, b).map_or(0.0, |[_, apart]| apart);
        let middle = |a: f32| {
            let part = |n: usize| ((n as f32 + 0.5) / STEP_PARTS as f32 - 0.5) * step;
            (0..STEP_PARTS)
                .map(|n| up(a + part(n)) - part(n) / (shape.up[1] - shape.up[0]))
                .sum::<f32>()
                / STEP_PARTS as f32
        };
        return cut(&[[0.0, middle(low)], [1.0, middle(high)]]);
    };
    let beside = (high - low) * BESIDE;
    let mut lines: Vec<Vec<[f32; 2]>> = vec![vec![[0.0, up(low)]]];
    let mut next = jumps.iter().copied().peekable();
    for step in 1..=STEPS {
        let at = low + (high - low) * step as f32 / STEPS as f32;
        while let Some(jump) = next.next_if(|&jump| jump <= at) {
            let x = place(jump, shape.across);
            let (left, right) = (up(jump - beside), up(jump + beside));
            lines.last_mut().expect("starts with one line").push([x, left]);
            let gap = (left < 0.0 && right > 1.0) || (left > 1.0 && right < 0.0);
            if gap {
                lines.push(Vec::new());
            }
            lines.last_mut().expect("starts with one line").push([x, right]);
        }
        // A step that falls on a jump stands on one of its two sides.
        if jumps.iter().all(|jump| (jump - at).abs() > beside) {
            let x = place(at, shape.across);
            lines.last_mut().expect("starts with one line").push([x, up(at)]);
        }
    }
    let cut = lines.iter().flat_map(|line| cut(line));
    cut.filter(|line| seen(line)).map(|line| thinned(&line)).collect()
}

/// Whether `line` is longer than a point. A curve that only touches the
/// plot's edge from outside would leave a speck there that says nothing.
fn seen(line: &[[f32; 2]]) -> bool {
    let far = |pair: &[[f32; 2]]| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
    line.windows(2).map(far).sum::<f32>() > OFF_LINE
}

/// `line` cut to the plot, from 0 to 1 up: the parts inside it.
fn cut(line: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    let mut parts: Vec<Vec<[f32; 2]>> = Vec::new();
    for pair in line.windows(2) {
        let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
        if (ay < 0.0 && by < 0.0) || (ay > 1.0 && by > 1.0) {
            continue;
        }
        let held = |x: f32, y: f32| {
            let end = y.clamp(0.0, 1.0);
            let x = if end == y {
                x
            } else {
                ax + (bx - ax) * (end - ay) / (by - ay)
            };
            [x, end]
        };
        let (from, to) = (held(ax, ay), held(bx, by));
        match parts.last_mut().filter(|part| part.last() == Some(&from)) {
            Some(part) => part.push(to),
            None => parts.push(vec![from, to]),
        }
    }
    parts
}

/// `line` without the points that stand on the line through their
/// neighbours, so a straight stretch is one piece.
fn thinned(line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let (Some(&first), Some(&last)) = (line.first(), line.last()) else {
        return Vec::new();
    };
    let [dx, dy] = [last[0] - first[0], last[1] - first[1]];
    let length = dx.hypot(dy);
    let off = |[x, y]: [f32; 2]| {
        let [x, y] = [x - first[0], y - first[1]];
        if length > 0.0 {
            ((x * dy - y * dx) / length).abs()
        } else {
            x.hypot(y)
        }
    };
    let inner = line.iter().enumerate().take(line.len() - 1).skip(1);
    let far = inner
        .map(|(n, &point)| (n, off(point)))
        .max_by(|a, b| a.1.total_cmp(&b.1));
    match far.filter(|&(_, off)| off > OFF_LINE) {
        Some((n, _)) => {
            let mut points = thinned(&line[..=n]);
            points.pop();
            points.extend(thinned(&line[n..]));
            points
        }
        None => vec![first, last],
    }
}

/// Whether the curve at `b` differs from the one at `drawn` by a tenth of a
/// pixel somewhere, on a plot of `size` pixels.
fn moved(draw: &FunctionDraw, params: &[f32], [drawn, b]: [f32; 2], [width, height]: [f32; 2]) -> bool {
    let shape = (draw.shape)(params);
    let [low, high] = shape.across;
    let up = |a: f32, b: f32| place((draw.apply)(params, a, b), shape.up).clamp(0.0, 1.0);
    let sides = [drawn, b].map(|b| jumps(draw, &shape, (params, b), width));
    let apart = match &sides {
        [Some(old), Some(new)] => {
            old.len() != new.len()
                || old
                    .iter()
                    .zip(new)
                    .any(|(old, new)| (old - new).abs() / (high - low) * width >= LEAST_CHANGE)
        }
        [old, new] => old.is_some() != new.is_some(),
    };
    apart
        || (0..=STEPS).any(|step| {
            let at = low + (high - low) * step as f32 / STEPS as f32;
            (up(at, drawn) - up(at, b)).abs() * height >= LEAST_CHANGE
        })
}

/// A value on the face: two decimals, and no minus before a 0.
fn number(value: f32) -> String {
    let text = format!("{value:.2}");
    crate::param::with_minus_signs(if text == "-0.00" { "0.00" } else { &text })
}

/// A value as the face says it, with no 0 at its end: "minus 0.5", "2".
fn said(value: f32) -> String {
    let text = super::number_line::said(value, 2);
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// "A 0.64, B 2.00, Out 0.41", with each value and the output's name written
/// by the caller. A function that does not use B leaves it out.
fn sentence(draw: &FunctionDraw, now: &Now, out: &str, write: fn(f32) -> String) -> Option<String> {
    let (a, b) = (now.a?, now.b?);
    let uses_b = (draw.shape)(&now.params).uses_b;
    let second = if uses_b {
        format!(" B {},", write(b))
    } else {
        String::new()
    };
    let result = write((draw.apply)(&now.params, a, b));
    Some(format!("A {},{second} {out} {result}", write(a)))
}

/// What the face shows now. `kept` is what it shows already: its curve stays
/// while B has moved it by less than [`LEAST_CHANGE`], measured from the
/// curve last drawn, so a slow drift is still drawn. The dot is worked out
/// from A and B, so it is always on the curve.
pub(crate) fn live(draw: &FunctionDraw, now: &Now, kept: Option<&FunctionLive>, size: [f32; 2]) -> FunctionLive {
    let Some(b) = now.b else {
        return FunctionLive::default();
    };
    let shape = (draw.shape)(&now.params);
    let same = kept.filter(|kept| {
        kept.drawn
            .split_last()
            .is_some_and(|(&drawn, params)| params == now.params && !moved(draw, params, [drawn, b], size))
    });
    let (curve, drawn) = match same {
        Some(kept) => (kept.curve.clone(), kept.drawn.clone()),
        None => {
            let drawn = now.params.iter().copied().chain([b]).collect();
            (curve(draw, &now.params, b, size[0]), drawn)
        }
    };
    let past = |place: f32| f32::from(i8::from(place > 1.0) - i8::from(place < 0.0));
    let at = now.a.map(|a| {
        let across = place(a, shape.across);
        let across = if shape.cycle { across.rem_euclid(1.0) } else { across };
        [across, place((draw.apply)(&now.params, a, b), shape.up)]
    });
    FunctionLive {
        curve,
        drawn,
        dot: at.map(|at| at.map(|place| place.clamp(0.0, 1.0))),
        past: at.map_or([0.0; 2], |at| at.map(past)),
        words: sentence(draw, now, "Out", number).unwrap_or_default(),
    }
}

/// The spoken sentences after the name: "A 0.64, B 2, out 0.41.", and that
/// they are voice 1's where the module has more.
fn live_words(controller: &Controller, id: ModuleId, draw: &FunctionDraw, now: &Now) -> Vec<String> {
    let mut words = Vec::new();
    words.extend(sentence(draw, now, "out", said).map(|words| format!("{words}.")));
    if super::voices(controller, id) > 1 {
        words.push(super::VOICE_ONE.to_string());
    }
    words
}

/// The whole spoken line, read now.
pub(crate) fn whole_line(controller: &Controller, (id, node): (ModuleId, &Node), face: &FaceSpec, now: &Now) -> String {
    let mut line = vec![format!("{}.", name(node.descriptor, face, &now.params))];
    if let kudelma_core::FaceDraw::Function(draw) = face.draws {
        line.extend(live_words(controller, id, &draw, now));
    }
    line.join(" ")
}

/// Sets one function curve's picture, description, and live marks. The axes
/// are the function's that plays, so an assignment on it changes them as a
/// live value (module-faces.md, The function curve).
pub(crate) fn fill(
    values: &mut PanelValues,
    controller: &Controller,
    hierarchy: &kudelma_patch::Hierarchy,
    (id, node, index, face): (ModuleId, &Node, usize, &FaceSpec),
    (draw, readings): (&FunctionDraw, &FaceReadings),
) {
    let d = node.descriptor;
    let now = now(controller, (id, node), draw, readings);
    let size = super::own_layout(d, face, &node.params).map_or([0.0; 2], |own| [own.plot.width, own.plot.height]);
    let shown = live(draw, &now, values.function_live(id.0, index), size);
    let mut description = live_words(controller, id, draw, &now);
    description.push(super::PRESS_S.to_string());
    let text = description.join(" ");
    let value = WidgetValue {
        face: Some(value(d, face, draw, &now.params)),
        ..WidgetValue::default()
    };
    let moving = now.params != node.params;
    for tile in hierarchy.slot_of_part(id).map(|slot| slot.0).into_iter().chain([id.0]) {
        values.set_face_text(tile, index, text.clone());
        values.set_function_live(tile, index, shown.clone());
        if moving {
            values.set_live(tile, index, value.clone());
        } else {
            values.set(tile, index, value.clone());
        }
    }
}

#[cfg(test)]
mod tests;
