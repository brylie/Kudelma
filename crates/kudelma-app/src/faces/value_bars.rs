//! The value bars' picture, live bars, and words, from their module's
//! read-out (module-faces.md, The value bars; telemetry.md, Module
//! read-outs). Value Queue draws them.

use kudelma_canvas::{FacePicture, FaceValue, HandlePlace, PanelValues, ValueBarsLive, ValueBarsPicture, WidgetValue};
use kudelma_core::{
    Controller, FaceDraw, FaceSpec, MAX_READOUT, ModuleDescriptor, ModuleId, Node, StoredValues, ValueBarsDraw,
};
use std::hash::{Hash, Hasher};

/// How much of the step below the values may fill for the scale to go down
/// to it. *Why not all:* one value taken would then make every bar jump.
const SHRINK: f32 = 0.8;

/// The highest step of the scale, so a very large value ends the search.
const LAST_STEP: u32 = 120;

/// The highest scale at which the next value has three decimals: two octaves
/// of notes, where two decimals would not tell neighbours apart.
const FINE: f32 = 0.2;

/// How many values the whole state reads out.
const SPOKEN: usize = 8;

/// Step `step` of the scale: 0.01, 0.02, 0.05, 0.1, and on.
fn top(step: u32) -> f32 {
    let decade = 10_f64.powi(i32::try_from(step / 3).unwrap_or(0) - 2);
    ([1.0, 2.0, 5.0][step as usize % 3] * decade) as f32
}

/// The smallest step that holds `most`.
fn fitting(most: f32) -> u32 {
    (0..LAST_STEP).find(|&step| top(step) >= most).unwrap_or(LAST_STEP)
}

/// The largest value, whatever its sign.
fn most(stored: &StoredValues) -> f32 {
    stored.values().iter().fold(0.0, |most, value| value.abs().max(most))
}

/// Whether a value is under 0.
fn below(stored: &StoredValues) -> bool {
    stored.values().iter().any(|value| *value < 0.0)
}

/// What one module's bars show, kept between two wakes of the light thread:
/// the values as last read, and the scale, which depends on what was stored
/// before them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Shown {
    /// The values, as last read.
    stored: StoredValues,
    /// The step of the scale's top.
    step: u32,
    /// Whether the base line is in the middle.
    middle: bool,
}

impl Shown {
    /// The values as first read, on the smallest scale that holds them.
    pub fn first(stored: StoredValues) -> Self {
        Self {
            step: fitting(most(&stored)),
            middle: below(&stored),
            stored,
        }
    }

    /// Takes the values as read now. The scale grows at once, and goes down
    /// one step where the values leave room. The base line stays in the
    /// middle until the store is empty. Values that did not change change
    /// neither.
    pub fn step(&mut self, stored: StoredValues) {
        if stored == self.stored {
            return;
        }
        let most = most(&stored);
        if most > top(self.step) {
            self.step = fitting(most);
        } else if self.step > 0 && most <= top(self.step - 1) * SHRINK {
            self.step -= 1;
        }
        self.middle = !stored.values().is_empty() && (self.middle || below(&stored));
        self.stored = stored;
    }

    /// Which bar leaves next: the newest, or the oldest.
    fn next(&self, newest_leaves: bool) -> Option<usize> {
        let last = self.stored.values().len().checked_sub(1)?;
        Some(if newest_leaves { last } else { 0 })
    }

    /// How many places the row has for a store of `size`: one for each value
    /// too, where lowering the size left more.
    fn places(&self, size: usize) -> usize {
        self.stored.values().len().max(size).max(1)
    }
}

/// The values module `id`'s face reads now, or none when it has not run yet.
pub(crate) fn read_now(controller: &Controller, id: ModuleId) -> StoredValues {
    let mut words = [0; StoredValues::WORDS];
    const { assert!(StoredValues::WORDS <= MAX_READOUT) };
    controller.readout(id, &mut words);
    StoredValues::read(&words)
}

/// The size in `params`.
fn size(d: &ModuleDescriptor, draw: &ValueBarsDraw, params: &[f32]) -> usize {
    let size = d.param_index(draw.size).and_then(|index| params.get(index));
    size.map_or(1, |size| size.round().max(1.0) as usize)
}

/// The face's name: "Value Queue, Queue order".
pub(crate) fn name(d: &ModuleDescriptor, face: &FaceSpec, params: &[f32]) -> String {
    let choice = face.mode.and_then(|mode| {
        let index = d.param_index(mode)?;
        d.params[index].choice_name(*params.get(index)?)
    });
    match choice {
        Some(choice) => format!("{}, {choice} order", d.name),
        None => format!("{} {}", d.name, face.kind.words()),
    }
}

/// A stored value on the face, with `decimals`, and no minus before a 0.
fn number(value: f32, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    let zero = text.trim_start_matches('-').chars().all(|c| matches!(c, '0' | '.'));
    crate::param::with_minus_signs(if zero { text.trim_start_matches('-') } else { &text })
}

/// "8 places", "1 place".
fn places_text(size: usize) -> String {
    format!("{size} place{}", if size == 1 { "" } else { "s" })
}

/// What the bars show for a store of `size`, as it plays now.
fn live(shown: &Shown, size: usize, newest_leaves: bool) -> ValueBarsLive {
    let top = top(shown.step);
    let values = shown.stored.values();
    let next = shown.next(newest_leaves);
    let words = match next {
        None => vec![format!("Empty, {}", places_text(size))],
        Some(next) => {
            let count = values.len();
            let next = number(values[next], if top <= FINE { 3 } else { 2 });
            let short = format!("{count} of {size}, next {next}");
            let full = (count >= size).then(|| format!("{count} of {size}, full, next {next}"));
            full.into_iter().chain([short]).collect()
        }
    };
    ValueBarsLive {
        bars: values.to_vec(),
        top,
        places: shown.places(size),
        middle: shown.middle,
        next,
        words,
        // An empty store has nothing to measure.
        scale: next.map_or_else(String::new, |_| {
            format!("{}{top}", if shown.middle { "±" } else { "top " })
        }),
    }
}

/// The spoken sentences that move with the store: "5 of 8 stored. Next
/// 0.42."
fn live_words(shown: &Shown, size: usize, newest_leaves: bool) -> String {
    let values = shown.stored.values();
    let Some(next) = shown.next(newest_leaves) else {
        return format!("Empty, {}.", places_text(size));
    };
    let full = if values.len() >= size { ", full" } else { "" };
    format!(
        "{} of {size} stored{full}. Next {}.",
        values.len(),
        said(shown, values[next])
    )
}

/// A value as the face says it, with as many decimals as it writes.
fn said(shown: &Shown, value: f32) -> String {
    super::number_line::said(value, if top(shown.step) <= FINE { 3 } else { 2 })
}

/// The values read out, oldest first: the first [`SPOKEN`], and how many
/// more there are.
fn values_words(shown: &Shown) -> Option<String> {
    let values = shown.stored.values();
    if values.is_empty() {
        return None;
    }
    let first: Vec<String> = values.iter().take(SPOKEN).map(|&value| said(shown, value)).collect();
    let more = match values.len() - first.len() {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    Some(format!("Oldest first: {}{more}.", first.join(", ")))
}

/// The face's whole line, read now, with the values.
pub(crate) fn whole_line(
    controller: &Controller,
    (id, node): (ModuleId, &Node),
    face: &FaceSpec,
    draw: &ValueBarsDraw,
) -> String {
    let d = node.descriptor;
    let params = super::notes::live_params(controller, id, node).unwrap_or_else(|| node.params.clone());
    let shown = Shown::first(read_now(controller, id));
    let mut line = vec![format!("{}.", name(d, face, &node.params))];
    line.push(live_words(
        &shown,
        size(d, draw, &params),
        (draw.newest_leaves)(&params),
    ));
    line.extend(values_words(&shown));
    if super::voices(controller, id) > 1 {
        line.push(super::VOICE_ONE.to_string());
    }
    line.join(" ")
}

/// The still picture for a row of `places`: the size's handle at the right
/// edge of the last place it allows.
pub(crate) fn value(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    draw: &ValueBarsDraw,
    params: &[f32],
    places: usize,
) -> FaceValue {
    let parts = vec![format!("{}.", name(d, face, params))];
    let size = size(d, draw, params);
    let mut hasher = std::hash::DefaultHasher::new();
    (&parts, size, places).hash(&mut hasher);
    let signal = d.output_index(draw.output).map(|port| d.outputs[port].signal);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        handles: vec![HandlePlace {
            x: size as f32 / places.max(size) as f32,
            y: 1.0,
            shown: true,
            lifted: None,
        }],
        picture: FacePicture::ValueBars(ValueBarsPicture {
            signal: signal.map_or(kudelma_style::SignalRole::Modulation, crate::scene::signal_role),
            live: Vec::new(),
        }),
        ..FaceValue::default()
    }
}

/// Where the size is at the parameters `live`, as one point on a row of
/// `places`, with 1 where it is past the last one. Empty when it is where it
/// is set.
pub(crate) fn live_points(draw: &ValueBarsDraw, node: &Node, live: &[f32], places: f32) -> Vec<[f32; 2]> {
    let d = node.descriptor;
    let now = size(d, draw, live);
    if now == size(d, draw, &node.params) {
        return Vec::new();
    }
    let at = now as f32 / places.max(1.0);
    vec![[at.min(1.0), if at > 1.0 { 1.0 } else { 0.0 }]]
}

/// How many places the row shown as face `widget` of `module` has.
pub(crate) fn places_shown(values: &PanelValues, module: u32, widget: usize) -> Option<f32> {
    let live = values.value_bars_live(module, widget)?;
    Some(live.places as f32)
}

/// The face's description: how full the store is, what leaves it next, and
/// that this is voice 1's where the module has more.
fn description(controller: &Controller, id: ModuleId, shown: &Shown, (size, newest): (usize, bool)) -> String {
    let mut text = vec![live_words(shown, size, newest)];
    if super::voices(controller, id) > 1 {
        text.push(super::VOICE_ONE.to_string());
    }
    text.push(super::PRESS_S.to_string());
    text.join(" ")
}

/// Brings the words and the triangle to the parameters `live`, for a frame
/// on which an assignment moved Size or Order and no value came or went.
pub(crate) fn replay(
    values: &mut PanelValues,
    (controller, hierarchy): (&Controller, &kudelma_patch::Hierarchy),
    (id, node, index): (ModuleId, &Node, usize),
    draw: &ValueBarsDraw,
    live: &[f32],
) {
    let Some(kept) = values.value_bars_live(id.0, index) else {
        return;
    };
    let shown = Shown {
        stored: StoredValues::of(&kept.bars),
        step: fitting(kept.top),
        middle: kept.middle,
    };
    let (plays, newest) = (size(node.descriptor, draw, live), (draw.newest_leaves)(live));
    let bars = ValueBarsLive {
        places: kept.places,
        ..self::live(&shown, plays, newest)
    };
    let text = description(controller, id, &shown, (plays, newest));
    let slot = hierarchy.slot_of_part(id).map(|slot| slot.0);
    for tile in slot.into_iter().chain([id.0]) {
        values.set_face_text(tile, index, text.clone());
        values.set_value_bars_live(tile, index, bars.clone());
    }
}

/// Sets one face's picture, description, and live bars. The light thread
/// says when to read the values, and the app keeps their scale. Before it
/// has, as in a picture drawn with no window, they are read here.
pub(crate) fn fill(
    values: &mut PanelValues,
    controller: &Controller,
    hierarchy: &kudelma_patch::Hierarchy,
    (id, node, index, face): (ModuleId, &Node, usize, &FaceSpec),
    (draw, readings): (&ValueBarsDraw, &super::FaceReadings),
) {
    let d = node.descriptor;
    let shown = readings.stored.get(&id.0).copied();
    let shown = shown.unwrap_or_else(|| Shown::first(read_now(controller, id)));
    let params = super::notes::live_params(controller, id, node).unwrap_or_else(|| node.params.clone());
    let (plays, newest) = (size(d, draw, &params), (draw.newest_leaves)(&params));
    let places = shown.places(size(d, draw, &node.params));
    let bars = ValueBarsLive {
        places,
        ..live(&shown, plays, newest)
    };
    let text = description(controller, id, &shown, (plays, newest));
    let mut face_value = value(d, face, draw, &node.params, places);
    // The dashed line is a live value, set apart: keep the one shown.
    if let (Some(FacePicture::ValueBars(old)), FacePicture::ValueBars(new)) = (
        values
            .get(id.0, index)
            .and_then(|v| v.face.as_ref())
            .map(|f| &f.picture),
        &mut face_value.picture,
    ) {
        new.live.clone_from(&old.live);
    }
    let value = WidgetValue {
        face: Some(face_value),
        ..WidgetValue::default()
    };
    for tile in hierarchy.slot_of_part(id).map(|slot| slot.0).into_iter().chain([id.0]) {
        values.set_face_text(tile, index, text.clone());
        values.set(tile, index, value.clone());
        values.set_value_bars_live(tile, index, bars.clone());
    }
}

impl crate::App {
    /// Reads the values of each face of value bars that the light thread
    /// woke, and moves its scale (module-faces.md, The value bars).
    pub(crate) fn take_stored(&mut self, woken: &[(u32, crate::lights::readouts::Wake)]) {
        use crate::lights::readouts::Wake;
        if woken.is_empty() {
            return;
        }
        let controller = &self.session.controller;
        let shown = &mut self.session.stored_values;
        shown.retain(|id, _| controller.graph().node(ModuleId(*id)).is_some());
        for &(module, wake) in woken {
            let id = ModuleId(module);
            let bars = controller.graph().node(id).is_some_and(|node| {
                let mut faces = node.descriptor.panel.widgets.iter().filter_map(|w| w.face_spec());
                faces.any(|face| matches!(face.draws, FaceDraw::ValueBars(_)))
            });
            if !bars {
                continue;
            }
            let stored = read_now(controller, id);
            match shown.get_mut(&module).filter(|_| wake != Wake::New) {
                Some(shown) => shown.step(stored),
                None => {
                    shown.insert(module, Shown::first(stored));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
