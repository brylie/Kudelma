//! A phrase picture's notes and words, from its module's clip and its read-out
//! (module-faces.md, The phrase picture; telemetry.md, Module read-outs). The
//! Note Cycle and the Phrase Sequencer draw it.

use crate::motion::{Gate, STEP};
use kudelma_canvas::{FacePicture, FaceValue, PhraseLive, PhraseNote, PhrasePicture};
use kudelma_core::{
    Controller, FaceDraw, FaceSpec, ModuleDescriptor, ModuleId, Node, Note, Notes, PhraseDraw, PhraseNext, PhraseOrder,
    PhraseState, PhraseWait, SlotData, Tempo,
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
pub(crate) fn draw_of(face: &FaceSpec) -> Option<PhraseDraw> {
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

/// How many phrases `node` has, as it is set.
pub(crate) fn count(draw: &PhraseDraw, node: &Node) -> usize {
    let most = draw.phrases.len();
    let PhraseOrder::Turns { count, .. } = draw.order else {
        return most;
    };
    let set = node.descriptor.param_index(count).map(|index| node.params[index]);
    (set.unwrap_or(1.0).round() as usize).clamp(1, most)
}

/// The data slot of phrase `at`, by its place.
pub(crate) fn slot(draw: &PhraseDraw, node: &Node, at: usize) -> Option<usize> {
    let clip = draw.phrases.get(at)?.clip;
    node.descriptor.data.iter().position(|slot| slot.name == clip)
}

/// The notes of phrase `at` of `node`: the slot's own first phrase while nothing
/// was stored in it.
pub(crate) fn clip(draw: &PhraseDraw, node: &Node, at: usize) -> Option<Arc<Notes>> {
    let slot = slot(draw, node, at)?;
    let played = match node.data(slot)? {
        SlotData::Empty => SlotData::played_default(&node.descriptor.data[slot]),
        stored => stored.clone(),
    };
    match played {
        SlotData::Notes(notes) => Some(notes),
        _ => None,
    }
}

/// The parameter that is the length of phrase `at`, by its place.
pub(crate) fn length_index(draw: &PhraseDraw, node: &Node, at: usize) -> Option<usize> {
    node.descriptor.param_index(draw.phrases.get(at)?.length)
}

/// The parameter that counts the phrases of `node`, and the one that takes a press,
/// by their places, where phrases take turns.
pub(crate) fn turns(node: &Node) -> Option<(usize, usize)> {
    let (_, count, by_hand) = node.descriptor.phrases()?;
    Some((
        node.descriptor.param_index(count)?,
        node.descriptor.param_index(by_hand)?,
    ))
}

/// The length of phrase `at` of `node`, in bars.
pub(crate) fn bars(draw: &PhraseDraw, node: &Node, at: usize) -> Option<u32> {
    let length = length_index(draw, node, at)?;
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

/// The notes of phrase `at` of `node` that can sound, over `bars` bars at
/// `tempo`, fitted to the pitches they have.
fn picture(draw: &PhraseDraw, (node, at): (&Node, usize), bars: u32, tempo: Tempo) -> PhrasePicture {
    let beats = (f64::from(bars) * tempo.quarters_per_bar) as f32;
    let clip = clip(draw, node, at);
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

/// What the tile says of the phrase that comes next: "B in 2 bars", or "B next"
/// while nothing says when.
pub(crate) fn next_words(next: PhraseNext) -> String {
    let letter = kudelma_canvas::phrase_letter(usize::from(next.phrase));
    match wait_words(next.wait) {
        Some(wait) => format!("{letter} in {wait}"),
        None => format!("{letter} next"),
    }
}

/// How long a phrase waits, as "2 bars" or "1 beat".
fn wait_words(wait: PhraseWait) -> Option<String> {
    let of = |count: u16, unit: &str| format!("{count} {unit}{}", if count == 1 { "" } else { "s" });
    match wait {
        PhraseWait::Unknown => None,
        PhraseWait::Bars(bars) => Some(of(bars, "bar")),
        PhraseWait::Beats(beats) => Some(of(beats, "beat")),
    }
}

/// The still part of the face at `state`: the notes of the phrase that plays, and
/// its words in sentences: "Note Cycle. 2 bars, 9 notes. Loops.", or "Phrase
/// Sequencer. Phrase A of 3, 2 bars, 9 notes. B next, in 2 bars."
pub(crate) fn value(
    d: &ModuleDescriptor,
    face: &FaceSpec,
    node: &Node,
    tempo: Tempo,
    state: &PhraseState,
) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let Some(draw) = draw_of(face) else {
        return FaceValue::default();
    };
    let at = usize::from(state.phrase).min(draw.phrases.len() - 1);
    let Some(bars) = bars(&draw, node, at) else {
        return FaceValue::default();
    };
    let picture = picture(&draw, (node, at), bars, tempo);
    let count = match picture.notes.len() {
        0 => "no notes".to_string(),
        1 => "1 note".to_string(),
        count => format!("{count} notes"),
    };
    let length = format!("{bars} bar{}", if bars == 1 { "" } else { "s" });
    let which = match draw.order {
        PhraseOrder::Round(_) => String::new(),
        PhraseOrder::Turns { .. } => format!(
            "Phrase {} of {}, ",
            kudelma_canvas::phrase_letter(at),
            self::count(&draw, node)
        ),
    };
    let mut parts = vec![format!("{}.", d.name), format!("{which}{length}, {count}.")];
    if picture.empty == PAST_THE_END {
        parts.push(format!("{PAST_THE_END}."));
    }
    match draw.order {
        PhraseOrder::Round(round) => {
            let round = d.param_index(round).is_some_and(|index| node.params[index] >= 0.5);
            parts.push(if round { "Loops." } else { "Plays once." }.to_string());
        }
        PhraseOrder::Turns { .. } => {
            parts.extend(state.next.map(|next| {
                let wait = wait_words(next.wait).map_or_else(String::new, |wait| format!(", in {wait}"));
                format!(
                    "{} next{wait}.",
                    kudelma_canvas::phrase_letter(usize::from(next.phrase))
                )
            }));
        }
    }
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
    /// A hand pressed a letter, so the mark it makes is said, once.
    pub(crate) asked: bool,
    /// Which phrase the last fill of the face drew, and what came next.
    drawn: Option<(u8, Option<PhraseNext>)>,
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

impl PhraseStep {
    /// What the picture shows, once it was read.
    pub(crate) fn shown(&self) -> Option<PhraseState> {
        self.shown
    }

    /// What to say of the phrase that a hand marked, once. A press that `turned` the
    /// picture and left no mark has nothing to say: it changed the phrase at once, or
    /// took the mark away.
    fn asked_for(&mut self, state: &PhraseState, turned: bool) -> Option<String> {
        self.asked &= state.next.is_some() || !turned;
        let next = state.next.filter(|_| self.asked)?;
        self.asked = false;
        Some(next_words(next))
    }

    /// True when `state` shows another phrase than the last fill drew, or another
    /// one next, so the still part has to be made again.
    fn turned(&mut self, state: &PhraseState) -> bool {
        let now = Some((state.phrase, state.next));
        std::mem::replace(&mut self.drawn, now) != now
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
            // A mark made while nothing moves is a change of its own.
            let behind = || {
                let step = self.session.read_out_steps.phrase.get(&(id.0, widget));
                step.is_some_and(|step| {
                    step.behind
                        || step
                            .shown
                            .is_some_and(|shown| shown != state_now(&self.session.controller, id))
                })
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
    /// refresh left them, until another phrase plays.
    pub(crate) fn update_phrases(&mut self, now: Instant) {
        let (mut changed, mut said) = (false, Vec::new());
        for ((module, widget), state) in self.step_phrases(now) {
            let session = &mut self.session;
            let step = session.read_out_steps.phrase.entry((module, widget)).or_default();
            let turned = step.turned(&state);
            changed |= turned;
            said.extend(step.asked_for(&state, turned));
            let node = session.controller.graph().node(ModuleId(module));
            if let Some((node, face)) = node
                .filter(|_| turned)
                .and_then(|node| Some((node, node.descriptor.face()?.1)))
            {
                let tempo = crate::scene::tempo_now(&session.controller);
                crate::scene::fill_phrase(
                    &mut session.values,
                    (&session.hierarchy, tempo),
                    (ModuleId(module), node, widget, face),
                    &state,
                );
                continue;
            }
            crate::scene::move_phrase(
                &mut session.values,
                &session.hierarchy,
                (ModuleId(module), widget),
                &state,
            );
        }
        if changed {
            self.fill_letters();
        }
        for words in said {
            self.alerts.announce(words);
        }
    }
}

/// The line of `face` on module `id` with its live words, as they are now.
pub(crate) fn line_now(controller: &Controller, id: ModuleId, face: &FaceSpec, tempo: Tempo) -> Option<String> {
    let node = controller.graph().node(id)?;
    let state = state_now(controller, id);
    let now = value(node.descriptor, face, node, tempo, &state);
    Some(format!("{} {}", now.line, live_words(&now.picture, &state)))
}

#[cfg(test)]
mod tests;
