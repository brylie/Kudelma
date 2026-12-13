//! A chain face's picture and words, from its module's read-out
//! (module-faces.md, The chain form; telemetry.md, Module read-outs).
//! Markov draws it.

use loom_canvas::{ChainArc, ChainDot, ChainPicture, FacePicture, FaceValue};
use loom_core::{CHAIN_NOTES, ChainState, Controller, FaceDraw, FaceSpec, MAX_READOUT, ModuleId};

/// The most moves the readout names after the note now; more read "…".
const SHOWN_MOVES: usize = 4;

/// A note's cents are shown only when it is further than this from the
/// nearest semitone (module-faces.md, The chain form, Note names).
const CENTS_SHOWN: i32 = 5;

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
    let FaceDraw::Chain { words, chain } = face.draws else {
        return ChainState::default();
    };
    let mut read = vec![0; words.min(MAX_READOUT)];
    controller.readout(id, &mut read);
    chain(&read)
}

/// A note's name from its cents above middle C: its nearest semitone, with
/// the cents only when it is more than 5 cents off ("G4", "G4 +12¢").
pub(crate) fn note_name(cents: i32) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let semitones = 60 + cents.div_euclid(100) + i32::from(cents.rem_euclid(100) >= 50);
    let off = cents - (semitones - 60) * 100;
    let name = NAMES[semitones.rem_euclid(12) as usize];
    let octave = semitones.div_euclid(12) - 1;
    if off.abs() > CENTS_SHOWN {
        format!("{name}{octave} {off:+}¢")
    } else {
        format!("{name}{octave}")
    }
}

/// "1 note", "3 notes".
fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// The picture and words of `state`, for a module running `voices` voices
/// (module-faces.md, The chain form).
pub(crate) fn words(state: &ChainState, voices: u32) -> ChainWords {
    let notes = state.notes.min(CHAIN_NOTES);
    let cents = &state.cents[..notes];
    // Lowest pitch first, by each note's place in the order learned.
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
    let mut moves = 0usize;
    for from in 0..notes {
        let row = &state.counts[from][..notes];
        let total: u32 = row.iter().map(|&c| u32::from(c)).sum();
        moves += total as usize;
        for (to, &count) in row.iter().enumerate().filter(|(_, c)| **c > 0) {
            arcs.push(ChainArc {
                from: place[from],
                to: place[to],
                share: f32::from(count) / total as f32,
                bright: state.now == Some(from),
            });
        }
    }
    let tally = format!(
        "{}, {}",
        counted(notes, "note", "notes"),
        counted(moves, "move", "moves")
    );
    let readout = if notes == 0 {
        match state.cleared {
            Some(n) => format!("Cleared {}", counted(n, "note", "notes")),
            None => "Nothing learned yet".to_string(),
        }
    } else if let Some(refused) = state.refused {
        format!("{} not learned: full", note_name(refused))
    } else if state.learning && state.take_started {
        format!("Take {} started · {tally}", state.take)
    } else if let Some(heard) = state.heard.filter(|_| state.learning) {
        format!("Heard {} · {tally}", note_name(cents[heard]))
    } else if let Some(now) = state.now {
        next_words(state, notes, now)
    } else {
        tally
    };
    let readout = if voices > 1 {
        format!("{readout} · voice 1 of {voices}")
    } else {
        readout
    };
    let full = notes >= CHAIN_NOTES;
    let corner = if state.learning {
        Some(format!("Take {}", state.take.max(1)))
    } else if full {
        Some(format!("{notes} of {CHAIN_NOTES}, not saved"))
    } else if notes > 0 {
        Some("not saved".to_string())
    } else {
        None
    };
    ChainWords {
        picture: ChainPicture {
            dots,
            arcs,
            now_name: state.now.filter(|&n| n < notes).map(|n| note_name(cents[n])),
            chip: state.learning.then(|| "Learning".to_string()),
            corner,
            empty: (notes == 0).then(|| {
                [
                    "Turn on Learn, then play".to_string(),
                    "into Pitch and Played".to_string(),
                ]
            }),
        },
        readout,
        unsaved: notes > 0,
    }
}

/// "D4 → E4 50%, G4 25%, C4 25%": the note now and the shares of its
/// moves out, largest first, at most four, then "…".
fn next_words(state: &ChainState, notes: usize, now: usize) -> String {
    let name = note_name(state.cents[now]);
    let row = &state.counts[now][..notes];
    let total: u32 = row.iter().map(|&c| u32::from(c)).sum();
    if total == 0 {
        return format!("{name}, no move out: it repeats");
    }
    let mut next: Vec<(usize, u16)> = row.iter().copied().enumerate().filter(|(_, c)| *c > 0).collect();
    next.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut parts: Vec<String> = next
        .iter()
        .take(SHOWN_MOVES)
        .map(|&(to, count)| {
            let share = (f64::from(count) * 100.0 / f64::from(total)).round();
            format!("{} {share}%", note_name(state.cents[to]))
        })
        .collect();
    if next.len() > SHOWN_MOVES {
        parts.push("…".to_string());
    }
    format!("{name} → {}", parts.join(", "))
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
        readouts: vec![(String::new(), words.readout)],
        key: hasher.finish(),
        parts,
        picture: FacePicture::Chain(words.picture),
        ..FaceValue::default()
    }
}

#[cfg(test)]
mod tests;
