//! The note sources lose Voices, and Mode says alone how notes meet
//! (`docs/design/polyphony.md`, rules 12 and 20).
//!
//! The words and the defaults here are those of 0.2.0. None of these modules
//! fills a role, so no slot holds one.

use super::{OldModule, Step};
use kudelma_core::SavedValue;

/// The steps, in the order that patches count them.
pub(super) const STEPS: [Step; 10] = [
    Step {
        kind: "core.io.midi-note@1",
        title: "MIDI Note",
        change: |module| from_four(module, 1.0),
    },
    Step {
        kind: "core.control.keyboard@1",
        title: "Keyboard",
        change: |module| from_three(module, 1.0),
    },
    Step {
        kind: "core.note.arpeggiator@1",
        title: "Arpeggiator",
        change: |module| from_three(module, 1.0),
    },
    Step {
        kind: "core.voice.assign@1",
        title: "Voice Assigner",
        change: |module| from_four(module, 1.0),
    },
    Step {
        kind: "core.seq.chords@1",
        title: "Chord Sequencer",
        change: |module| from_three(module, 8.0),
    },
    Step {
        kind: "core.seq.note-cycle@1",
        title: "Note Cycle",
        change: |module| from_three(module, 8.0),
    },
    Step {
        kind: "core.seq.phrases@1",
        title: "Phrase Sequencer",
        change: |module| from_three(module, 8.0),
    },
    Step {
        kind: "core.note.hold@1",
        title: "Note Hold",
        change: |module| from_three(module, 8.0),
    },
    Step {
        kind: "core.note.repeat@1",
        title: "Note Repeat",
        change: |module| from_three(module, 8.0),
    },
    Step {
        kind: "core.note.strum@1",
        title: "Strum",
        change: |module| from_three(module, 8.0),
    },
];

/// The choices of Mode on a source with a Level input, in order.
const FOUR: [&str; 4] = ["Oldest", "Quietest", "Legato", "Retrigger"];

/// The choices of Mode on a source with none.
const THREE: [&str; 3] = ["Oldest", "Legato", "Retrigger"];

/// The notes that a source has room for now.
const ROOM: f32 = 8.0;

/// A source with Quietest, and `voices` when the file has no count.
fn from_four(module: &mut OldModule<'_>, voices: f32) {
    change(module, &FOUR, voices);
}

/// A source without Quietest, and `voices` when the file has no count.
fn from_three(module: &mut OldModule<'_>, voices: f32) {
    change(module, &THREE, voices);
}

/// Takes the count out, and gives Mode the choice that played. With several
/// voices each choice but Quietest played as Oldest, which is Poly now. With
/// one, each but Retrigger played as Legato. A file with no Mode gets one only
/// where it played one note at a time, as a new module starts at Poly.
fn change(module: &mut OldModule<'_>, choices: &[&str], default_voices: f32) {
    let voices = module.value("voices").and_then(|value| value.number());
    let voices = voices.unwrap_or(default_voices).round();
    let differs = module.differs("voices");
    let is_many = voices > 1.0;
    module.change_values("mode", |value| {
        let old = match value {
            SavedValue::Choice(name) => name.as_str(),
            SavedValue::Number(index) => choices.get(index.round() as usize).copied().unwrap_or_default(),
        };
        *value = SavedValue::from(match (is_many, old) {
            (true, "Quietest") => "Quietest",
            (true, _) => "Poly",
            (false, "Retrigger") => "Retrigger",
            (false, _) => "Legato",
        });
    });
    if !is_many {
        module.fill("mode", "Legato");
    }
    module.remove("voices", "Voices");
    if module.hold_still("mode") {
        module.tell("has a Mode that nothing can move now, so what moved it was left out.");
    }
    if differs {
        module.tell("has no Voices setting now, so each copy of it plays as many notes as the others.");
    } else if voices > ROOM {
        module.tell("has room for fewer notes now, so with many at once the oldest stops sooner.");
    }
}

#[cfg(test)]
mod tests;
