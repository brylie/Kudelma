//! Tests of the Scenes in a patch file (`docs/design/scene.md`, In the file).

use crate::{FlatIds, Hierarchy, ModulePath, Patch};
use kudelma_core::{
    Controller, EngineConfig, EngineParts, Family, Module, ModuleDescriptor, ModuleRole, Panel, ParamOptions,
    ParamSpec, PortIo, ProcessContext, Registry, SavedValue, SceneParams, create_engine, param,
};
use kudelma_modules::{filter, test_modules};
use std::sync::Arc;

/// One parameter that a Scene moves by itself.
const fn own(name: &'static str, max: f32, default: f32) -> ParamSpec {
    ParamSpec {
        name,
        label: name,
        description: "A test parameter.",
        min: 0.0,
        max,
        default,
        unit: "",
        options: ParamOptions::DEFAULT,
    }
}

/// A stand-in for a Scene module. A file needs only its role.
static SCENE: ModuleDescriptor = ModuleDescriptor {
    id: "test.scene",
    version: 1,
    name: "Scene",
    category: "Test",
    family: Family::Interface,
    description: "Has the role of a Scene.",
    inputs: &[],
    outputs: &[],
    params: &[
        own("scene", 7.0, 0.0),
        own("from", 8.0, 1.0),
        own("position", 1.0, 0.0),
        own("to", 8.0, 2.0),
    ],
    role: ModuleRole::Scene {
        create: |_| Box::new(Quiet),
        params: SceneParams {
            scene: 0,
            from: 1,
            position: 2,
            to: 3,
        },
    },
    panel: Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

struct Quiet;

impl Module for Quiet {
    fn process(&mut self, _: &ProcessContext<'_>, _: &mut PortIo<'_>) {}
}

/// The built-in modules, the test modules, and the stand-in.
fn registry() -> Arc<Registry> {
    let mut registry = Registry::new();
    kudelma_modules::register_all(&mut registry).unwrap();
    test_modules::register(&mut registry).unwrap();
    registry.register(&SCENE).unwrap();
    Arc::new(registry)
}

/// A Scene that holds a level and a choice, and a second one that is new.
const FLAT: &str = r#"Patch(
    version: 1,
    metadata: Metadata(name: "Two parts"),
    modules: [
        (id: 1, kind: "core.filter.ladder@1"),
        (id: 2, kind: "test.scene@1"),
        (id: 3, kind: "test.scene@1"),
        (id: 5, kind: "core.clock.transport@1"),
    ],
    scenes: [
        (module: 2, names: ["Quiet verse", ""], controls: [
            (target: (1, "cutoff"), values: [400.0, 2500.5], curve: Some("Slow start")),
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
                (id: 2, kind: "test.scene@1"),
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
        (id: 4, kind: "test.scene@1"),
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
    let EngineParts { mut controller, .. } = create_engine(registry(), EngineConfig::default());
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

/// A control with no curve of its own writes none, so a file from before the
/// curves saves as it was. A name that is no curve is refused.
#[test]
fn only_a_curve_of_its_own_is_saved() {
    let (_, controller, _) = load(FLAT);
    let text = Patch::from_graph("Two parts", controller.graph()).to_ron().unwrap();
    assert_eq!(text.matches("curve:").count(), 1, "{text}");
    assert!(text.contains("Slow start"), "{text}");
    let bad = Patch::from_ron(&FLAT.replace("Slow start", "Slow middle")).unwrap();
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
    let error = bad.load_with_ids(&mut parts.controller, &mut FlatIds::new());
    let error = error.unwrap_err().to_string();
    assert!(error.contains("Slow middle"), "{error}");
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
        (id(&[7, 2]), param!(SCENE, "scene").index()),
    ] {
        assert_eq!(graph.midi_followers(module, param).len(), 2, "{module} {param}");
    }
}

/// A control of a module that this build does not have keeps its place and
/// its values, a choice by its name, and so does an unknown Scene module.
#[test]
fn missing_modules_keep_their_scenes() {
    let line = |id: u32, kind: &str| format!("(id: {id}, kind: \"{kind}\")");
    for (id, known, missing) in [(1, &filter::LADDER, "other.filter.odd@3"), (2, &SCENE, "other.scene@9")] {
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
        let mut parts = create_engine(registry(), EngineConfig::default());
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
    let (definition, _) = crate::SubPatch::from_patch(&patch, &registry(), None);
    assert_eq!(definition.scenes, patch.scenes);
    let back = Patch::from_definition(&definition, &Default::default());
    assert_eq!(back.scenes, patch.scenes);
    assert_eq!(back.scenes[0].controls[1].values[0], SavedValue::from("12 dB"));
}

/// A control on the part of a slot goes to the new part of a swap, with its
/// values. A part without that control takes it out, and the swap names it.
#[test]
fn a_swap_moves_the_controls_of_a_part() {
    let text = r#"Patch(
        version: 1,
        metadata: Metadata(name: "Slot"),
        modules: [(id: 1, kind: "core.mod.lfo@1"), (id: 2, kind: "test.scene@1")],
        scenes: [(module: 2, names: ["", ""], controls: [(target: (1, "rate"), values: [1.0, 2.0])])],
    )"#;
    let constant = r#"Patch(
        version: 1,
        metadata: Metadata(name: "Constant"),
        roles: ["core.role.modulator@1"],
        modules: [
            (id: 1, kind: "core.math.constant@1"),
            (id: 2, kind: "core.struct.output@1", label: Some("out")),
        ],
        cables: [(from: (1, "out"), to: (2, "in"))],
    )"#;
    let (_, mut controller, mut hierarchy) = load(text);
    let id = |hierarchy: &Hierarchy, tile| hierarchy.id_at(&ModulePath::root(), tile).unwrap();
    let (part, scene) = (id(&hierarchy, 1), id(&hierarchy, 2));
    let slot = hierarchy.make_slot(controller.graph(), part, &kudelma_core::roles::MODULATOR);
    let slot = slot.unwrap().slot;
    hierarchy.sync(&mut controller).unwrap();
    let swapped = hierarchy
        .swap_to_module(
            &mut controller,
            &|_| Default::default(),
            slot,
            &test_modules::MODULATOR.kind(),
        )
        .unwrap();
    hierarchy.sync(&mut controller).unwrap();
    let controls = |controller: &Controller| controller.graph().scenes(scene).unwrap().controls.clone();
    let moved = controls(&controller);
    assert_eq!((moved.len(), moved[0].target), (1, swapped.part));
    assert_eq!(moved[0].values, [1.0.into(), 2.0.into()]);
    assert!(swapped.removed.is_empty(), "{:?}", swapped.removed);

    let constant = Patch::from_ron(constant).unwrap();
    let again = hierarchy
        .swap_to_subpatch(&mut controller, &|_| Default::default(), slot, &constant, None)
        .unwrap();
    assert_eq!(again.removed, ["Rate (in a Scene)"]);
    assert!(controls(&controller).is_empty());
}

/// A Scene module that this build does not have keeps the values of "Now" too.
/// Nothing here knows whether an end of its bar is "Now".
#[test]
fn a_missing_scene_keeps_the_values_of_now() {
    let known = format!("(id: 2, kind: \"{}\")", SCENE.kind());
    let text = FLAT
        .replace(&known, "(id: 2, kind: \"other.scene@9\")")
        .replace(r#"Some("Slow start"))"#, r#"Some("Slow start"), now: Some(700.0))"#)
        .replace(r#""24 dB"])"#, r#""24 dB"], now: Some("24 dB"))"#);
    assert_eq!(text.matches("now:").count(), 2, "{text}");
    let (patch, controller, hierarchy) = load(&text);
    saves_the_same(&patch, &controller, &hierarchy);
}
