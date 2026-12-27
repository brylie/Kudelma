//! Tests of the Scenes in a patch file (`docs/design/scene.md`, Undo, files,
//! and copies).

use crate::{FlatIds, Hierarchy, ModulePath, Patch};
use kudelma_core::{Controller, EngineConfig, EngineParts, SavedValue, create_engine, param};
use kudelma_modules::{filter, ui};

/// A Scene that holds a level and a choice, and a second one that is new.
const FLAT: &str = r#"Patch(
    version: 1,
    metadata: Metadata(name: "Two parts"),
    modules: [
        (id: 1, kind: "core.filter.ladder@1"),
        (id: 2, kind: "core.control.scene@1"),
        (id: 3, kind: "core.control.scene@1"),
        (id: 5, kind: "core.clock.transport@1"),
    ],
    scenes: [
        (module: 2, names: ["Quiet verse", ""], controls: [
            (target: (1, "cutoff"), values: [400.0, 2500.5]),
            (target: (1, "slope"), values: ["12 dB", "24 dB"]),
        ]),
    ],
)"#;

/// A stack of three copies, with a Scene inside it and one outside, which
/// holds the control that the stack exposes.
const STACK: &str = r#"Patch(
    version: 1,
    metadata: Metadata(name: "Stack"),
    subpatches: {
        "voice": (
            metadata: Metadata(name: "Voice"),
            mode: Stack,
            copies: 3,
            modules: [
                (id: 1, kind: "core.filter.ladder@1"),
                (id: 2, kind: "core.control.scene@1"),
                (id: 3, kind: "core.struct.output@1", label: Some("out")),
            ],
            cables: [(from: (1, "out"), to: (3, "in"))],
            scenes: [
                (module: 2, names: ["", ""], controls: [
                    (target: (1, "resonance"), values: [0.25, 0.5]),
                ]),
            ],
            exposed: [(name: "Tone", module: 1, param: "cutoff")],
        ),
    },
    modules: [
        (id: 4, kind: "core.control.scene@1"),
        (id: 5, kind: "core.clock.transport@1"),
        (id: 7, kind: "core.struct.subpatch@1", subpatch: Some("voice")),
    ],
    scenes: [
        (module: 4, names: ["", ""], controls: [
            (target: (7, "Tone"), values: [400.0, 800.0]),
        ]),
    ],
)"#;

/// Loads `text` and reads its hierarchy.
fn load(text: &str) -> (Patch, Controller, Hierarchy) {
    let patch = Patch::from_ron(text).unwrap();
    let EngineParts { mut controller, .. } = create_engine(kudelma_modules::registry(), EngineConfig::default());
    let mut ids = FlatIds::new();
    patch.load_with_ids(&mut controller, &mut ids).expect("the patch loads");
    let hierarchy = Hierarchy::from_patch(&patch, controller.graph(), ids, controller.registry()).unwrap();
    (patch, controller, hierarchy)
}

/// Saves what is loaded, and compares its Scenes with those of `patch`.
fn saves_the_same(patch: &Patch, controller: &Controller, hierarchy: &Hierarchy) {
    let saved = hierarchy.unflatten(controller.graph(), |_| Default::default());
    assert_eq!(saved.scenes, patch.scenes);
    for (key, definition) in &patch.subpatches {
        assert_eq!(saved.subpatches[key].scenes, definition.scenes, "{key}");
    }
    let text = saved.to_ron().unwrap();
    assert_eq!(Patch::from_ron(&text).unwrap().to_ron().unwrap(), text);
}

/// The names, the controls, and the choices by name come back. A new Scene
/// writes nothing.
#[test]
fn a_scene_round_trips() {
    let (patch, controller, hierarchy) = load(FLAT);
    saves_the_same(&patch, &controller, &hierarchy);
    let flat = Patch::from_graph("Two parts", controller.graph());
    assert_eq!(flat.scenes, patch.scenes);
    let text = flat.to_ron().unwrap();
    assert!(
        text.contains(r#"["12 dB","24 dB"]"#) || text.contains(r#"["12 dB", "24 dB"]"#),
        "{text}"
    );
}

/// A patch with no Scene saves with no `scenes` list, on any level.
#[test]
fn a_patch_without_a_scene_has_no_list() {
    for name in ["polysynth-large.ron", "nested-subtractive.ron"] {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../patch-library/patches");
        let file = std::fs::read_to_string(root.join(name)).unwrap();
        let (_, controller, hierarchy) = load(&file);
        let saved = hierarchy.unflatten(controller.graph(), |_| Default::default());
        assert!(!saved.to_ron().unwrap().contains("scenes:"), "{name}");
    }
}

/// A control inside a sub-patch is saved by its exposed name, and in a stack
/// each control and the letter are led by copy 0.
#[test]
fn a_stack_saves_one_list_and_its_copies_follow() {
    let (patch, controller, hierarchy) = load(STACK);
    saves_the_same(&patch, &controller, &hierarchy);
    let id = |path: &[u32]| hierarchy.ids().get(&ModulePath(path.to_vec())).unwrap();
    let graph = controller.graph();
    for (module, param) in [
        (id(&[7, 1]), param!(filter::LADDER, "cutoff").index()),
        (id(&[7, 1]), param!(filter::LADDER, "resonance").index()),
        (id(&[7, 2]), param!(ui::SCENE, "scene").index()),
    ] {
        assert_eq!(graph.midi_followers(module, param).len(), 2, "{module} {param}");
    }
}

/// A control of a module that this build does not have keeps its place and
/// its values, a choice by its name, and so does an unknown Scene module.
#[test]
fn missing_modules_keep_their_scenes() {
    let line = |id: u32, kind: &str| format!("(id: {id}, kind: \"{kind}\")");
    for (id, known, missing) in [
        (1, &filter::LADDER, "other.filter.odd@3"),
        (2, &ui::SCENE, "other.scene@9"),
    ] {
        let text = FLAT.replace(&line(id, &known.kind()), &line(id, missing));
        assert_ne!(text, FLAT, "{missing}");
        let (patch, controller, hierarchy) = load(&text);
        saves_the_same(&patch, &controller, &hierarchy);
    }
}

/// A file edited by hand is refused where the list cannot be used.
#[test]
fn bad_lists_are_refused() {
    let refused = |from: &str, to: &str| {
        let text = FLAT.replace(from, to);
        assert_ne!(text, FLAT, "{from}");
        let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
        let result = Patch::from_ron(&text).unwrap().load_into(&mut parts.controller);
        assert!(result.is_err(), "{to}");
    };
    refused("\"12 dB\"", "\"13 dB\"");
    refused("[400.0, 2500.5]", "[400.0]");
    refused("(1, \"cutoff\")", "(1, \"cut\")");
    refused("(1, \"cutoff\")", "(5, \"tempo\")");
    refused("(module: 2,", "(module: 1,");
    refused("(module: 2,", "(module: 2, names: [\"\"]), (module: 2,");
}

/// A library item leaves the Transport behind, and keeps its Scenes.
#[test]
fn a_library_item_keeps_its_scenes() {
    let patch = Patch::from_ron(FLAT).unwrap();
    let (definition, _) = crate::SubPatch::from_patch(&patch, &kudelma_modules::registry(), None);
    assert_eq!(definition.scenes, patch.scenes);
    let back = Patch::from_definition(&definition, &Default::default());
    assert_eq!(back.scenes, patch.scenes);
    assert_eq!(back.scenes[0].controls[1].values[0], SavedValue::from("12 dB"));
}
