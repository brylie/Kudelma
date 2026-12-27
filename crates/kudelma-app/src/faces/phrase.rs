//! A phrase picture's notes and words, from its module's clip and its read-out
//! (module-faces.md, The phrase picture; telemetry.md, Module read-outs). The
//! Note Cycle draws it.

use crate::motion::{Gate, STEP};
use kudelma_canvas::{FacePicture, FaceValue, PhraseLive, PhraseNote, PhrasePicture};
use kudelma_core::{
    Controller, FaceDraw, FaceSpec, ModuleDescriptor, ModuleId, Node, Note, Notes, PhraseDraw, PhraseState, SlotData,
    Tempo,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

/// Semitones in one unit of pitch, 0.1 per octave.
const SEMITONES: f32 = 120.0;

/// What a picture says in place of its notes when the phrase has none.
const NO_NOTES: &str = "No notes";
/// What it says when every note starts past the end, where none can sound.
const PAST_THE_END: &str = "All notes are past the end";

/// What `face` draws, if it is a phrase picture.
fn draw_of(face: &FaceSpec) -> Option<PhraseDraw> {
    match face.draws {
        FaceDraw::Phrase(draw) => Some(draw),
        _ => None,
    }
}

/// What module `id` publishes now, or a phrase at rest before its first
/// read-out.
pub(crate) fn state_now(controller: &Controller, id: ModuleId) -> PhraseState {
    let mut words = [0; PhraseState::WORDS];
    controller.readout(id, &mut words);
    PhraseState::read(&words)
}

/// The clip that `node` plays: the slot's own first phrase while nothing was
/// stored in it.
pub(crate) fn clip(draw: &PhraseDraw, node: &Node) -> Option<Arc<Notes>> {
    let slot = node.descriptor.data.iter().position(|slot| slot.name == draw.clip)?;
    let played = match node.data(slot)? {
        SlotData::Empty => SlotData::played_default(&node.descriptor.data[slot]),
        stored => stored.clone(),
    };
    match played {
        SlotData::Notes(notes) => Some(notes),
        _ => None,
    }
}

/// The parameter that is the length of the phrase, by its place.
pub(crate) fn length_index(draw: &PhraseDraw, node: &Node) -> Option<usize> {
    let mut params = node.descriptor.params.iter();
    params.position(|param| param.name == draw.length)
}

/// The length of the phrase that `node` plays, in bars.
pub(crate) fn bars(draw: &PhraseDraw, node: &Node) -> Option<u32> {
    let length = length_index(draw, node)?;
    let spec = &node.descriptor.params[length];
    Some(spec.clamp(node.params[length]).max(1.0) as u32)
}

/// For each note, where the next one at its pitch starts, in quarter notes.
fn next_starts(notes: &[Note]) -> Vec<Option<f32>> {
    // Adding 0 makes -0 the same pitch as 0.
    let place = |at: &usize| (notes[*at].pitch + 0.0, notes[*at].start);
    let mut order: Vec<usize> = (0..notes.len()).collect();
    // The last of each pitch first, so the one before in the list is the next.
    order.sort_by(|a, b| {
        let (a, b) = (place(a), place(b));
        a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1))
    });
    let mut starts = vec![None; notes.len()];
    let mut before: Option<(&Note, Option<f32>)> = None;
    for at in order {
        let note = &notes[at];
        let next = match before {
            Some((other, _)) if other.pitch != note.pitch => None,
            Some((other, _)) if other.start > note.start => Some(other.start),
            Some((_, next)) => next,
            None => None,
        };
        starts[at] = next;
        before = Some((note, next));
    }
    starts
}

/// The notes of `node` that can sound, over `bars` bars at `tempo`, fitted to
/// the pitches they have.
fn picture(draw: &PhraseDraw, node: &Node, bars: u32, tempo: Tempo) -> PhrasePicture {
    let beats = (f64::from(bars) * tempo.quarters_per_bar) as f32;
    let clip = clip(draw, node);
    let notes = clip.as_deref().map(Notes::notes).unwrap_or_default();
    let heard = || notes.iter().enumerate().filter(|(_, note)| note.start < beats);
    let ends = heard().fold(None, |ends: Option<[f32; 2]>, (_, note)| {
        let [low, high] = ends.unwrap_or([note.pitch; 2]);
        Some([low.min(note.pitch), high.max(note.pitch)])
    });
    let Some([low, high]) = ends else {
        return PhrasePicture {
            bars,
            beats,
            empty: if notes.is_empty() { NO_NOTES } else { PAST_THE_END }.to_string(),
            ..PhrasePicture::default()
        };
    };
    let span = high - low;
    let next = next_starts(notes);
    let name = |pitch: f32| kudelma_core::note_text(pitch);
    PhrasePicture {
        notes: heard()
            .map(|(index, note)| PhraseNote {
                index,
                from: note.start / beats,
                to: ((note.start + note.length) / beats).min(1.0),
                next: next[index].map(|start| start / beats),
                // One pitch stands in the middle.
                y: if span > 0.0 { (note.pitch - low) / span } else { 0.5 },
            })
            .collect(),
        bars,
        beats,
        names: [name(high), if span > 0.0 { name(low) } else { String::new() }],
        semitones: span * SEMITONES,
        empty: String::new(),
    }
}

/// The still part of the face: its notes, and its words in sentences: "Note
/// Cycle. 2 bars, 9 notes. Loops."
pub(crate) fn value(d: &ModuleDescriptor, face: &FaceSpec, node: &Node, tempo: Tempo) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let Some(draw) = draw_of(face) else {
        return FaceValue::default();
    };
    let param = |name: &str| d.param_index(name).map(|index| (&d.params[index], node.params[index]));
    let (Some((length, bars)), Some((_, round))) = (param(draw.length), param(draw.round)) else {
        return FaceValue::default();
    };
    let picture = picture(&draw, node, length.clamp(bars).max(1.0) as u32, tempo);
    let count = match picture.notes.len() {
        0 => "no notes".to_string(),
        1 => "1 note".to_string(),
        count => format!("{count} notes"),
    };
    let mut parts = vec![format!("{}.", d.name), format!("{}, {count}.", length.value_text(bars))];
    if picture.empty == PAST_THE_END {
        parts.push(format!("{PAST_THE_END}."));
    }
    parts.push(if round >= 0.5 { "Loops." } else { "Plays once." }.to_string());
    // The key is the picture itself: it changes when what is drawn or said does.
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    format!("{picture:?}{parts:?}").hash(&mut hasher);
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        picture: FacePicture::Phrase(picture),
        ..FaceValue::default()
    }
}

/// The moving part of the face `still`: where the phrase is, and the notes that
/// sound.
pub(crate) fn live(still: &FaceValue, state: &PhraseState) -> PhraseLive {
    let FacePicture::Phrase(picture) = &still.picture else {
        return PhraseLive::default();
    };
    let sounding = picture.notes.iter().enumerate();
    PhraseLive {
        place: (state.place / picture.beats).min(1.0),
        sounding: sounding
            .filter(|(_, note)| state.sounds(note.index))
            .map(|(place, _)| place)
            .collect(),
    }
}

/// Where the phrase of `still` is, and how many notes sound, as a sentence: "In
/// bar 2, 1 note sounds."
pub(crate) fn live_words(still: &FacePicture, state: &PhraseState) -> String {
    let FacePicture::Phrase(picture) = still else {
        return String::new();
    };
    let bar = (state.place * picture.bars as f32 / picture.beats) as u32 + 1;
    let sounding = picture.notes.iter().filter(|note| state.sounds(note.index)).count();
    match sounding {
        0 => format!("In bar {bar}, silent."),
        1 => format!("In bar {bar}, 1 note sounds."),
        count => format!("In bar {bar}, {count} notes sound."),
    }
}

/// The step of one phrase picture.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct PhraseStep {
    gate: Gate,
    shown: Option<PhraseState>,
    /// True while a held picture is behind the module, so the app asks for one
    /// more frame.
    behind: bool,
}

impl PhraseStep {
    /// What to show at `at`, after a read of `now`. With reduced motion the
    /// picture steps every 250 ms.
    fn take(&mut self, now: PhraseState, reduced: bool, at: Instant) -> PhraseState {
        let boundary = self.gate.open(at, STEP);
        let shown = self.shown.filter(|_| reduced && !boundary).unwrap_or(now);
        self.shown = Some(shown);
        self.behind = shown != now;
        shown
    }
}

/// Every phrase picture's step, by (module, widget).
pub(crate) type PhraseSteps = BTreeMap<(u32, usize), PhraseStep>;

/// Each phrase picture of the patch: its module and widget.
fn faces(controller: &Controller) -> impl Iterator<Item = (ModuleId, usize, PhraseDraw, &'static FaceSpec)> + '_ {
    controller.graph().nodes().filter_map(|(id, node)| {
        let (widget, face) = node.descriptor.face()?;
        Some((id, widget, draw_of(face)?, face))
    })
}

impl crate::App {
    /// True while a phrase picture on screen moves, or a held step is behind.
    pub(crate) fn a_phrase_moves(&self) -> bool {
        let shown = self.session.seen.controls();
        let scope = crate::scene::LiveScope::of(shown.as_deref());
        faces(&self.session.controller).any(|(id, widget, draw, face)| {
            let moves = || {
                let read = face.reads.iter().position(|read| *read == draw.moving);
                read.and_then(|read| self.session.lights.get(&(id.0, widget, read)))
                    .is_some_and(|moving| *moving > 0.0)
            };
            let behind = || {
                self.session
                    .read_out_steps
                    .phrase
                    .get(&(id.0, widget))
                    .is_some_and(|s| s.behind)
            };
            scope.takes(id, &self.session.hierarchy) && (moves() || behind())
        })
    }

    /// Reads every phrase picture's state, and gives what each shows at `now`.
    pub(crate) fn step_phrases(&mut self, now: Instant) -> BTreeMap<(u32, usize), PhraseState> {
        let reduced = self.motion_reduced();
        let controller = &self.session.controller;
        let read: Vec<_> = faces(controller)
            .map(|(id, widget, ..)| ((id.0, widget), state_now(controller, id)))
            .collect();
        let steps = &mut self.session.read_out_steps.phrase;
        steps.retain(|key, _| read.iter().any(|(face, _)| face == key));
        read.into_iter()
            .map(|(key, state)| (key, steps.entry(key).or_default().take(state, reduced, now)))
            .collect()
    }

    /// Moves the phrase pictures on a live frame. The notes stay as the last
    /// refresh left them.
    pub(crate) fn update_phrases(&mut self, now: Instant) {
        for ((module, widget), state) in self.step_phrases(now) {
            let session = &mut self.session;
            crate::scene::move_phrase(
                &mut session.values,
                &session.hierarchy,
                (ModuleId(module), widget),
                &state,
            );
        }
    }
}

#[cfg(test)]
mod tests;
