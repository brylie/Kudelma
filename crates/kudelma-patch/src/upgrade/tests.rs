//! Upgrade steps on patches as an older Kudelma saved them.

use super::*;
use crate::{LoadWarning, PartKey};
use kudelma_core::SavedValue;

/// A kind whose old form has a list `shape` and a level `amount`, and whose
/// new one has a curve in `curve` and plays all of it at `amount` 1.
const KIND: &str = "old.phase.bend@1";

/// [`KIND`] as its step changes it.
const BEND: Step = Step {
    kind: KIND,
    title: "Phase Bend",
    change: bend,
};

/// Writes the curve of the old `amount`, 0.5 when the file has none.
fn bend(module: &mut OldModule<'_>) {
    if module.has_data("curve") {
        return;
    }
    let amount = module.value("amount").and_then(|value| value.number()).unwrap_or(0.5);
    module.set_data(
        "curve",
        &format!("Curve(points: [(0.0, 0.0, {amount:?}), (1.0, 1.0, 0.0)])"),
    );
    module.remove("shape", "Shape");
    if module.is_moved("amount") {
        module.tell("may sound a little different, because something moves its Amount.");
    } else {
        module.set("amount", 1.0);
    }
}

/// The patch with `fields`, before any step.
fn patch(fields: &str) -> Patch {
    ron::from_str::<Patch>(&format!("Patch(version: 1, {fields})")).expect("a patch")
}

/// `fields` after [`BEND`].
fn updated(fields: &str) -> Patch {
    let mut patch = patch(fields);
    run_steps(&mut patch, &[BEND]);
    patch
}

/// The notes of an updated patch, as the player reads them.
fn notes(patch: &Patch) -> Vec<String> {
    let notes = patch.upgraded.as_ref().expect("it was updated");
    notes.iter().map(ToString::to_string).collect()
}

/// The text of the data `curve` of `data`.
fn curve(data: &std::collections::BTreeMap<String, crate::PatchData>) -> String {
    format!("{:?}", data["curve"])
}

/// A number as a patch saves it.
fn number(value: f32) -> Option<SavedValue> {
    Some(SavedValue::Number(value))
}

/// A patch with no count gets every step, one with a lower count gets the
/// rest, and one with the full count, or a higher one, gets none.
#[test]
fn a_patch_gets_the_steps_it_has_not_had() {
    fn mark(module: &mut OldModule<'_>) {
        let had = module.value("marks").and_then(|value| value.number()).unwrap_or(0.0);
        module.set("marks", had + 1.0);
    }
    let step = Step {
        kind: KIND,
        title: "Phase Bend",
        change: mark,
    };
    for (count, marks) in [
        ("", 2.0),
        ("upgrades: 1,", 1.0),
        ("upgrades: 2,", 0.0),
        ("upgrades: 9,", 0.0),
    ] {
        let mut patch = patch(&format!("{count} modules: [(id: 1, kind: \"{KIND}\")]"));
        run_steps(&mut patch, &[step, step]);
        let found = patch.modules[0].params.get("marks").cloned();
        assert_eq!(found, number(marks).filter(|_| marks > 0.0), "{count}");
        assert_eq!(patch.upgraded.is_some(), marks > 0.0, "{count}");
    }
}

/// Each merged step keeps its number, because patches count their steps. A new
/// step goes at the end of both lists. A merge that puts one before a step of
/// `main` fails here: saved patches would skip one step and get another twice.
#[test]
fn every_step_keeps_its_number() {
    let titles: Vec<&str> = STEPS.iter().map(|step| step.title).collect();
    let merged = [
        "Phase Warp",
        "Chord Sequencer",
        "Arpeggiator",
        "Keyboard",
        "Note Hold",
        "Strum",
        "Note Repeat",
        "Chord Sequencer",
        "Wandering Particle",
        "Escape-Time Fractal",
        "Drum",
        "MIDI Note",
        "Keyboard",
        "Arpeggiator",
        "Voice Assigner",
        "Chord Sequencer",
        "Note Cycle",
        "Phrase Sequencer",
        "Note Hold",
        "Note Repeat",
        "Strum",
    ];
    assert_eq!(titles, merged);
}

/// A patch with nothing that a step changes is not an updated one.
#[test]
fn a_patch_that_no_step_changes_is_not_updated() {
    assert_eq!(
        updated("modules: [(id: 1, kind: \"core.osc.oscillator@1\")]").upgraded,
        None
    );
    let new = "modules: [(id: 1, kind: \"old.phase.bend@1\", data: {\"curve\": Curve(points: [])})]";
    assert_eq!(updated(new).upgraded, None, "it has the new form");
}

/// A value in the file is converted, and one that is left out is the old
/// default.
#[test]
fn a_step_writes_the_new_form() {
    let patch = updated(
        "modules: [(id: 1, kind: \"old.phase.bend@1\", params: {\"amount\": 0.25, \"shape\": \"Bend\"}, \
         ranges: {\"amount\": (0.0, 0.5)}), (id: 2, kind: \"old.phase.bend@1\")]",
    );
    let [set, left_out] = &patch.modules[..] else {
        panic!("two modules")
    };
    assert!(curve(&set.data).contains("0.25"));
    assert!(curve(&left_out.data).contains("0.5"));
    assert_eq!(set.params.get("amount").cloned(), number(1.0));
    assert!(!set.params.contains_key("shape"));
    assert!(set.ranges.is_empty(), "the range does not hold 1");
    assert_eq!(notes(&patch), [""; 0], "it sounds the same");
}

/// The sub-patch `Voice` with one [`KIND`], whose `amount` it shows as
/// `Bend` and `shape` as `Form`, and `more` fields of the patch around it.
fn in_voice(more: &str) -> Patch {
    updated(&format!(
        "subpatches: {{\"voice\": SubPatch(metadata: (name: \"Voice\"), \
         modules: [(id: 7, kind: \"{KIND}\", label: Some(\"Wobble\"), params: {{\"amount\": 0.1, \"shape\": \"Bend\"}})], \
         exposed: [(name: \"Bend\", module: 7, param: \"amount\", range: Some((0.0, 0.5))), \
         (name: \"Form\", module: 7, param: \"shape\")], \
         panel: Some(Panel(widgets: [Widget(kind: Knob, bind: \"Bend\"), Widget(kind: Select, bind: \"Form\")])))}}, {more}"
    ))
}

/// The value on the sub-patch is the one that plays, so it is converted, and
/// the new value goes where it was.
#[test]
fn the_outermost_value_plays() {
    let patch = in_voice(
        "modules: [(id: 1, kind: \"core.struct.subpatch@1\", subpatch: Some(\"voice\"), params: {\"Bend\": 0.3, \"Form\": \"Bend\"})]",
    );
    let voice = &patch.subpatches["voice"];
    assert!(curve(&voice.modules[0].data).contains("0.3"));
    assert_eq!(patch.modules[0].params.get("Bend").cloned(), number(1.0));
    assert_eq!(voice.exposed[0].range, None, "the range did not hold 1");
}

/// A setting that goes takes its value on the sub-patch, what shows it, and
/// what moves it at each level along, and the player is told.
#[test]
fn a_setting_goes_with_all_that_named_it() {
    let patch = in_voice(
        "modules: [(id: 1, kind: \"core.struct.subpatch@1\", subpatch: Some(\"voice\"), params: {\"Form\": \"Bend\"})], \
         modulation: [(source: (2, \"out\"), target: (1, \"Form\"), depth: 0.5), (source: (2, \"out\"), target: (1, \"Bend\"), depth: 0.5)], \
         midi: [(target: (1, \"Form\"), channel: 0, controller: 3)]",
    );
    let voice = &patch.subpatches["voice"];
    let shown: Vec<&str> = voice.exposed.iter().map(|exposed| exposed.name.as_str()).collect();
    assert_eq!(shown, ["Bend"]);
    assert_eq!(voice.panel.as_ref().unwrap().widgets.len(), 1);
    assert!(patch.modules[0].params.is_empty());
    assert_eq!(patch.modulation.len(), 1, "what moves Bend stays");
    assert!(patch.midi.is_empty());
    let wobble = "Phase Bend \"Wobble\" in \"Voice\"";
    assert_eq!(
        notes(&patch),
        [
            format!("{wobble} has no Shape setting now, so what moved it or showed it was left out."),
            format!("{wobble} may sound a little different, because something moves its Amount."),
        ]
    );
}

/// A setting that goes leaves the Scenes too, inside a sub-patch and around
/// it, and the player is told. The other controls of a Scene stay, and a Scene
/// moves what it holds.
#[test]
fn a_setting_that_goes_leaves_the_scenes() {
    let scene = |module: u32, controls: &str| {
        format!("scenes: [(module: {module}, names: [\"\", \"\"], controls: [{controls}])]")
    };
    let inside = scene(
        8,
        "(target: (7, \"shape\"), values: [\"Bend\", \"Fold\"]), (target: (7, \"amount\"), values: [0.1, 0.9])",
    );
    let around = scene(9, "(target: (1, \"Form\"), values: [\"Bend\", \"Fold\"])");
    let patch = updated(&format!(
        "subpatches: {{\"voice\": SubPatch(modules: [(id: 7, kind: \"{KIND}\")], \
         exposed: [(name: \"Form\", module: 7, param: \"shape\")], {inside})}}, \
         modules: [(id: 1, kind: \"core.struct.subpatch@1\", subpatch: Some(\"voice\"))], {around}"
    ));
    assert!(patch.scenes[0].controls.is_empty(), "around the sub-patch");
    let kept = &patch.subpatches["voice"].scenes[0].controls;
    let kept: Vec<&str> = kept.iter().map(|control| control.target.1.as_str()).collect();
    assert_eq!(kept, ["amount"]);
    assert_eq!(notes(&patch).len(), 2, "Shape is gone, and a Scene moves Amount");

    let only = updated(&format!(
        "modules: [(id: 7, kind: \"{KIND}\")], {}",
        scene(8, "(target: (7, \"shape\"), values: [\"Bend\", \"Fold\"])")
    ));
    assert_eq!(
        notes(&only),
        ["Phase Bend has no Shape setting now, so what moved it or showed it was left out."]
    );
}

/// Copies of a sub-patch that play a setting with different values are found,
/// also through a second sub-patch and a slot. A copy with no value plays the
/// one inside, and a sub-patch that does not show the setting hides it.
#[test]
fn copies_that_play_different_values_are_found() {
    let differs = |modules: &str, outer: &str| {
        let step = Step {
            kind: KIND,
            title: "Phase Bend",
            change: |module| {
                let differs = module.differs("amount");
                module.set("probe", if differs { 1.0 } else { 0.0 });
            },
        };
        let mut patch = patch(&format!(
            "subpatches: {{\"voice\": SubPatch(modules: [(id: 7, kind: \"{KIND}\", params: {{\"amount\": 0.1}})], \
             exposed: [(name: \"Bend\", module: 7, param: \"amount\")]), \
             \"outer\": SubPatch(modules: [{outer}], exposed: [(name: \"Far\", module: 3, param: \"Bend\")])}}, \
             modules: [{modules}]"
        ));
        run_steps(&mut patch, &[step]);
        patch.subpatches["voice"].modules[0].params.get("probe").cloned() == number(1.0)
    };
    let copy = |id: u32, of: &str, params: &str| {
        format!("(id: {id}, kind: \"core.struct.subpatch@1\", subpatch: Some(\"{of}\"), params: {{{params}}}), ")
    };
    let voice = |id, params| copy(id, "voice", params);
    let two = |a, b| differs(&(voice(1, a) + &voice(2, b)), "");
    assert!(!differs(&voice(1, "\"Bend\": 0.3"), ""), "one copy");
    assert!(two("\"Bend\": 0.3", "\"Bend\": 0.7"));
    assert!(!two("\"Bend\": 0.3", "\"Bend\": 0.3"));
    assert!(two("\"Bend\": 0.3", ""), "the second plays 0.1");
    assert!(!two("\"Bend\": 0.1", ""), "both play 0.1");

    let nested = |a, b, inside| differs(&(copy(1, "outer", a) + &copy(2, "outer", b)), &voice(3, inside));
    assert!(nested("\"Far\": 0.3", "", "\"Bend\": 0.7"));
    assert!(!nested("\"Far\": 0.7", "", "\"Bend\": 0.7"));
    assert!(!nested("", "", "\"Bend\": 0.7"));
    let hidden = |other| differs(&copy(1, "outer", ""), &(voice(3, "\"Bend\": 0.7") + &voice(4, other)));
    assert!(hidden("\"Bend\": 0.2"), "two copies inside");
    assert!(!hidden("\"Bend\": 0.7"));

    let slot = "(id: 5, kind: \"core.struct.slot@1\", slot: Some((role: \"core.role.filter@1\", \
                held: {SubPatch(\"voice\"): (params: {\"Bend\": 0.4})})))";
    assert!(differs(&(voice(1, "\"Bend\": 0.3") + slot), ""), "a slot holds a copy");
    assert!(!differs(&(voice(1, "\"Bend\": 0.4") + slot), ""));
}

/// An assignment that is off, or has no depth, moves nothing.
#[test]
fn an_assignment_that_is_off_moves_nothing() {
    let with = |more: &str| {
        updated(&format!(
            "modules: [(id: 1, kind: \"{KIND}\")], modulation: [(source: (2, \"out\"), target: (1, \"amount\"), {more})]"
        ))
    };
    assert_eq!(notes(&with("depth: 0.5, enabled: false")).len(), 0);
    assert_eq!(notes(&with("depth: 0.0")).len(), 0);
    assert_eq!(notes(&with("depth: 0.5")).len(), 1);
}

/// A part that a slot holds is changed too: a module by its own values, and
/// one in a held sub-patch by those the slot kept of that. The part that
/// plays is moved through its slot.
#[test]
fn a_part_that_a_slot_holds_is_changed() {
    let slot = |part: &str| {
        format!(
            "modules: [(id: 1, kind: \"core.struct.slot@1\", slot: Some((role: \"core.role.filter@1\", {part} held: {{\
             Module(\"{KIND}\"): (params: {{\"amount\": 0.2}}), SubPatch(\"voice\"): (params: {{\"Bend\": 0.4}})}}))), \
             (id: 5, kind: \"{KIND}\")], modulation: [(source: (2, \"out\"), target: (1, \"amount\"), depth: 0.5)]"
        )
    };
    let patch = in_voice(&slot(""));
    let held = &patch.modules[0].slot.as_ref().unwrap().held;
    let module = &held[&PartKey::Module(KIND.to_string())];
    assert!(curve(&module.data).contains("0.2"));
    assert_eq!(module.params.get("amount").cloned(), number(1.0));
    assert!(curve(&patch.subpatches["voice"].modules[0].data).contains("0.4"));
    let voice = &held[&PartKey::SubPatch("voice".to_string())];
    assert_eq!(voice.params.get("Bend").cloned(), number(1.0));
    assert_eq!(patch.modules[1].params.get("amount").cloned(), number(1.0));
    let patch = in_voice(&slot("part: Some(5),"));
    assert!(patch.modules[1].params.is_empty(), "its slot's Amount is moved");
}

/// A sub-patch in itself, as only a file made by hand can have, does not hang
/// the upgrade: the way outwards from the setting comes back to the setting. The
/// load refuses the file later.
#[test]
fn a_sub_patch_in_itself_ends() {
    let look = Step {
        kind: crate::SUBPATCH_KIND,
        title: "Sub-patch",
        change: |module| {
            let value = module.value("Bend");
            let (differs, is_moved) = (module.differs("Bend"), module.is_moved("Bend"));
            module.set("Bend", 0.5);
            module.tell(format!("{value:?} {differs} {is_moved}"));
        },
    };
    let mut patch = patch(
        "subpatches: {\"voice\": SubPatch(\
         modules: [(id: 9, kind: \"core.struct.subpatch@1\", subpatch: Some(\"voice\"), params: {\"Bend\": 0.2})], \
         exposed: [(name: \"Bend\", module: 9, param: \"Bend\", range: Some((0.0, 1.0)))])}",
    );
    run_steps(&mut patch, &[look]);
    assert_eq!(
        notes(&patch),
        ["Sub-patch in \"\" None false false"],
        "it plays nowhere"
    );
    let itself = &patch.subpatches["voice"].modules[0];
    assert_eq!(itself.params.get("Bend").cloned(), number(0.5), "the step ran");
}

/// A value on a sub-patch is held to the range of each entry it comes in
/// through, the outer one first, as the load holds it. The module's own value
/// is not.
#[test]
fn a_value_is_the_one_that_plays() {
    let step = Step {
        kind: KIND,
        title: "Phase Bend",
        change: |module| {
            let (value, differs) = (module.value("amount"), module.differs("amount"));
            module.set("probe", value.unwrap());
            module.set("differs", if differs { 1.0 } else { 0.0 });
        },
    };
    let played = |own: f32, inner: &str, outer: &str, top: &str| {
        let copy = |id, of: &str, params: &str| {
            format!("(id: {id}, kind: \"core.struct.subpatch@1\", subpatch: Some(\"{of}\"), params: {{{params}}})")
        };
        let tops: Vec<String> = top
            .split(';')
            .enumerate()
            .map(|(id, params)| copy(id, "outer", params))
            .collect();
        let mut patch = patch(&format!(
            "subpatches: {{\"voice\": SubPatch(modules: [(id: 7, kind: \"{KIND}\", params: {{\"amount\": {own:?}}})], \
             exposed: [(name: \"Bend\", module: 7, param: \"amount\", range: {inner})]), \
             \"outer\": SubPatch(modules: [{}], exposed: [(name: \"Far\", module: 3, param: \"Bend\", range: {outer})])}}, \
             modules: [{}]",
            copy(3, "voice", ""),
            tops.join(", ")
        ));
        run_steps(&mut patch, &[step]);
        let params = &patch.subpatches["voice"].modules[0].params;
        (
            params["probe"].number().unwrap(),
            params["differs"].number() == Some(1.0),
        )
    };
    let (low, high) = ("Some((0.0, 0.5))", "Some((0.6, 0.9))");
    assert_eq!(played(0.8, low, "None", ""), (0.8, false), "its own value");
    assert_eq!(played(0.1, low, "None", "\"Far\": 0.8"), (0.5, false));
    assert_eq!(played(0.1, "None", low, "\"Far\": 0.8"), (0.5, false));
    assert_eq!(
        played(0.1, high, low, "\"Far\": 0.2"),
        (0.6, false),
        "the inner range is last"
    );
    assert_eq!(
        played(0.1, "Some((0.5, 0.5))", "None", "\"Far\": 0.8"),
        (0.8, false),
        "no span"
    );
    assert_eq!(
        played(0.1, low, "None", "\"Far\": 0.7;\"Far\": 0.9"),
        (0.5, false),
        "both play 0.5"
    );
    assert!(played(0.1, low, "None", "\"Far\": 0.3;\"Far\": 0.9").1);
}

/// A spread moves a setting only in a stack with more than one copy, and only
/// when it is not 0.
#[test]
fn a_spread_that_does_nothing_moves_nothing() {
    let is_moved = |mode: &str, amount: f32| {
        let patch = updated(&format!(
            "subpatches: {{\"voice\": SubPatch({mode}, modules: [(id: 7, kind: \"{KIND}\")], \
             exposed: [(name: \"Bend\", module: 7, param: \"amount\")], spread: {{\"Bend\": {amount:?}}})}}, \
             modules: [(id: 1, kind: \"core.struct.subpatch@1\", subpatch: Some(\"voice\"))]"
        ));
        !notes(&patch).is_empty()
    };
    assert!(is_moved("mode: Stack, copies: 2", 0.1));
    assert!(!is_moved("mode: Stack, copies: 2", 0.0));
    assert!(!is_moved("mode: Stack, copies: 1", 0.1));
    assert!(!is_moved("mode: Single, copies: 2", 0.1));
}

/// The words the player reads: the update, then what is different, three at
/// most, then what to do.
#[test]
fn the_player_is_told() {
    let text = |notes: usize| {
        let note = |number| UpgradeNote {
            title: "Phase Warp",
            label: Some(format!("W{number}")),
            inside: None,
            what: "may sound a little different.".to_string(),
        };
        LoadWarning::Upgraded {
            notes: (1..=notes).map(note).collect(),
        }
        .to_string()
    };
    assert_eq!(
        text(0),
        "This patch is from an older version and was updated. Save to keep the update."
    );
    assert_eq!(
        text(1),
        "This patch is from an older version and was updated. Phase Warp \"W1\" may sound a little different. \
         Save to keep the update."
    );
    assert!(text(5).ends_with(
        "Phase Warp \"W3\" may sound a little different. 2 more things are different. Save to keep the update."
    ));
}

/// The field is read, and written only when it counts something. 0.1.0
/// ignores a field it does not know, as this does.
#[test]
fn the_count_is_in_the_file() {
    let text = Patch::from_ron("Patch(version: 1, upgrades: 4000, not_known: 3)")
        .unwrap()
        .to_ron()
        .unwrap();
    assert_eq!(text.contains("upgrades"), count() > 0);
    assert!(!text.contains("upgrades: 4000"), "it says what this build knows");
}

/// Each patch of the library is in the present form: a pull request that adds
/// a step saves them again.
#[test]
fn the_library_is_in_the_present_form() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../patch-library/patches");
    let mut read = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "ron") {
            let patch = Patch::from_ron(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(patch.upgraded, None, "{}", path.display());
            read += 1;
        }
    }
    assert!(read > 0);
}

/// The seven original choices, their numbers and the default all survive.
#[test]
fn drums_become_named_voices() {
    for (index, (name, id)) in [
        ("Timpani", "timpani"),
        ("Tom", "tom"),
        ("Bass drum", "bass-drum"),
        ("Snare drum", "snare"),
        ("Frame drum", "frame-drum"),
        ("Hand drum", "hand-drum"),
        ("Kick drum", "kick"),
    ]
    .into_iter()
    .enumerate()
    {
        for value in [format!("{name:?}"), format!("{index}.0")] {
            let mut p = patch(&format!(
                r#"modules:[(id:1,kind:"core.acoustic.drum@1",params:{{"instrument":{value},"ring":1.5,"snares":0.2,"snare_tension":0.4}})]"#
            ));
            run(&mut p);
            let d = &p.modules[0];
            assert_eq!(d.kind, format!("core.acoustic.{id}@1"));
            assert!(!d.params.contains_key("instrument"));
            assert_eq!(d.params["ring"], 1.5.into());
            assert_eq!(d.params["level"], 1.412_537_6.into());
            assert_eq!(d.params.contains_key("noise"), id == "snare");
            assert_eq!(d.params.contains_key("tension"), id == "snare");
            assert!(notes(&p).join(" ").contains("stereo"));
        }
    }
    let mut p = patch(r#"subpatches:{"kit":(modules:[(id:1,kind:"core.acoustic.drum@1")])}"#);
    run(&mut p);
    assert_eq!(p.subpatches["kit"].modules[0].kind, "core.acoustic.tom@1");
}

/// Omitted skin settings keep their old values. An explicit pitch drop
/// still wins, even for the implicit Tom.
#[test]
fn the_drum_upgrade_restores_only_missing_defaults() {
    let mut p = patch(
        r#"modules:[
        (id:1,kind:"core.acoustic.drum@1"),
        (id:2,kind:"core.acoustic.drum@1",params:{"pitch_drop":0.65}),
        (id:3,kind:"core.acoustic.drum@1",params:{"instrument":"Frame drum"}),
        (id:4,kind:"core.acoustic.drum@1",params:{"instrument":"Frame drum","pitch_drop":0.0})
    ]"#,
    );
    run(&mut p);
    let params = |i: usize| &p.modules[i].params;
    assert_eq!(params(0)["sweep"], 1.0.into());
    assert_eq!(params(1)["sweep"], 0.65.into());
    assert_eq!(params(2)["tune"], 177.0.into());
    assert_eq!(params(3)["tune"], 177.0.into());
    assert_eq!(params(3)["sweep"], 0.0.into());
}

/// The outer choice wins and assignments follow the new drum's names.
#[test]
fn the_drum_upgrade_moves_the_wires_and_warns_about_switching() {
    let mut p = patch(
        r#"
        subpatches: {"kit": SubPatch(metadata: (name: "Kit"),
            modules: [(id: 7, kind: "core.acoustic.drum@1", params: {"pitch_drop": 0.6})],
            exposed: [(name: "Voice", module: 7, param: "instrument")],
            modulation: [(source: (8,"out"), target:(7,"snares"), depth:0.2)])},
        modules: [(id:1,kind:"core.struct.subpatch@1", subpatch:Some("kit"), params:{"Voice":"Snare drum"})],
        midi: [(target:(1,"Voice"),channel:0,controller:3)]"#,
    );
    run(&mut p);
    let kit = &p.subpatches["kit"];
    assert_eq!(kit.modules[0].kind, "core.acoustic.snare@1");
    assert_eq!(kit.modules[0].params["sweep"], SavedValue::Number(0.6));
    assert_eq!(kit.modulation[0].target.1, "noise");
    assert!(p.midi.is_empty() && kit.exposed.is_empty() && p.modules[0].params.is_empty());
    assert!(notes(&p).join(" ").contains("switch instruments"));
}
