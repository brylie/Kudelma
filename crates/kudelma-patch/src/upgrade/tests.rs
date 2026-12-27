//! Upgrade steps on patches as an older Kudelma saved them.

use super::*;
use crate::{ItemRef, LoadWarning, PartKey, SubPatch};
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

/// A file made by hand with a sub-patch in itself does not hang the upgrade.
/// The load refuses it later.
#[test]
fn a_sub_patch_in_itself_ends() {
    let mut patch = in_voice("modules: []");
    let inside = SubPatch {
        exposed: vec![crate::Exposed::new("Bend", 9, ItemRef::param("Bend"))],
        ..patch.subpatches["voice"].clone()
    };
    patch.subpatches.insert("voice".to_string(), inside);
    let voice = patch.subpatches.get_mut("voice").unwrap();
    let mut itself = crate::PatchModule::new(9, crate::SUBPATCH_KIND);
    itself.subpatch = Some("voice".to_string());
    voice.modules.push(itself);
    voice.modules[0].data.clear();
    let look = Step {
        change: |module| {
            module.differs("amount");
            bend(module);
        },
        ..BEND
    };
    run_steps(&mut patch, &[look]);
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
    let text = Patch::from_ron("Patch(version: 1, upgrades: 7, not_known: 3)")
        .unwrap()
        .to_ron()
        .unwrap();
    assert_eq!(text.contains("upgrades"), count() > 0);
    assert!(!text.contains("upgrades: 7"), "it says what this build knows");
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
