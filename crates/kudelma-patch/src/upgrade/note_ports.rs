//! The note sources lose the ports that did nothing or only passed a value
//! through (`docs/design/p1-modules.md`, rule 8).
//!
//! The words here are those of 0.1.0. None of these modules fills a role, so
//! no slot holds one.

use super::{OldModule, Sent, Step};

/// The Chord Sequencer without Velocity, Level, Pressure, Timbre, and
/// Quietest.
pub(super) const CHORD_SEQUENCER: Step = Step {
    kind: "core.seq.chords@1",
    title: "Chord Sequencer",
    change: |module| {
        without_quietest(module, 8.0);
        let sent = if module.remove_input("velocity") {
            Sent::Anything
        } else {
            Sent::FullVelocity
        };
        if module.remove_output("velocity", sent) {
            module.tell("has no Velocity ports now, so what its Velocity went to may sound different.");
        }
        without_expression(module);
    },
};

/// The Chord Sequencer holds the notes that two chords share, as it always
/// did. A new one strikes them. A value that the file has stays.
pub(super) const CHORD_SEQUENCER_HOLDS: Step = Step {
    kind: "core.seq.chords@1",
    title: "Chord Sequencer",
    change: |module| module.fill("hold_shared", "On"),
};

/// The Arpeggiator without Level, Pressure, Timbre, and Quietest.
pub(super) const ARPEGGIATOR: Step = Step {
    kind: "core.note.arpeggiator@1",
    title: "Arpeggiator",
    change: |module| {
        without_quietest(module, 1.0);
        without_expression(module);
    },
};

/// The Keyboard without Level, Pressure, Timbre, and Quietest.
pub(super) const KEYBOARD: Step = Step {
    kind: "core.control.keyboard@1",
    title: "Keyboard",
    change: |module| {
        without_quietest(module, 1.0);
        without_expression(module);
    },
};

/// Note Hold without Level and Quietest.
pub(super) const HOLD: Step = Step {
    kind: "core.note.hold@1",
    title: "Note Hold",
    change: |module| without_quietest(module, 8.0),
};

/// Strum without Level and Quietest.
pub(super) const STRUM: Step = Step {
    kind: "core.note.strum@1",
    title: "Strum",
    change: |module| without_quietest(module, 8.0),
};

/// Note Repeat without Level and Quietest.
pub(super) const REPEAT: Step = Step {
    kind: "core.note.repeat@1",
    title: "Note Repeat",
    change: |module| without_quietest(module, 8.0),
};

/// Takes out Level and the mode that used it. The file has `voices` when the
/// count is not `default_voices`.
fn without_quietest(module: &mut OldModule<'_>, default_voices: f32) {
    let had_level = module.remove_input("level");
    let was_quietest = module.replace_choice("mode", "Quietest", "Oldest");
    let is_moved = module.is_moved("mode");
    let voices = module.value("voices").and_then(|value| value.number());
    // With one voice, Quietest played as Legato, and so does Oldest.
    let has_many = voices.unwrap_or(default_voices) > 1.0 || module.differs("voices");
    let has_one = !has_many || module.differs("voices");
    if had_level && has_many && (was_quietest || is_moved) {
        module.tell(
            "has no Level input and no Quietest now, so with more notes than voices the oldest stops first. \
             A Voice Assigner after it has both.",
        );
    }
    if is_moved && has_one {
        module.tell("has one choice less in Mode now, so what moves Mode may pick another one.");
    }
}

/// Takes out Pressure and Timbre, which always sent 0.
fn without_expression(module: &mut OldModule<'_>) {
    for (name, label) in [("pressure", "Pressure"), ("timbre", "Timbre")] {
        if module.remove_output(name, Sent::Zero) {
            module.tell(format!(
                "has no {label} output now, so what it went to may sound different."
            ));
        }
    }
}

#[cfg(test)]
mod tests;
