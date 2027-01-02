//! Patches of 0.1.0 with the ports and the mode that the note sources had,
//! read and loaded as a file is.

use crate::Patch;
use kudelma_core::{EngineConfig, create_engine};

/// Id 1 in the patches here.
const CHORDS: &str = "core.seq.chords@1";
const ARPEGGIATOR: &str = "core.note.arpeggiator@1";

/// What the player hears of a patch with `fields`, once it has loaded into a
/// real engine.
fn notes(fields: &str) -> Vec<String> {
    let patch = Patch::from_ron(&format!("Patch(version: 1, {fields})")).expect("it reads");
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
    patch.load_into(&mut parts.controller).expect("it loads");
    let again = Patch::from_ron(&patch.to_ron().unwrap()).unwrap();
    assert_eq!(again.upgraded, None, "a saved patch is not updated again");
    let notes = patch.upgraded.expect("it was updated");
    notes.iter().map(ToString::to_string).collect()
}

/// [`notes`] of a `kind` with `params` as module 1, an Envelope as 2, a Voice
/// Assigner as 3, and an Amplifier as 4, with `cables` in short: `1.velocity>3.velocity`.
fn cabled(kind: &str, params: &str, cables: &[&str]) -> Vec<String> {
    let port = |text: &str| {
        let (id, name) = text.split_once('.').expect("id.port");
        format!("({id}, \"{name}\")")
    };
    let cables: Vec<String> = cables
        .iter()
        .map(|cable| {
            let (from, to) = cable.split_once('>').expect("from>to");
            format!("(from: {}, to: {})", port(from), port(to))
        })
        .collect();
    notes(&format!(
        "modules: [(id: 1, kind: \"{kind}\", params: {{{params}}}), (id: 2, kind: \"core.mod.envelope@1\"), \
         (id: 3, kind: \"core.voice.assign@1\"), (id: 4, kind: \"core.level.amplifier@1\")], cables: [{}]",
        cables.join(", ")
    ))
}

const NO_NOTES: [&str; 0] = [];
const VELOCITY: &str = "Chord Sequencer has no Velocity ports now, so what its Velocity went to may sound different.";

/// Every cable of a removed port goes, so the patch opens. The player hears
/// nothing when all plays as before: with nothing in Velocity it sent 1,
/// which a free `velocity` input reads too, and Pressure and Timbre sent 0.
#[test]
fn a_cable_that_changes_nothing_goes_without_a_word() {
    let of_both = ["2.out>1.level", "1.pressure>3.pressure", "1.timbre>3.timbre"];
    for kind in [CHORDS, ARPEGGIATOR] {
        assert_eq!(cabled(kind, "", &of_both), NO_NOTES, "{kind}");
    }
    assert_eq!(cabled(CHORDS, "", &["1.velocity>3.velocity"]), NO_NOTES);
    let unused = ["2.out>1.velocity"];
    assert_eq!(cabled(CHORDS, "", &unused), NO_NOTES, "it went nowhere");
}

/// The player is told when a velocity was in use: one that came from
/// somewhere, or one that went to another kind of input.
#[test]
fn a_velocity_in_use_is_told() {
    assert_eq!(
        cabled(CHORDS, "", &["2.out>1.velocity", "1.velocity>3.velocity"]),
        [VELOCITY]
    );
    assert_eq!(cabled(CHORDS, "", &["1.velocity>4.level"]), [VELOCITY]);
    assert_eq!(
        cabled(CHORDS, "", &["1.velocity>3.velocity", "2.out>3.velocity"]),
        [VELOCITY],
        "the sum of two cables loses 1"
    );
}

/// A Chord Sequencer of 0.1.0 holds the notes that two chords share, as it
/// did, and the player is not told, as nothing sounds different.
#[test]
fn an_older_chord_sequencer_holds_shared_notes() {
    let patch = Patch::from_ron(&format!(
        "Patch(version: 1, upgrades: 7, modules: [(id: 1, kind: \"{CHORDS}\")])"
    ))
    .unwrap();
    assert_eq!(patch.modules[0].params["hold_shared"], "On".into());
    assert_eq!(cabled(CHORDS, "", &[]), NO_NOTES);
}

/// A file with no count of steps can still be written by hand in the new
/// form, as the patches of the library are: its own Off stays.
#[test]
fn a_written_hold_shared_stays() {
    let patch = Patch::from_ron(&format!(
        "Patch(version: 1, modules: [(id: 1, kind: \"{CHORDS}\", params: {{\"hold_shared\": \"Off\"}})])"
    ))
    .unwrap();
    assert_eq!(patch.modules[0].params["hold_shared"], "Off".into());
}

/// The Arpeggiator keeps Velocity, with its cables.
#[test]
fn the_arpeggiator_keeps_its_velocity() {
    let text = format!(
        "Patch(version: 1, modules: [(id: 1, kind: \"{ARPEGGIATOR}\"), (id: 3, kind: \"core.voice.assign@1\")], \
         cables: [(from: (1, \"velocity\"), to: (3, \"velocity\"))])"
    );
    let patch = Patch::from_ron(&text).unwrap();
    assert_eq!((patch.cables.len(), patch.upgraded), (1, Some(Vec::new())));
}

/// Pressure sent 0, and an input that reads something else on its own then
/// plays that.
#[test]
fn a_pressure_that_held_an_input_down_is_told() {
    assert_eq!(
        cabled(ARPEGGIATOR, "", &["1.pressure>4.level"]),
        ["Arpeggiator has no Pressure output now, so what it went to may sound different."]
    );
    let with_another = ["1.pressure>4.level", "2.out>4.level"];
    assert_eq!(cabled(ARPEGGIATOR, "", &with_another), NO_NOTES, "0 adds nothing");
}

/// Quietest becomes Oldest, which a later step calls Poly. It is told only where it played: with a Level
/// cable, and more than one voice.
#[test]
fn quietest_goes() {
    let quietest = "\"mode\": \"Quietest\"";
    let patch = Patch::from_ron(&format!(
        "Patch(version: 1, modules: [(id: 1, kind: \"{CHORDS}\", params: {{{quietest}}})])"
    ))
    .unwrap();
    assert_eq!(patch.modules[0].params["mode"], "Poly".into());

    let level = ["2.out>1.level"];
    let told = cabled(CHORDS, quietest, &level);
    assert_eq!(
        told,
        [
            "Chord Sequencer has no Level input and no Quietest now, so with more notes than voices the oldest \
             stops first. A Voice Assigner after it has both."
        ]
    );
    assert_eq!(cabled(CHORDS, quietest, &[]), NO_NOTES, "it played as Oldest");
    assert_eq!(cabled(CHORDS, "", &level), NO_NOTES, "Oldest reads no level");
    assert_eq!(cabled(ARPEGGIATOR, quietest, &level), NO_NOTES, "one voice");
    let many = format!("{quietest}, \"voices\": 4");
    assert_eq!(cabled(ARPEGGIATOR, &many, &level).len(), 1);
}

/// The Keyboard, Note Hold, Strum, and Note Repeat lose Level and Quietest in
/// the same way. The last three keep Pressure and Timbre, with their cables.
#[test]
fn the_other_sources_lose_level_and_quietest() {
    let level = ["2.out>1.level"];
    for (kind, title, voices) in [
        ("core.control.keyboard@1", "Keyboard", "\"voices\": 4, "),
        ("core.note.hold@1", "Note Hold", ""),
        ("core.note.strum@1", "Strum", ""),
        ("core.note.repeat@1", "Note Repeat", ""),
    ] {
        let quietest = format!("{voices}\"mode\": \"Quietest\"");
        let told = cabled(kind, &quietest, &level);
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(told[0].starts_with(&format!("{title} has no Level input")), "{told:?}");
        assert_eq!(cabled(kind, &quietest, &[]), NO_NOTES, "{title}");
        assert_eq!(cabled(kind, "", &level), NO_NOTES, "{title}");
    }
    let expression = ["2.out>1.level", "1.pressure>4.level"];
    assert_eq!(
        cabled("core.control.keyboard@1", "", &expression),
        ["Keyboard has no Pressure output now, so what it went to may sound different."]
    );
    assert_eq!(
        cabled("core.note.hold@1", "", &expression),
        NO_NOTES,
        "it keeps Pressure"
    );
}

/// The other choices play as they did with the one voice that it had.
#[test]
fn the_other_modes_play_as_they_did() {
    for (mode, now) in [("Oldest", "Legato"), ("Legato", "Legato"), ("Retrigger", "Retrigger")] {
        let text =
            format!("Patch(version: 1, modules: [(id: 1, kind: \"{ARPEGGIATOR}\", params: {{\"mode\": \"{mode}\"}})])");
        let patch = Patch::from_ron(&text).unwrap();
        assert_eq!(patch.modules[0].params["mode"], now.into());
        assert_eq!(patch.upgraded.is_some(), mode != now, "{mode}");
    }
}

/// An assignment from a removed output goes. It is told when it moved its
/// target: a velocity of 1 did, and a pressure of 0 did only as Bipolar.
#[test]
fn an_assignment_from_a_removed_output_goes() {
    let assigned = |output: &str, more: &str| {
        notes(&format!(
            "modules: [(id: 1, kind: \"{CHORDS}\"), (id: 4, kind: \"core.level.amplifier@1\")], \
             modulation: [(source: (1, \"{output}\"), target: (4, \"gain\"), depth: 0.5{more})]"
        ))
    };
    assert_eq!(assigned("velocity", ""), [VELOCITY]);
    assert_eq!(assigned("velocity", ", enabled: false"), NO_NOTES);
    assert_eq!(assigned("timbre", ""), NO_NOTES);
    assert_eq!(
        assigned("timbre", ", polarity: Bipolar"),
        ["Chord Sequencer has no Timbre output now, so what it went to may sound different."]
    );
}

/// A Chord Sequencer in a sub-patch whose ports carried the removed ports, and
/// a synth in another. The ports of both stay, with nothing behind them, and
/// the way is followed through both.
#[test]
fn the_ports_of_a_sub_patch_stay() {
    let through = |outer: &str, inner: &str| {
        notes(&format!(
            "subpatches: {{\"row\": SubPatch(metadata: (name: \"Row\"), modules: [\
             (id: 1, kind: \"core.struct.input@1\", label: Some(\"loud\")), \
             (id: 2, kind: \"{CHORDS}\", label: Some(\"Verse\")), \
             (id: 3, kind: \"core.struct.output@1\", label: Some(\"how hard\"))], \
             cables: [(from: (1, \"out\"), to: (2, \"velocity\")), (from: (2, \"velocity\"), to: (3, \"in\"))]), \
             \"synth\": SubPatch(metadata: (name: \"Synth\"), modules: [\
             (id: 1, kind: \"core.struct.input@1\", label: Some(\"force\")), \
             (id: 2, kind: \"core.voice.assign@1\"), (id: 4, kind: \"core.level.amplifier@1\")], \
             cables: [(from: (1, \"out\"), to: {inner})])}}, \
             modules: [(id: 1, kind: \"core.struct.subpatch@1\", subpatch: Some(\"row\")), \
             (id: 2, kind: \"core.struct.subpatch@1\", subpatch: Some(\"synth\")), \
             (id: 3, kind: \"core.mod.envelope@1\")], \
             cables: [(from: (1, \"how hard\"), to: (2, \"force\")){outer}]"
        ))
    };
    let told = [VELOCITY.replace("Chord Sequencer", "Chord Sequencer \"Verse\" in \"Row\"")];
    let from_outside = ", (from: (3, \"out\"), to: (1, \"loud\"))";
    assert_eq!(through(from_outside, "(2, \"velocity\")"), told);
    assert_eq!(through("", "(4, \"level\")"), told);
}

/// A constant velocity is followed to its end: silent into a `velocity`
/// input behind two sub-patch ports, and told into any other.
#[test]
fn the_way_goes_through_sub_patch_ports() {
    let through = |inner: &str| {
        notes(&format!(
            "subpatches: {{\"synth\": SubPatch(modules: [\
             (id: 1, kind: \"core.struct.input@1\", label: Some(\"force\")), \
             (id: 2, kind: \"core.voice.assign@1\"), (id: 4, kind: \"core.level.amplifier@1\")], \
             cables: [(from: (1, \"out\"), to: {inner})])}}, \
             modules: [(id: 1, kind: \"{CHORDS}\"), \
             (id: 2, kind: \"core.struct.subpatch@1\", subpatch: Some(\"synth\"))], \
             cables: [(from: (1, \"velocity\"), to: (2, \"force\"))]"
        ))
    };
    assert_eq!(through("(2, \"velocity\")"), NO_NOTES);
    assert_eq!(through("(4, \"level\")"), [VELOCITY]);
}

/// Mode has one choice less, so something that moves it can pick another one.
/// With several voices there is no choice, so nothing is told there.
#[test]
fn a_moved_mode_is_told_at_one_voice() {
    let moved = |kind: &str| {
        notes(&format!(
            "modules: [(id: 1, kind: \"{kind}\", params: {{\"mode\": \"Quietest\"}}), \
             (id: 2, kind: \"core.mod.envelope@1\")], \
             modulation: [(source: (2, \"out\"), target: (1, \"mode\"), depth: 0.5)]"
        ))
    };
    assert_eq!(
        moved(ARPEGGIATOR),
        [
            "Arpeggiator has one choice less in Mode now, so what moves Mode may pick another one.",
            "Arpeggiator has a Mode that nothing can move now, so what moved it was left out."
        ]
    );
    assert_eq!(
        moved(CHORDS),
        ["Chord Sequencer has a Mode that nothing can move now, so what moved it was left out."],
        "it starts at 8 voices"
    );
}

/// What the player hears of a patch with `fields` that is only read: a slot
/// may name a part that fits no role, and a patch to insert has no engine.
fn read(fields: &str) -> Vec<String> {
    let patch = Patch::from_ron(&format!("Patch(version: 1, {fields})")).expect("it reads");
    let notes = patch.upgraded.unwrap_or_default();
    notes.iter().map(ToString::to_string).collect()
}

/// In a file made by hand, two modules can share one sub-patch. Its inside is
/// looked at once.
#[test]
fn a_shared_sub_patch_is_followed_once() {
    let copies = |inner: &str| {
        read(&format!(
            "subpatches: {{\"synth\": SubPatch(modules: [\
             (id: 1, kind: \"core.struct.input@1\", label: Some(\"force\")), \
             (id: 2, kind: \"core.voice.assign@1\"), (id: 4, kind: \"core.level.amplifier@1\")], \
             cables: [(from: (1, \"out\"), to: {inner})])}}, \
             modules: [(id: 1, kind: \"{CHORDS}\"), \
             (id: 2, kind: \"core.struct.subpatch@1\", subpatch: Some(\"synth\")), \
             (id: 3, kind: \"core.struct.subpatch@1\", subpatch: Some(\"synth\"))], \
             cables: [(from: (1, \"velocity\"), to: (2, \"force\")), (from: (1, \"velocity\"), to: (3, \"force\"))]"
        ))
    };
    assert_eq!(copies("(2, \"velocity\")"), NO_NOTES);
    assert_eq!(copies("(4, \"level\")"), [VELOCITY]);
}

/// The way goes through a slot to the part that plays in it. An empty slot
/// plays nothing, and neither does a cable to a module that is not there.
#[test]
fn the_way_goes_through_a_slot() {
    let into = |part: &str, input: &str| {
        read(&format!(
            "modules: [(id: 1, kind: \"{CHORDS}\"), \
             (id: 2, kind: \"core.struct.slot@1\", slot: Some((role: \"core.role.filter@1\"{part}))), \
             (id: 3, kind: \"core.voice.assign@1\"), (id: 4, kind: \"core.level.amplifier@1\")], \
             cables: [(from: (1, \"velocity\"), to: (2, \"{input}\"))]"
        ))
    };
    assert_eq!(into(", part: Some(3)", "velocity"), NO_NOTES);
    assert_eq!(into(", part: Some(4)", "level"), [VELOCITY]);
    assert_eq!(into("", "level"), NO_NOTES, "an empty slot");
    assert_eq!(into(", part: Some(9)", "level"), NO_NOTES, "a part that is not there");
}

/// A part that a slot only holds has no cables. Its Mode changes all the same.
#[test]
fn a_held_part_has_no_cables_to_lose() {
    let patch = Patch::from_ron(&format!(
        "Patch(version: 1, modules: [(id: 1, kind: \"core.struct.slot@1\", slot: Some((role: \"core.role.filter@1\", \
         held: {{Module(\"{CHORDS}\"): (params: {{\"mode\": \"Quietest\"}})}})))], \
         cables: [(from: (2, \"out\"), to: (1, \"level\"))])"
    ))
    .expect("it reads");
    let held = &patch.modules[0].slot.as_ref().unwrap().held;
    let part = &held[&crate::PartKey::Module(CHORDS.to_string())];
    assert_eq!(part.params["mode"], "Poly".into());
    assert_eq!(patch.cables.len(), 1, "a cable of the slot stays");
    assert_eq!(patch.upgraded, Some(Vec::new()));
}

/// A patch to insert into others has outputs at its top level. The name of
/// one says what it is for.
#[test]
fn an_output_of_a_patch_to_insert_is_judged_by_its_name() {
    let named = |label: &str| {
        read(&format!(
            "modules: [(id: 1, kind: \"{CHORDS}\"), \
             (id: 2, kind: \"core.struct.output@1\", label: Some(\"{label}\"))], \
             cables: [(from: (1, \"velocity\"), to: (2, \"in\"))]"
        ))
    };
    assert_eq!(named("velocity"), NO_NOTES);
    assert_eq!(named("how hard"), [VELOCITY]);
}
