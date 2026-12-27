//! The note range of a number line (module-faces.md, The note range): a band
//! of notes on the whole MIDI range, a handle on each end, and the last note
//! with where it went. Note Split draws it.

use super::LineInputs;
use kudelma_canvas::number_line::BandNames;
use kudelma_canvas::{HandlePlace, HandleStop, LineMark, MarkKind, number_line};
use kudelma_core::signal::pitch::PER_SEMITONE;
use kudelma_core::{ModuleDescriptor, ModuleId, Node, NoteRangeDraw, NoteRoute, Ruler, RulerUnit};
use kudelma_style::SignalRole;

/// The lowest and the highest MIDI note, C-1 and G9, in semitones from
/// middle C.
const NOTES: [i8; 2] = [-60, 67];

/// The axis: every MIDI note.
pub(super) const RULER: Ruler = Ruler {
    range: [NOTES[0] as f32 * PER_SEMITONE, NOTES[1] as f32 * PER_SEMITONE],
    unit: RulerUnit::Pitch,
};

/// The place of a note on the axis, from its semitones from middle C.
pub(super) fn place(semitones: f32) -> f32 {
    super::place(&RULER, semitones * PER_SEMITONE).0
}

/// A C's label: the name of every second one, C0 to C8, and none for the
/// others, since eleven names have no room.
pub(super) fn tick_label(pitch: f32) -> String {
    let octave = (pitch * 10.0).round();
    if octave.rem_euclid(2.0) == 0.0 {
        kudelma_core::note_text(pitch)
    } else {
        String::new()
    }
}

/// The two ends as they are set, in semitones from middle C.
fn ends(draw: &NoteRangeDraw, node: &Node) -> [f32; 2] {
    draw.ends
        .map(|end| node.descriptor.param_index(end).map_or(0.0, |i| node.params[i]))
}

/// The band's two ends on the axis.
pub(super) fn band(draw: NoteRangeDraw, node: &Node) -> [f32; 2] {
    ends(&draw, node).map(place)
}

/// The names of the band's two ends, the lower one first: "C3" and "C5".
/// In one name they are "C3 to D3", or "C3" where both ends are one note.
pub(super) fn names(draw: &NoteRangeDraw, node: &Node) -> BandNames {
    let [a, b] = ends(draw, node).map(|end| end * PER_SEMITONE);
    let ends = [a.min(b), a.max(b)].map(kudelma_core::near_note_text);
    let one = if ends[0] == ends[1] {
        ends[0].clone()
    } else {
        format!("{} to {}", ends[0], ends[1])
    };
    BandNames { ends, one }
}

/// Each handle's stops: one on every whole note, so a drag never leaves an
/// end between two notes.
pub(super) fn stops(draw: &NoteRangeDraw, node: &Node, handles: &[HandlePlace]) -> Vec<Vec<HandleStop>> {
    let at = |handle: &HandlePlace, note: i8| HandlePlace {
        x: place(f32::from(note)),
        ..*handle
    };
    draw.ends
        .iter()
        .zip(handles)
        .map(|(end, handle)| super::super::stops(node, end, (NOTES[0]..=NOTES[1]).map(|note| at(handle, note))))
        .collect()
}

/// The last note and its route, from the display values the face reads.
pub(super) fn inputs_now(
    (id, d): (ModuleId, &ModuleDescriptor),
    draw: &NoteRangeDraw,
    readings: &crate::faces::FaceReadings,
) -> LineInputs {
    let widgets = d.panel.widgets.iter();
    let face = widgets.enumerate().find_map(|(index, w)| Some((index, w.face_spec()?)));
    let read = |name: &str| {
        let (widget, face) = face?;
        let index = face.reads.iter().position(|read| *read == name)?;
        readings.reads.get(&(id.0, widget, index)).copied()
    };
    LineInputs {
        inputs: vec![read(draw.note), read(draw.route)],
        ..LineInputs::default()
    }
}

/// The last note's pitch and where it went; `None` before the first.
fn last(now: &LineInputs) -> Option<(f32, NoteRoute)> {
    let read = |i: usize| now.inputs.get(i).copied().flatten().filter(|v| v.is_finite());
    let route = NoteRoute::from_display(read(1)?);
    (route != NoteRoute::None).then_some((read(0)?, route))
}

/// The last note's dot: filled where it passed, and hollow where it went to
/// Rest, so the two differ by form.
pub(super) fn mark(now: &LineInputs) -> Option<LineMark> {
    let (pitch, route) = last(now)?;
    let (at, past) = number_line::place(pitch, RULER.range);
    let passed = route == NoteRoute::Gate;
    Some(LineMark {
        ruler: 0,
        kind: MarkKind::Dot,
        at,
        past,
        role: SignalRole::Pitch,
        second: !passed,
        main: passed,
    })
}

/// Why a note went to Rest, or `None` for one that passed.
fn reason(route: NoteRoute) -> Option<&'static str> {
    match route {
        NoteRoute::None | NoteRoute::Gate => None,
        NoteRoute::TooLow => Some("too low"),
        NoteRoute::TooHigh => Some("too high"),
        NoteRoute::TooSoft => Some("too soft"),
        NoteRoute::TooLoud => Some("too loud"),
    }
}

/// The words under the line: "E4 to Gate", or "E4 to Rest: too soft".
pub(super) fn words(now: &LineInputs) -> String {
    match last(now) {
        None => "No note yet".to_string(),
        Some((pitch, route)) => {
            let note = kudelma_core::near_note_text(pitch);
            match reason(route) {
                None => format!("{note} to Gate"),
                Some(why) => format!("{note} to Rest: {why}"),
            }
        }
    }
}

/// The same words as a sentence for a screen reader.
pub(super) fn said(now: &LineInputs) -> String {
    format!("{}.", words(now).replace(": ", ", "))
}

/// The range as a sentence: "Notes C3 to C5." Ends the wrong way round are
/// said from the lower one, as the module reads them.
pub(super) fn settings(draw: &NoteRangeDraw, node: &Node) -> String {
    let [a, b] = ends(draw, node).map(|end| end * PER_SEMITONE);
    let name = kudelma_core::near_note_text;
    format!("Notes {} to {}.", name(a.min(b)), name(a.max(b)))
}
