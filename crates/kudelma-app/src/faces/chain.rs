//! A chain face's picture and words, from its module's read-out
//! (module-faces.md, The chain form; telemetry.md, Module read-outs).
//! Melody Chain draws it.

use kudelma_canvas::{
    ChainArc, ChainDot, ChainPicture, ChainStrip, FacePicture, FaceValue, HandlePlace, HandleStop, STRIP_KEYS,
    strip_place,
};
use kudelma_core::{CHAIN_NOTES, ChainState, Controller, FaceDraw, FaceSpec, MAX_READOUT, ModuleId, Node};

/// The most moves the readout names after the note now; more read "…".
const SHOWN_MOVES: usize = 4;

/// What a chain face says and draws now, read from the module's read-out.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ChainWords {
    /// The picture the canvas draws.
    pub picture: ChainPicture,
    /// The line under the face.
    pub readout: String,
    /// True while it holds a table that is not saved.
    pub unsaved: bool,
}

/// The chain module `id`'s face reads now, or the empty chain when the
/// module has no read-out yet.
pub(crate) fn state_now(controller: &Controller, id: ModuleId, face: &FaceSpec) -> ChainState {
    let FaceDraw::Chain { words, chain, .. } = face.draws else {
        return ChainState::default();
    };
    let mut read = vec![0; words.min(MAX_READOUT)];
    controller.readout(id, &mut read);
    chain(&read)
}

/// A note's name from its cents above middle C, as the app writes a note
/// everywhere, with the cents only when it is more than 5 cents off ("G4",
/// "G4 +12¢").
pub(crate) fn note_name(cents: i32) -> String {
    kudelma_core::near_note_text(cents as f32 / 12_000.0)
}

/// The smallest chance, in thousandths, that the face draws as an arc out
/// of the note now (module-faces.md, The chain form).
const SHOWN_CHANCE: u16 = 20;

/// The picture and words of `state`, for a module running `voices` voices
/// (module-faces.md, The chain form).
pub(crate) fn words(state: &ChainState, voices: u32) -> ChainWords {
    let notes = state.notes.min(CHAIN_NOTES);
    let cents = &state.cents[..notes];
    // Lowest pitch first; the register is, but a tuning need not be.
    let mut order: Vec<usize> = (0..notes).collect();
    order.sort_by_key(|&i| (cents[i], i));
    let mut place = [0usize; CHAIN_NOTES];
    for (at, &i) in order.iter().enumerate() {
        place[i] = at;
    }
    let dots = order
        .iter()
        .map(|&i| ChainDot {
            now: state.now == Some(i),
            heard: state.learning && state.heard == Some(i),
        })
        .collect();
    let mut arcs = Vec::new();
    // The learned moves, as decoration.
    for from in 0..notes {
        let row = &state.counts[from][..notes];
        let total: u32 = row.iter().map(|&c| u32::from(c)).sum();
        for (to, &count) in row.iter().enumerate().filter(|(_, c)| **c > 0) {
            arcs.push(ChainArc {
                from: place[from],
                to: place[to],
                share: f32::from(count) / total as f32,
                bright: false,
            });
        }
    }
    // The next-note choices out of the note now, by their chance.
    if let Some(now) = state.now.filter(|&n| n < notes) {
        let most = state.chances[..notes].iter().copied().max().unwrap_or(0).max(1);
        for (to, &chance) in state.chances[..notes].iter().enumerate() {
            if chance >= SHOWN_CHANCE {
                arcs.push(ChainArc {
                    from: place[now],
                    to: place[to],
                    share: f32::from(chance) / f32::from(most),
                    bright: true,
                });
            }
        }
    }
    let readout = match state.now.filter(|&n| n < notes) {
        _ if state.empty => "No scale notes in this range".to_string(),
        Some(now) => next_words(state, notes, now),
        None => "Waiting for the first step".to_string(),
    };
    let readout = if voices > 1 {
        format!("{readout} · voice 1 of {voices}")
    } else {
        readout
    };
    ChainWords {
        picture: ChainPicture {
            dots,
            arcs,
            now_name: state.now.filter(|&n| n < notes).map(|n| note_name(cents[n])),
            chip: state.learning.then(|| "Learning".to_string()),
            corner: None,
            strip: None,
            empty: state
                .empty
                .then(|| ["No scale notes".to_string(), "in this range".to_string()]),
        },
        readout,
        unsaved: false,
    }
}

/// "D4, next: E4 40%, C4 25%, F4 15%, …": the note now and its largest
/// next-note chances, at most four, then "…".
fn next_words(state: &ChainState, notes: usize, now: usize) -> String {
    let name = note_name(state.cents[now]);
    let mut next: Vec<(usize, u16)> = state.chances[..notes]
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, c)| *c >= SHOWN_CHANCE)
        .collect();
    next.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut parts: Vec<String> = next
        .iter()
        .take(SHOWN_MOVES)
        .map(|&(to, chance)| {
            let share = (f64::from(chance) / 10.0).round();
            format!("{} {share}%", note_name(state.cents[to]))
        })
        .collect();
    if next.len() > SHOWN_MOVES {
        parts.push("…".to_string());
    }
    format!("{name}, next: {}", parts.join(", "))
}

/// The keyboard's first key, C1, in semitones from middle C.
const FIRST_KEY: i32 = -36;

/// The key of a note `semitones` from middle C, counted from C1.
fn key_of(semitones: f32) -> Option<usize> {
    usize::try_from(semitones.round() as i32 - FIRST_KEY).ok()
}

/// What Lowest's handle does beside moving that end.
const MOVES_BOTH: &str = "and the range moves with it";

/// The range of notes a chain picks from, as `node` sets it: its lowest and
/// highest note in semitones from middle C, and its handles' parameters.
fn range(face: &FaceSpec, node: &Node) -> Option<([&'static str; 2], [f32; 2])> {
    let FaceDraw::Chain { range: Some(ends), .. } = face.draws else {
        return None;
    };
    let [lowest, span] = ends.map(|end| node.descriptor.param_index(end).map_or(0.0, |i| node.params[i]));
    Some((ends, [lowest, lowest + span]))
}

/// The handles on the two ends of a range from key `low` to key `high`, and
/// their stops: one on each key. An end past the last key has none, so a
/// drag moves it from the value it has by its knob's throw, with no jump.
fn handles(
    node: &Node,
    [lowest, span]: [&str; 2],
    [low, high]: [usize; 2],
) -> (Vec<HandlePlace>, Vec<Vec<HandleStop>>) {
    let on_keys = |param, first: usize| super::stops(node, param, (first..STRIP_KEYS).map(strip_place));
    let spans = if high < STRIP_KEYS {
        // The least span is one semitone.
        on_keys(span, low + 1)
    } else {
        Vec::new()
    };
    (
        vec![strip_place(low), strip_place(high)],
        vec![on_keys(lowest, 0), spans],
    )
}

/// The value of module `node`'s face: [`value`], with the keyboard, its
/// handles, and the range in words where the face has one.
pub(crate) fn node_value(face: &FaceSpec, node: &Node, state: &ChainState, voices: u32) -> FaceValue {
    let mut words = words(state, voices);
    let name = super::name(node.descriptor, face, &node.params);
    let Some((ends, notes)) = range(face, node) else {
        return value(name, words);
    };
    let keys = notes.map(|note| key_of(note).unwrap_or(0));
    let now = state.now.filter(|&now| now < state.notes).map(|now| state.cents[now]);
    words.picture.strip = Some(ChainStrip {
        range: keys,
        now: now
            .and_then(|cents| key_of(cents as f32 / 100.0))
            .filter(|&key| key < STRIP_KEYS),
    });
    let mut value = value(name, words);
    let [low, high] = notes.map(|note| note_name((note * 100.0).round() as i32));
    value.parts.insert(1, format!("Range {low} to {high}."));
    value.line = value.parts.join(" ");
    (value.handles, value.stops) = handles(node, ends, keys);
    value.handle_meanings = vec![MOVES_BOTH, ""];
    value
}

/// The face's value: its picture, its readout row, and its spoken line in
/// sentences, keyed by what it shows.
pub(crate) fn value(name: String, words: ChainWords) -> FaceValue {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    words.readout.hash(&mut hasher);
    format!("{:?}", words.picture).hash(&mut hasher);
    let mut parts = vec![name, format!("{}.", words.readout)];
    if words.unsaved {
        parts.push("Not saved.".to_string());
    }
    FaceValue {
        line: parts.join(" "),
        key: hasher.finish(),
        parts,
        picture: FacePicture::Chain(words.picture),
        ..FaceValue::default()
    }
}

#[cfg(test)]
mod tests;
