//! The taps face in the app (module-faces.md, The taps face): its still
//! picture, its readouts, and its words, from the module's own
//! functions in its `FaceDraw::Taps`.
//!
//! The module gives its time, its stems, and its words; this file places
//! them on the face's fixed logarithmic axis and names the axis's ends and
//! decades. It runs on the control thread when the face's key changes.

#![expect(
    clippy::disallowed_methods,
    reason = "edge: reads names from a descriptor's own panel, face, and data specs (ADR-0080)"
)]

use super::value_words;
use kudelma_canvas::{Decade, EchoKind, EchoPicture, EchoStem, EchoSweep, FacePicture, FaceValue, log_position};
use kudelma_core::{FaceDraw, FaceSpec, ModuleDescriptor, Node, PanelRead, StemKind, TapsPicture, Tempo};

/// The decades a taps axis may tick, in seconds, with their labels
/// (module-faces.md, Decade ticks).
const DECADES: [(f32, &str); 5] = [
    (0.001, "1 ms"),
    (0.01, "10 ms"),
    (0.1, "100 ms"),
    (1.0, "1 s"),
    (10.0, "10 s"),
];

/// The least step along the axis, as a share of its length, between two
/// stems the face keeps (see [`thinned`]).
const THIN: f32 = 0.001;

/// Where each copy of a sweep is now; none while motion is reduced, when the
/// still band stands for it (module-faces.md, A sweep on the taps face).
pub(crate) fn live(
    id: kudelma_core::ModuleId,
    widget: usize,
    face: &FaceSpec,
    readings: &super::FaceReadings,
) -> kudelma_canvas::TapsLive {
    let mut live = kudelma_canvas::TapsLive::default();
    if let FaceDraw::Taps { sweep: Some(sweep), .. } = face.draws
        && !readings.reduced
    {
        for (at, name) in live.copies.iter_mut().zip(sweep.copies) {
            *at = super::field::read(id, widget, face, name, readings)
                .unwrap_or(0.0)
                .min(1.0);
        }
    }
    live
}

/// What a taps face shows now: its stems from the module's own function,
/// its readouts, and its words in sentences.
pub(crate) fn value(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    node: &Node,
    sample_rate: f32,
    tempo: Tempo,
    key: u64,
) -> FaceValue {
    let FaceDraw::Taps { stems, line, .. } = face.draws else {
        return FaceValue::default();
    };
    let params = &node.params;
    let picture = stems(params, tempo, f64::from(sample_rate));
    let parts = spoken(d, line, params, tempo, &picture);
    FaceValue {
        line: parts.join(" "),
        readouts: readouts(d, face, node, &picture),
        key,
        parts,
        picture: FacePicture::Taps(echoes(face, params, tempo, &picture)),
        widest: (face.shows.iter())
            .filter(|param| shown(d, param, params))
            .filter_map(|param| Some(super::widest_value(&d.params[d.param_index(param)?])))
            .collect(),
        ..FaceValue::default()
    }
}

/// The picture of `picture`'s stems on the face's axis.
fn echoes(face: &FaceSpec, params: &[f32], tempo: Tempo, picture: &TapsPicture) -> EchoPicture {
    let FaceDraw::Taps {
        axis,
        beats,
        direct,
        sweep,
        signed,
        ..
    } = face.draws
    else {
        return EchoPicture::default();
    };
    EchoPicture {
        ends: [end_label(axis[0]), end_label(axis[1])],
        decades: DECADES
            .iter()
            .filter(|(seconds, _)| axis[0] < *seconds && *seconds < axis[1])
            .map(|&(seconds, label)| Decade {
                at: log_position(seconds, axis),
                label: label.to_string(),
            })
            .collect(),
        stems: thinned(picture, signed, axis),
        beats: if beats { beat_places(tempo, axis) } else { Vec::new() },
        // A stem at time 0, the Diffuser's first output, is never thinned:
        // it is the first kept.
        first_echo: usize::from(picture.stems.first().is_some_and(|stem| stem.time <= 0.0)),
        direct,
        sweep: sweep.map(|sweep| EchoSweep {
            band: (sweep.band)(params).map(|seconds| log_position(seconds, axis)),
            level: picture
                .stems
                .iter()
                .find(|stem| stem.kind != StemKind::Dry)
                .map_or(1.0, |stem| stem.level),
        }),
    }
}

/// Each readout shown: its label and its words.
fn readouts(d: &ModuleDescriptor, face: &FaceSpec, node: &Node, picture: &TapsPicture) -> Vec<(String, String)> {
    let params = &node.params;
    // Each in its knob's words, or for a choice its
    // name and the time it gives; a held time adds where it is held
    // (module-faces.md, The handles; delay-effect.md, When the face is
    // built).
    let time_words = kudelma_core::seconds_text(picture.time, None);
    let at = if picture.held {
        format!("held at {time_words}")
    } else {
        time_words
    };
    face.said_params()
        .filter(|param| shown(d, param, params))
        .filter_map(|param| d.param_index(param))
        .filter_map(|i| {
            let spec = node.spec(i)?;
            let words = value_words(&spec, params[i]);
            // A choice always says its time; a time says it only when held.
            let with_time = !spec.options.choices.is_empty() || (spec.unit == "s" && picture.held);
            let words = if with_time { format!("{words}, {at}") } else { words };
            Some((spec.label.to_string(), words))
        })
        .collect()
}

/// The face's words now, as sentences.
fn spoken(
    d: &ModuleDescriptor,
    line: fn(&PanelRead<'_>) -> String,
    params: &[f32],
    tempo: Tempo,
    picture: &TapsPicture,
) -> Vec<String> {
    // The words read the display values from the picture: `time_now` is
    // T and `held` whether T is held, the same reading as the stems.
    let mut displays = [0.0; kudelma_core::MAX_DISPLAYS];
    for (value, display) in displays.iter_mut().zip(d.displays) {
        *value = match display.name {
            kudelma_core::shared_names::taps::TIME_NOW => picture.time as f32,
            kudelma_core::shared_names::taps::HELD => f32::from(u8::from(picture.held)),
            _ => 0.0,
        };
    }
    sentences(&line(&PanelRead {
        data: &[],
        displays: &displays[..d.displays.len().min(displays.len())],
        params,
        tempo: tempo.bpm,
        quarters_per_bar: tempo.quarters_per_bar,
        // A taps face's line speaks of its taps, never of a cable.
        inputs_cabled: 0,
        link: None,
    }))
}

/// The beat ticks' places along the axis, shortest first: each power of two
/// of the beat from 1/16 to a whole note, in quarter notes, and 1 bar, at
/// the tempo; those inside the axis, a bar that is a whole note once
/// (module-faces.md, The taps face, Beat ticks).
fn beat_places(tempo: Tempo, axis: [f32; 2]) -> Vec<f32> {
    let mut quarters = vec![0.25, 0.5, 1.0, 2.0, 4.0, tempo.quarters_per_bar];
    quarters.sort_by(f64::total_cmp);
    quarters.dedup();
    quarters
        .into_iter()
        .map(|q| (q * 60.0 / tempo.bpm) as f32)
        .filter(|&seconds| axis[0] <= seconds && seconds <= axis[1])
        .map(|seconds| log_position(seconds, axis))
        .collect()
}

/// True when the parameter `param` shows in this mode.
fn shown(d: &ModuleDescriptor, param: &str, params: &[f32]) -> bool {
    d.param_index(param).is_some_and(|i| d.is_shown(i, params))
}

/// Where `seconds` stands along the axis. The sound at time 0 has a column
/// of its own before the axis where `apart` is true, on a signed face
/// (module-faces.md, The taps face, The direct sound's column).
fn along(seconds: f32, apart: bool, axis: [f32; 2]) -> f32 {
    if apart && seconds <= 0.0 {
        kudelma_canvas::BEFORE_AXIS
    } else {
        log_position(seconds, axis)
    }
}

/// The stems placed on the axis, each closer than a thousandth of the axis
/// to the one kept before it left out, unless it is the last: no face can tell them apart, and a short time at full feedback
/// would give thousands. The spoken count is the module's, not this.
fn thinned(picture: &TapsPicture, signed: bool, axis: [f32; 2]) -> Vec<EchoStem> {
    let mut kept: Vec<EchoStem> = Vec::new();
    let count = picture.stems.len();
    for (i, stem) in picture.stems.iter().enumerate() {
        let echo = EchoStem {
            at: along(stem.time, signed, axis),
            level: stem.level,
            faded: stem.faded,
            kind: match stem.kind {
                StemKind::Echo | StemKind::Dry => EchoKind::Plain,
                StemKind::Adrift(share) => EchoKind::Adrift(share),
                StemKind::Smeared(share) => EchoKind::Smeared(share),
                StemKind::Dulled(share) => EchoKind::Dulled(share),
            },
        };
        let close = kept.last().is_some_and(|last| echo.at - last.at < THIN);
        if !close || i + 1 == count {
            kept.push(echo);
        }
    }
    kept
}

/// An axis end's label: a fixed string with no trailing zeros, "0.1 ms",
/// "200 ms", "2 s", not a knob's text (module-faces.md, End labels).
pub(crate) fn end_label(seconds: f32) -> String {
    let tenths = |value: f32| (value * 10.0).round() / 10.0;
    if seconds < 1.0 {
        format!("{} ms", tenths(seconds * 1_000.0))
    } else {
        format!("{} s", tenths(seconds))
    }
}

/// A module's words as the sentences of a face's spoken line, each with its
/// full stop: "Simple Delay. 200 ms." gives "Simple Delay." and "200 ms.". The
/// first, the name, is never dropped (module-faces.md, A face on a tile).
pub(crate) fn sentences(text: &str) -> Vec<String> {
    let mut parts: Vec<String> = text
        .split(". ")
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            if part.ends_with('.') {
                part.to_string()
            } else {
                format!("{part}.")
            }
        })
        .collect();
    if parts.is_empty() {
        parts.push(String::new());
    }
    parts
}

/// The index of a taps face's time parameter: the first it says in seconds.
/// Its band runs from the time the module moves to (module-faces.md, The
/// band shows modulation).
pub(crate) fn time_param(d: &ModuleDescriptor, face: &FaceSpec) -> Option<usize> {
    face.said_params()
        .filter_map(|param| d.param_index(param))
        .find(|&i| d.params[i].unit == "s")
}

/// The parameter whose cable and assignments move a taps face's time
/// `along`: the shown one of the time and the choice that takes its place, so
/// Note's in Notes mode. Its band and sentence still take the time's
/// anchor, axis, and words (module-faces.md, The band shows modulation).
/// Any other parameter is its own source.
pub(crate) fn band_source(d: &ModuleDescriptor, face: &FaceSpec, params: &[f32], along: usize) -> usize {
    if time_param(d, face) != Some(along) || d.is_shown(along, params) {
        return along;
    }
    face.said_params()
        .filter_map(|param| d.param_index(param))
        .find(|&to| !d.params[to].options.choices.is_empty() && d.is_shown(to, params))
        .unwrap_or(along)
}

/// The time and the choice among `params` that take each other's place, as
/// pairs of indices in both directions, or none.
pub(crate) fn swaps(d: &ModuleDescriptor, params: &[&str]) -> Vec<(usize, usize)> {
    let place = |is: fn(&kudelma_core::ParamSpec) -> bool| {
        params
            .iter()
            .position(|param| d.param_index(param).is_some_and(|i| is(&d.params[i])))
    };
    match (place(|p| p.unit == "s"), place(|p| !p.options.choices.is_empty())) {
        (Some(time), Some(choice)) => vec![(time, choice), (choice, time)],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests;
