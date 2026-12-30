//! Wandering Particle patches as 0.1.0 saved them, with Glide.

use crate::{PartKey, Patch};
use kudelma_core::SavedValue;

const KIND: &str = "core.phys.wandering-particle@1";

/// The patch with `fields`, read as 0.1.0 saved it.
fn read(fields: &str) -> Patch {
    let patch = Patch::from_ron(&format!("Patch(version: 1, {fields})")).expect("a patch");
    assert_eq!(patch.upgraded, Some(Vec::new()), "updated, with nothing to tell");
    patch
}

/// A number as a patch saves it.
fn number(value: f32) -> Option<SavedValue> {
    Some(SavedValue::Number(value))
}

/// The fields that point at setting `name` of module `id`: an assignment, a
/// MIDI mapping, and a Scene's control, each beside one that points elsewhere.
fn movers(id: u32, name: &str) -> String {
    format!(
        "modulation: [(source: (90, \"out\"), target: ({id}, \"{name}\"), depth: 0.5), \
         (source: (90, \"out\"), target: (91, \"glide\"), depth: 0.5)], \
         midi: [(target: ({id}, \"{name}\"), channel: 0, controller: 3), (target: ({id}, \"speed\"), channel: 0, controller: 4)], \
         scenes: [(module: 92, names: [\"\", \"\"], controls: [(target: ({id}, \"{name}\"), values: [0.1, 0.9])])]"
    )
}

/// What the movers of `patch` point at: the assignments, the mappings, then
/// the Scene's controls.
macro_rules! targets {
    ($level:expr) => {{
        let level = &$level;
        let modulation = level.modulation.iter().map(|a| a.target.1.as_str());
        let midi = level.midi.iter().map(|m| m.target.1.as_str());
        let controls = level.scenes.iter().flat_map(|scene| &scene.controls);
        let targets: Vec<&str> = modulation
            .chain(midi)
            .chain(controls.map(|control| control.target.1.as_str()))
            .collect();
        targets
    }};
}

/// The value, the range, and all that moves Glide go to Momentum, and a
/// setting `glide` of another module stays.
#[test]
fn glide_is_momentum_with_all_that_moves_it() {
    let patch = read(&format!(
        "modules: [(id: 1, kind: \"{KIND}\", params: {{\"speed\": 2.0, \"glide\": 1.5}}, ranges: {{\"glide\": (0.5, 4.0)}}), \
         (id: 91, kind: \"other.kind@1\", params: {{\"glide\": 0.2}})], {}",
        movers(1, "glide")
    ));
    let [particle, other] = &patch.modules[..] else {
        panic!("two modules")
    };
    let names: Vec<&str> = particle.params.keys().map(String::as_str).collect();
    assert_eq!(names, ["momentum", "speed"]);
    assert_eq!(particle.params.get("momentum").cloned(), number(1.5));
    assert_eq!(particle.ranges.get("momentum"), Some(&(0.5, 4.0)));
    assert_eq!(particle.ranges.len(), 1);
    assert_eq!(other.params.get("glide").cloned(), number(0.2));
    assert_eq!(targets!(patch), ["momentum", "glide", "momentum", "speed", "momentum"]);
}

/// Inside a sub-patch the same goes, and the entry that shows it follows. The
/// name on the sub-patch is the player's, so what uses that name stays, also
/// when it is `glide`.
#[test]
fn a_sub_patch_keeps_its_own_name_for_it() {
    let patch = read(&format!(
        "subpatches: {{\"drift\": SubPatch(metadata: (name: \"Drift\"), modules: [(id: 1, kind: \"{KIND}\", params: {{\"glide\": 1.5}})], \
         exposed: [(name: \"glide\", module: 1, param: \"glide\", range: Some((0.5, 4.0))), (name: \"Fast\", module: 1, param: \"speed\")], \
         panel: Some(Panel(widgets: [Widget(kind: Knob, bind: \"glide\")])), {})}}, \
         modules: [(id: 5, kind: \"core.struct.subpatch@1\", subpatch: Some(\"drift\"), params: {{\"glide\": 2.5}})], {}",
        movers(1, "glide"),
        movers(5, "glide")
    ));
    let inside = &patch.subpatches["drift"];
    assert_eq!(inside.modules[0].params.get("momentum").cloned(), number(1.5));
    assert_eq!(targets!(inside), ["momentum", "glide", "momentum", "speed", "momentum"]);
    let shown: Vec<_> = inside.exposed.iter().map(|e| (e.name.as_str(), e.param())).collect();
    assert_eq!(shown, [("glide", Some("momentum")), ("Fast", Some("speed"))]);
    assert_eq!(inside.exposed[0].range, Some((0.5, 4.0)));
    assert_eq!(inside.panel.as_ref().unwrap().widgets.len(), 1);
    assert_eq!(patch.modules[0].params.get("glide").cloned(), number(2.5));
    assert_eq!(targets!(patch), ["glide", "glide", "glide", "speed", "glide"]);
}

/// A slot has the names of the part that it plays, and keeps the values of a
/// part that it only holds.
#[test]
fn a_slot_has_the_new_name_too() {
    let patch = read(&format!(
        "modules: [(id: 1, kind: \"core.struct.slot@1\", params: {{\"glide\": 2.5}}, \
         slot: Some((role: \"core.role.source@1\", part: Some(2), held: {{Module(\"{KIND}\"): (params: {{\"glide\": 0.3}})}}))), \
         (id: 2, kind: \"{KIND}\")], {}",
        movers(1, "glide")
    ));
    let slot = &patch.modules[0];
    assert_eq!(slot.params.get("momentum").cloned(), number(2.5));
    let held = &slot.slot.as_ref().unwrap().held[&PartKey::Module(KIND.to_string())];
    assert_eq!(held.params.get("momentum").cloned(), number(0.3));
    assert_eq!(targets!(patch), ["momentum", "glide", "momentum", "speed", "momentum"]);
}

/// The value that 0.1.0 saved is the one that the present module takes.
#[test]
fn the_present_module_takes_the_value() {
    let patch = read(&format!(
        "modules: [(id: 1, kind: \"{KIND}\", params: {{\"glide\": 1.5}})]"
    ));
    let descriptor = &kudelma_modules::phys::BROWNIAN;
    for name in patch.modules[0].params.keys() {
        assert!(
            descriptor.params.iter().any(|param| param.name == name.as_str()),
            "{name}"
        );
    }
}

/// A Particle with Glide at its default has nothing to change.
#[test]
fn a_particle_at_its_defaults_is_not_updated() {
    let text = format!("Patch(version: 1, modules: [(id: 1, kind: \"{KIND}\", params: {{\"speed\": 2.0}})])");
    assert_eq!(Patch::from_ron(&text).unwrap().upgraded, None);
}
