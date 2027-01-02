//! Patches with the Voices setting that the note sources had, read as a file is.

use crate::{LoadWarning, Patch};
use kudelma_core::{EngineConfig, SavedValue, create_engine};

/// A patch that has had each step before the first one here.
fn read(fields: &str) -> Patch {
    let patch = Patch::from_ron(&format!("Patch(version: 1, upgrades: 11, {fields})")).expect("it reads");
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
    let warnings = patch.load_into(&mut parts.controller).expect("it loads");
    for warning in warnings {
        let known = matches!(
            warning,
            LoadWarning::Upgraded { .. } | LoadWarning::TransportAdded { .. }
        );
        assert!(known, "{warning:?}");
    }
    patch
}

/// What the player hears of an updated patch.
fn notes(patch: &Patch) -> Vec<String> {
    let notes = patch.upgraded.as_ref().expect("it was updated");
    notes.iter().map(ToString::to_string).collect()
}

/// The Mode of the first module of `patch`.
fn mode(patch: &Patch) -> Option<SavedValue> {
    assert!(!patch.modules[0].params.contains_key("voices"));
    patch.modules[0].params.get("mode").cloned()
}

/// The Mode that `count` voices and `mode` played as, by the allocator of the
/// old form: with one voice, Oldest and Quietest play as Legato, and with more,
/// Legato and Retrigger play as Oldest.
fn played(count: u32, mode: &str) -> &'static str {
    match (count, mode) {
        (1, "Retrigger") => "Retrigger",
        (1, _) => "Legato",
        (_, "Quietest") => "Quietest",
        _ => "Poly",
    }
}

/// Every source, with the count and the mode that it had when the file says
/// nothing, and whether its list had Quietest.
const SOURCES: [(&str, u32, &str, bool); 10] = [
    ("core.io.midi-note@1", 1, "Legato", true),
    ("core.control.keyboard@1", 1, "Legato", false),
    ("core.note.arpeggiator@1", 1, "Legato", false),
    ("core.voice.assign@1", 1, "Legato", true),
    ("core.seq.chords@1", 8, "Oldest", false),
    ("core.seq.note-cycle@1", 8, "Oldest", false),
    ("core.seq.phrases@1", 8, "Oldest", false),
    ("core.note.hold@1", 8, "Oldest", false),
    ("core.note.repeat@1", 8, "Oldest", false),
    ("core.note.strum@1", 8, "Oldest", false),
];

/// Each source gets the Mode that it played, for every count and mode that a
/// file can have, and for none. Only a count above eight is told.
#[test]
fn a_source_keeps_the_mode_that_it_played() {
    for (kind, default_count, default_mode, has_quietest) in SOURCES {
        for count in [None, Some(1), Some(2), Some(8), Some(16)] {
            for name in [
                None,
                Some("Oldest"),
                Some("Quietest"),
                Some("Legato"),
                Some("Retrigger"),
            ] {
                if name == Some("Quietest") && !has_quietest {
                    continue;
                }
                let params = [
                    count.map(|count| format!("\"voices\": {count}.0")),
                    name.map(|name| format!("\"mode\": \"{name}\"")),
                ];
                let params = params.into_iter().flatten().collect::<Vec<_>>().join(", ");
                let patch = read(&format!("modules: [(id: 1, kind: \"{kind}\", params: {{{params}}})]"));
                let wanted = played(count.unwrap_or(default_count), name.unwrap_or(default_mode));
                let now = mode(&patch).unwrap_or_else(|| SavedValue::from("Poly"));
                assert_eq!(now, SavedValue::from(wanted), "{kind} {params}");
                let told = patch.upgraded.unwrap_or_default().len();
                assert_eq!(told, usize::from(count == Some(16)), "{kind} {params}");
            }
        }
    }
}

/// A file made by hand may give the choice as its number. The number is that of
/// the old list.
#[test]
fn a_mode_given_as_a_number_is_read_from_the_old_list() {
    let patch = read("modules: [(id: 1, kind: \"core.io.midi-note@1\", params: {\"voices\": 4.0, \"mode\": 1.0})]");
    assert_eq!(mode(&patch), Some(SavedValue::from("Quietest")));
    let patch = read("modules: [(id: 1, kind: \"core.note.strum@1\", params: {\"voices\": 1.0, \"mode\": 2.0})]");
    assert_eq!(mode(&patch), Some(SavedValue::from("Retrigger")));
}

/// Mode changes the graph now, so an assignment to it goes, and the player is
/// told. So is one who showed Voices on a sub-patch.
#[test]
fn what_moved_mode_goes_and_is_told() {
    let patch = read(
        "modules: [(id: 1, kind: \"core.io.midi-note@1\"), (id: 2, kind: \"core.mod.lfo@1\")], \
         modulation: [(source: (2, \"out\"), target: (1, \"mode\"), depth: 0.5)]",
    );
    assert!(patch.modulation.is_empty());
    assert_eq!(
        notes(&patch),
        ["MIDI Note has a Mode that nothing can move now, so what moved it was left out."]
    );
}

/// A count that a sub-patch shows plays from outside, and two copies with
/// different counts cannot both keep theirs.
#[test]
fn a_count_on_a_sub_patch_is_the_one_that_plays() {
    let file = |second: &str| {
        format!(
            "modules: [(id: 1, kind: \"core.struct.subpatch@1\", subpatch: Some(\"lead\"), params: {{\"count\": 1.0}}){second}], \
             subpatches: {{\"lead\": (metadata: (name: \"Lead\"), \
             modules: [(id: 1, kind: \"core.voice.assign@1\", params: {{\"voices\": 4.0, \"mode\": \"Retrigger\"}})], \
             exposed: [(name: \"count\", module: 1, param: \"voices\")])}}"
        )
    };
    let shown = "Voice Assigner in \"Lead\" has no Voices setting now, so what moved it or showed it was left out.";
    let patch = read(&file(""));
    let inside = &patch.subpatches["lead"].modules[0].params;
    assert_eq!(inside.get("mode"), Some(&SavedValue::from("Retrigger")));
    assert_eq!(notes(&patch), [shown]);
    // A file made by hand can use one definition twice. It is read, and not loaded.
    let second = ", (id: 2, kind: \"core.struct.subpatch@1\", subpatch: Some(\"lead\"), params: {\"count\": 6.0})";
    let patch = Patch::from_ron(&format!("Patch(version: 1, upgrades: 11, {})", file(second))).expect("it reads");
    let copies =
        "Voice Assigner in \"Lead\" has no Voices setting now, so each copy of it plays as many notes as the others.";
    assert_eq!(notes(&patch), [shown, copies]);
}
