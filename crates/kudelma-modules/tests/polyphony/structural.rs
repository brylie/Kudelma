//! Parameters that change the graph's shape, such as a voice count: who may set
//! them, and what an edit keeps in a running engine.

use super::*;

/// The controller refuses audio-thread modulation and MIDI mappings on structure.
#[test]
fn structural_parameters_refuse_live_targets() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let source = c.add_module(&test_modules::VOICES).unwrap();
    let error = c
        .assign(
            source,
            output!(test_modules::VOICES, "out"),
            source,
            param!(test_modules::VOICES, "voices"),
            0.5,
        )
        .unwrap_err();
    assert!(error.to_string().contains("voices"));
    let error = c
        .map_midi_param(
            MidiControl {
                channel: 0,
                controller: 12,
            },
            source,
            param!(test_modules::VOICES, "voices"),
        )
        .unwrap_err();
    assert!(error.to_string().contains("changes the graph"));
}

/// A shortage of copy slots leaves the old values, report, and sound in place.
#[test]
fn a_failed_structural_edit_preserves_the_running_graph() {
    let mut parts = engine_with(EngineConfig {
        max_modules: 4,
        output_safety: OutputSafety::Off,
        ..EngineConfig::default()
    });
    let c = &mut parts.controller;
    let source = c.add_module(&test_modules::VOICES).unwrap();
    let add = c.add_module(&math::ADD).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.connect_ports(
        source,
        output!(test_modules::VOICES, "out"),
        add,
        input!(math::ADD, "a"),
    )
    .unwrap();
    c.connect_ports(add, output!(math::ADD, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    let before = render(&mut parts);
    assert!(
        parts
            .controller
            .set(source, param!(test_modules::VOICES, "voices"), 8.0)
            .is_err()
    );
    let node = parts.controller.graph().node(source).unwrap();
    assert_eq!(node.params[param!(test_modules::VOICES, "voices").index()], 1.0);
    assert_eq!(
        parts.controller.last_report().width(
            parts
                .controller
                .output(source, output!(test_modules::VOICES, "out"))
                .unwrap()
        ),
        Width::MONO
    );
    assert_eq!(render(&mut parts), before);
}

/// Queue pressure rejects a structural edit before changing graph values or schedule.
#[test]
fn a_full_command_queue_preserves_structural_values() {
    let mut parts = engine_with(EngineConfig {
        command_capacity: 4,
        output_safety: OutputSafety::Off,
        ..EngineConfig::default()
    });
    let c = &mut parts.controller;
    let source = c.add_module(&test_modules::VOICES).unwrap();
    let add = c.add_module(&math::ADD).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.connect_ports(
        source,
        output!(test_modules::VOICES, "out"),
        add,
        input!(math::ADD, "a"),
    )
    .unwrap();
    c.connect_ports(add, output!(math::ADD, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    let before = render(&mut parts);
    assert!(matches!(
        parts
            .controller
            .set(source, param!(test_modules::VOICES, "voices"), 8.0),
        Err(kudelma_core::KudelmaError::QueueFull)
    ));
    assert_eq!(parts.controller.graph().node(source).unwrap().params[0], 1.0);
    assert_eq!(render(&mut parts), before);
}

/// Invalid saved mappings are refused with their controller and parameter named.
#[test]
fn a_patch_mapping_a_structural_parameter_is_refused() {
    let patch = kudelma_patch::Patch::from_ron(
        r#"Patch(version: 1,
        modules: [(id: 1, kind: "test.voices@1")],
        midi: [(target: (1, "voices"), channel: 0, controller: 12)])"#,
    )
    .unwrap();
    let mut parts = engine();
    let message = patch.load_into(&mut parts.controller).unwrap_err().to_string();
    assert!(message.contains("CC 12") && message.contains("voices"), "{message}");
}

/// Stores a structural integer so its callback delivery can be observed in audio.
#[derive(Debug)]
struct StructuralMirror {
    enabled: bool,
}

/// A structural parameter need not be named voices to reach an existing instance.
static STRUCTURAL_MIRROR: kudelma_core::ModuleDescriptor = kudelma_core::ModuleDescriptor {
    id: "test.structural-mirror",
    name: "Structural test mirror",
    inputs: &[],
    outputs: &[kudelma_core::PortSpec {
        channels: kudelma_core::Channels::PerChannel,
        ..test_modules::VOICES.outputs[0]
    }],
    params: &[kudelma_core::ParamSpec {
        name: "enabled",
        label: "Enabled",
        description: "A structural integer value.",
        min: 0.0,
        max: 1.0,
        default: 0.0,
        unit: "",
        options: kudelma_core::ParamOptions::DEFAULT,
    }
    .integer()
    .shapes_graph()],
    panel: kudelma_core::Panel::EMPTY,
    role: kudelma_core::ModuleRole::Dsp(|_| Box::new(StructuralMirror { enabled: false })),
    ..test_modules::VOICES
};

impl StructuralMirror {
    const ENABLED: usize = param_index!(STRUCTURAL_MIRROR, "enabled");
    const SIGNAL_OUT: usize = output_index!(STRUCTURAL_MIRROR, "out");
}

impl kudelma_core::Module for StructuralMirror {
    fn process(&mut self, _: &kudelma_core::ProcessContext<'_>, io: &mut kudelma_core::PortIo<'_>) {
        io.output(Self::SIGNAL_OUT).fill(if self.enabled { 1.0 } else { 0.0 });
    }
    fn set_param(&mut self, index: usize, value: f32) {
        if index == Self::ENABLED {
            self.enabled = value >= 0.5;
        }
    }
}

/// The schedule swap delivers a structural value to an already-running module.
#[test]
fn structural_values_reach_existing_instances_at_the_swap() {
    let mut registry = Registry::new();
    register_all(&mut registry).unwrap();
    registry.register(&STRUCTURAL_MIRROR).unwrap();
    let mut parts = create_engine(
        Arc::new(registry),
        EngineConfig {
            output_safety: OutputSafety::Off,
            ..EngineConfig::default()
        },
    );
    let source = parts.controller.add_module(&STRUCTURAL_MIRROR).unwrap();
    let out = parts.controller.add_module(&io::AUDIO_OUT).unwrap();
    parts
        .controller
        .connect_ports(
            source,
            output!(STRUCTURAL_MIRROR, "out"),
            out,
            input!(io::AUDIO_OUT, "in"),
        )
        .unwrap();
    parts.controller.commit().unwrap();
    assert_eq!(render(&mut parts), [0.0; 512]);
    parts
        .controller
        .set(source, param!(STRUCTURAL_MIRROR, "enabled"), 1.0)
        .unwrap();
    assert_eq!(render(&mut parts), [1.0; 512]);
}

/// A phase chain whose individual copies can be read without summing them.
fn phase_engine() -> (EngineParts, kudelma_core::ModuleId, kudelma_core::ModuleId) {
    let mut registry = Registry::new();
    register_all(&mut registry).unwrap();
    test_modules::register(&mut registry).unwrap();
    let mut parts = create_engine(
        Arc::new(registry),
        EngineConfig {
            output_safety: OutputSafety::Off,
            ..EngineConfig::default()
        },
    );
    let c = &mut parts.controller;
    let source = c.add_module(&test_modules::VOICES).unwrap();
    let phase = c.add_module(&phase::PHASE).unwrap();
    let split = c.add_module(&voice::SPLIT).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(source, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.connect_ports(
        source,
        output!(test_modules::VOICES, "out"),
        phase,
        input!(phase::PHASE, "pitch"),
    )
    .unwrap();
    c.connect_ports(phase, output!(phase::PHASE, "phase"), split, input!(voice::SPLIT, "in"))
        .unwrap();
    c.connect_ports(split, output!(voice::SPLIT, "out1"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    (parts, source, split)
}

/// Increasing width resets added voices while the original voice keeps its running phase.
#[test]
fn added_voices_start_reset_and_surviving_voices_keep_state() {
    let (mut playing, source, split) = phase_engine();
    let (mut reference, _, _) = phase_engine();
    assert_eq!(render(&mut playing), render(&mut reference));
    playing
        .controller
        .set(source, param!(test_modules::VOICES, "voices"), 8.0)
        .unwrap();
    playing
        .controller
        .set(split, param!(voice::SPLIT, "first"), 5.0)
        .unwrap();
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    #[cfg(debug_assertions)]
    assert_no_alloc::assert_no_alloc(|| playing.engine.process(&mut left, &mut right));
    #[cfg(not(debug_assertions))]
    playing.engine.process(&mut left, &mut right);
    assert_eq!(left[0], 0.0, "new voice 5 begins at reset phase");
    #[cfg(debug_assertions)]
    assert_no_alloc::assert_no_alloc(|| reference.engine.process(&mut left, &mut right));
    #[cfg(not(debug_assertions))]
    reference.engine.process(&mut left, &mut right);
    playing
        .controller
        .set(split, param!(voice::SPLIT, "first"), 1.0)
        .unwrap();
    let (mut actual, mut actual_right) = ([0.0; 512], [0.0; 512]);
    #[cfg(debug_assertions)]
    assert_no_alloc::assert_no_alloc(|| playing.engine.process(&mut actual, &mut actual_right));
    #[cfg(not(debug_assertions))]
    playing.engine.process(&mut actual, &mut actual_right);
    #[cfg(debug_assertions)]
    assert_no_alloc::assert_no_alloc(|| reference.engine.process(&mut left, &mut right));
    #[cfg(not(debug_assertions))]
    reference.engine.process(&mut left, &mut right);
    assert_eq!(actual, left, "voice 1 keeps the phase it had before the swap");
}

/// Shrinking returns every removed copy for reuse without freeing on the audio thread.
#[test]
fn removed_voice_copies_return_to_the_control_thread() {
    let mut parts = engine_with(EngineConfig {
        max_modules: 10,
        output_safety: OutputSafety::Off,
        ..EngineConfig::default()
    });
    let c = &mut parts.controller;
    let source = c.add_module(&test_modules::VOICES).unwrap();
    let add = c.add_module(&math::ADD).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.connect_ports(
        source,
        output!(test_modules::VOICES, "out"),
        add,
        input!(math::ADD, "a"),
    )
    .unwrap();
    c.connect_ports(add, output!(math::ADD, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    render(&mut parts);
    for count in [8.0, 4.0, 8.0, 1.0, 8.0] {
        parts
            .controller
            .set(source, param!(test_modules::VOICES, "voices"), count)
            .unwrap();
        let sum = (0..count as usize).map(|voice| 0.01 + voice as f32 * 0.01).sum::<f32>();
        assert_eq!(render(&mut parts), [sum; 512]);
        parts.controller.collect_garbage();
    }
}

/// Rounded unchanged counts send ordinary edits without compiling or swapping.
#[test]
fn unchanged_structural_values_do_not_swap_schedules() {
    use std::sync::atomic::Ordering;
    let mut parts = engine();
    let source = parts.controller.add_module(&test_modules::VOICES).unwrap();
    let out = parts.controller.add_module(&io::AUDIO_OUT).unwrap();
    parts
        .controller
        .connect_ports(
            source,
            output!(test_modules::VOICES, "out"),
            out,
            input!(io::AUDIO_OUT, "in"),
        )
        .unwrap();
    parts.controller.commit().unwrap();
    render(&mut parts);
    let revision = parts.controller.revision();
    let swaps = parts.controller.stats().schedule_swaps.load(Ordering::Relaxed);
    parts
        .controller
        .set_params(
            source,
            &[
                (param_index!(test_modules::VOICES, "voices"), 1.4),
                (param_index!(test_modules::VOICES, "value"), 0.02),
            ],
        )
        .unwrap();
    assert_eq!(render(&mut parts), [0.02; 512]);
    assert_eq!(parts.controller.revision(), revision);
    assert_eq!(parts.controller.stats().schedule_swaps.load(Ordering::Relaxed), swaps);
}

/// A hand-edited structural modulation error names the patch target before remapping.
#[test]
fn structural_modulation_errors_name_the_patch_target() {
    let patch = kudelma_patch::Patch::from_ron(
        r#"Patch(version: 1,
        modules: [(id: 1, kind: "test.linear@1"), (id: 7, kind: "test.voices@1")],
        modulation: [(source: (1, "out"), target: (7, "voices"), depth: 0.5)])"#,
    )
    .unwrap();
    let mut parts = engine();
    let flat = patch
        .flatten(parts.controller.registry(), &mut kudelma_patch::flatten::FlatIds::new())
        .unwrap();
    let error = flat
        .add_to(&mut parts.controller, &|id| kudelma_core::ModuleId(id.0 + 100))
        .unwrap_err();
    assert!(
        matches!(error, kudelma_patch::PatchError::StructuralModulationTarget {
        module: 7, ref param,
    } if param == "voices"),
        "{error}"
    );
}
