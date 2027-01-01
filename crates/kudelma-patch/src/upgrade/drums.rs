//! Split the former Instrument list into named skins.

use super::OldModule;
use kudelma_core::SavedValue;

/// Names and numeric positions as saved by Drum version 1.
const DRUMS: [(&str, &str); 7] = [
    ("Timpani", "timpani"),
    ("Tom", "tom"),
    ("Bass drum", "bass-drum"),
    ("Snare drum", "snare"),
    ("Frame drum", "frame-drum"),
    ("Hand drum", "hand-drum"),
    ("Kick drum", "kick"),
];

/// A fixed voice can carry the old physical controls but cannot switch skins.
pub(super) fn change(module: &mut OldModule<'_>) {
    let choice = match module.value("instrument") {
        Some(SavedValue::Choice(name)) => DRUMS.iter().position(|&(old, _)| old == name),
        Some(SavedValue::Number(n)) => Some((n.round() as usize).min(DRUMS.len() - 1)),
        None => Some(1),
    };
    let Some((name, id)) = choice.map(|j| DRUMS[j]) else {
        module.tell("has an unknown Instrument. Its original settings were kept.");
        return;
    };
    if module.differs("instrument") || module.is_moved("instrument") {
        module.tell("can no longer switch instruments. Use a separate module for each sound.");
    }
    module.remove("instrument", "Instrument");
    module.rename("pitch_drop", "sweep");
    if id == "snare" {
        module.rename("snares", "noise");
        module.rename("snare_tension", "tension");
    } else {
        module.remove("snares", "Snares");
        module.remove("snare_tension", "Snare tension");
    }
    module.tell(format!(
        "now plays {name} with a stereo output, a new noise pattern and an envelope. Check its level and decay."
    ));
    module.replace_kind(&format!("core.acoustic.{id}@1"));
}
