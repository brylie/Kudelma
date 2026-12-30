//! The slide rows in the app: their picture and words from the voice values
//! of their module (module-faces.md, The slide rows).

use super::FaceReadings;
use super::contour::{SECOND_READS, VOICE_READS};
use kudelma_canvas::{FacePicture, FaceValue, MAX_SLIDE_ROWS, PanelValues, SlidesLive, SlidesPicture, WidgetValue};
use kudelma_core::{
    Controller, DisplayRange, DisplaySpec, EXAMPLE_SLIDES, FaceDraw, FaceSpec, MAX_VOICE_VALUES, ModuleDescriptor,
    ModuleId, Node, SlidesDraw,
};
use kudelma_patch::Hierarchy;

/// The steps a light is compared by across its range.
const STEPS: f32 = 255.0;

/// The least move of a voice that the picture takes, in semitones: under a
/// pixel everywhere on the axis.
const GAP_STEP: f32 = 0.02;

/// The least change of the time left that the picture takes, in seconds. The
/// words show tenths.
const LEFT_STEP: f32 = 0.05;

/// The range in which the changes of `display`, which `face` reads, are
/// compared. The whole range of a slide would make steps of half a second
/// from the time left, so slide rows compare by steps of their own.
pub(crate) fn read_range(face: &FaceSpec, display: &DisplaySpec) -> DisplayRange {
    let step = match face.draws {
        FaceDraw::Slides(draw) if display.name == draw.gap => GAP_STEP,
        FaceDraw::Slides(draw) if display.name == draw.left => LEFT_STEP,
        _ => return display.range,
    };
    DisplayRange {
        min: 0.0,
        max: step * STEPS,
        ..display.range
    }
}

/// How many voices module `id` moves, or `None` with no cable in.
fn voices(controller: &Controller, id: ModuleId, d: &ModuleDescriptor, draw: &SlidesDraw) -> Option<usize> {
    super::is_fed(controller.graph(), id, d, draw.input)
        .then(|| (super::voices(controller, id) as usize).clamp(1, MAX_SLIDE_ROWS))
}

/// The still picture of `voices` rows, or of the example for `None`, and the
/// still part of its words.
pub(crate) fn value(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    draw: &SlidesDraw,
    node: &Node,
    voices: Option<usize>,
) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let mut parts = vec![format!("{}.", super::name(d, face, &node.params))];
    let picture = if let Some(count) = voices {
        SlidesPicture::Rows(count)
    } else {
        let example = (draw.example)(&node.params);
        let index = d.param_index(example.time);
        let time = index
            .and_then(|index| Some(super::value_words(&node.spec(index)?, node.params[index])))
            .unwrap_or_default();
        parts.push(format!("No cable in. {} {time}.", example.said));
        SlidesPicture::Example {
            slides: std::array::from_fn(|n| [EXAMPLE_SLIDES[n] / EXAMPLE_SLIDES[0], example.arrives[n]]),
            word: example.word,
            time,
        }
    };
    // The key is the picture itself: it changes when what is drawn or said
    // does, and at no other time.
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    format!("{picture:?}{parts:?}").hash(&mut hasher);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        picture: FacePicture::Slides(picture),
        ..FaceValue::default()
    }
}

/// What the rows show now, and how many voices still slide.
fn live(
    (id, widget): (ModuleId, usize),
    face: &FaceSpec,
    draw: &SlidesDraw,
    readings: &FaceReadings,
    count: usize,
) -> (SlidesLive, usize) {
    let read = |index: usize| {
        let value = readings.reads.get(&(id.0, widget, index)).copied();
        value.filter(|value| value.is_finite())
    };
    // Before the voice values come, the face's own reads give voice 1.
    let every = read(VOICE_READS + MAX_VOICE_VALUES).is_some_and(|voices| voices >= 1.0);
    let own = |name: &str| face.reads.iter().position(|read| *read == name).and_then(read);
    let voice = |voice: usize| match (every, voice) {
        (true, _) => Some((read(VOICE_READS + voice)?, read(SECOND_READS + voice)?)),
        (false, 0) => Some((own(draw.gap)?, own(draw.left)?)),
        (false, _) => None,
    };
    let mut live = SlidesLive::default();
    let (mut sliding, mut last) = (0, 0.0_f32);
    for (n, shown) in live.gaps.iter_mut().enumerate().take(count) {
        // A time under half a step may be the last one that was sent, so it
        // counts as arrived.
        if let Some((gap, left)) = voice(n).filter(|&(_, left)| left > LEFT_STEP * 0.5) {
            *shown = gap;
            sliding += 1;
            last = last.max(left);
        }
    }
    live.words = if sliding == 0 {
        "All there".to_string()
    } else {
        format!("{:.1} s to go", tenths_up(last))
    };
    (live, sliding)
}

/// `seconds` rounded up to a tenth, so a voice that moves never has 0.0 s to
/// go. What rounding adds to a tenth does not count.
fn tenths_up(seconds: f32) -> f32 {
    (seconds * 10.0 - 1e-3).ceil() / 10.0
}

/// What a screen reader hears of the voices now: "5 voices, 4 sliding. 7.5
/// seconds to go."
fn live_words(live: &SlidesLive, count: usize, sliding: usize) -> String {
    let voices = if count == 1 {
        "1 voice".to_string()
    } else {
        format!("{count} voices")
    };
    match sliding {
        0 if count == 1 => format!("{voices}, there."),
        0 => format!("{voices}, all there."),
        _ => format!(
            "{voices}, {sliding} sliding. {}.",
            live.words.replace(" s ", " seconds ")
        ),
    }
}

/// The face's whole line as it is now.
pub(crate) fn line_now(
    controller: &Controller,
    (id, node, widget, face): (ModuleId, &Node, usize, &FaceSpec),
    draw: &SlidesDraw,
    readings: &FaceReadings,
) -> String {
    let d = node.descriptor;
    let count = voices(controller, id, d, draw);
    let mut parts = value(d, face, draw, node, count).parts;
    parts.extend(count.map(|count| {
        let (live, sliding) = live((id, widget), face, draw, readings, count);
        live_words(&live, count, sliding)
    }));
    parts.join(" ")
}

/// Sets the face's picture, its dots, and its description.
pub(crate) fn fill(
    values: &mut PanelValues,
    controller: &Controller,
    hierarchy: &Hierarchy,
    (id, node, index, face): (ModuleId, &Node, usize, &FaceSpec),
    (draw, readings): (&SlidesDraw, &FaceReadings),
) {
    let d = node.descriptor;
    let count = voices(controller, id, d, draw);
    let picture = value(d, face, draw, node, count);
    let mut said: Vec<String> = picture.parts[1..].to_vec();
    let now = count.map_or_else(SlidesLive::default, |count| {
        let (live, sliding) = live((id, index), face, draw, readings, count);
        said.push(live_words(&live, count, sliding));
        live
    });
    said.push(super::PRESS_S.to_string());
    let text = said.join(" ");
    let value = WidgetValue {
        face: Some(picture),
        ..WidgetValue::default()
    };
    let slot = hierarchy.slot_of_part(id);
    for tile in slot.map(|s| s.0).into_iter().chain([id.0]) {
        values.set_face_text(tile, index, text.clone());
        values.set(tile, index, value.clone());
        values.set_slides_live(tile, index, now.clone());
    }
}

#[cfg(test)]
mod tests;
