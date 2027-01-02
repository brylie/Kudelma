//! The knobs of the acoustic modules, turned while something else moves them too.

use kudelma_core::{
    Controller, EngineConfig, EngineParts, ModuleDescriptor, ModuleId, OutputSafety, create_engine, input, output,
    param,
};
use kudelma_modules::{acoustic, io, lfo::LFO, register_all, test_modules};
use std::sync::Arc;

/// Samples from the start of the note to the turn, and from there to the end.
const BEFORE: usize = 12_000;
const AFTER: usize = 4800;

/// A source that stands still at `level`.
fn steady(controller: &mut Controller, level: f32) -> ModuleId {
    let source = controller.add_module(&test_modules::LINEAR).unwrap();
    controller
        .set(source, param!(test_modules::LINEAR, "level"), level)
        .unwrap();
    source
}

/// Plays `frames` samples and gives the left side.
fn render(parts: &mut EngineParts, frames: usize) -> Vec<f32> {
    let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
    for (left, right) in left.chunks_mut(64).zip(right.chunks_mut(64)) {
        parts.engine.process(left, right);
    }
    left
}

/// The largest bend between three samples: a click is a sharp one.
fn bend(sound: &[f32]) -> f32 {
    sound
        .windows(3)
        .map(|x| (x[0] - 2.0 * x[1] + x[2]).abs())
        .fold(0.0, f32::max)
}

/// The largest bend after the knob at `index` goes from `from` to `to` in a held note
/// of `descriptor`, while the knob is modulated too.
fn turned(descriptor: &'static ModuleDescriptor, index: usize, from: f32, to: f32) -> f32 {
    let mut registry = kudelma_core::Registry::new();
    register_all(&mut registry).expect("built-ins");
    test_modules::register(&mut registry).expect("test modules");
    let config = EngineConfig {
        output_safety: OutputSafety::Off,
        ..EngineConfig::with_sample_rate(48_000.0)
    };
    let mut parts = create_engine(Arc::new(registry), config);
    let knob = descriptor.param_keys().nth(index).expect("a parameter");
    #[expect(clippy::disallowed_methods, reason = "the module is one of a list")]
    let (gate, out) = (descriptor.input_key("gate"), descriptor.output_key("out"));
    let controller = &mut parts.controller;
    let module = controller.add_module(descriptor).unwrap();
    controller.set(module, knob, from).unwrap();
    let (up, still) = (steady(controller, 1.0), steady(controller, 0.0));
    let level = output!(test_modules::LINEAR, "out");
    controller.connect_ports(up, level, module, gate).unwrap();
    controller.assign(still, level, module, knob, 0.1).unwrap();
    let audio = controller.add_module(&io::AUDIO_OUT).unwrap();
    controller
        .connect_ports(module, out, audio, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    controller.commit().unwrap();
    let _ = render(&mut parts, BEFORE);
    parts.controller.set(module, knob, to).unwrap();
    bend(&render(&mut parts, AFTER))
}

/// Modules with a tone to hear a click in, as one list for each family.
type Family = &'static [&'static ModuleDescriptor];

/// Struck bars and bells.
const BARS_AND_BELLS: Family = &[
    &acoustic::BARS,
    &acoustic::BELLS,
    &acoustic::MARIMBA,
    &acoustic::XYLOPHONE,
    &acoustic::VIBRAPHONE,
    &acoustic::GLOCKENSPIEL,
    &acoustic::TUBULAR_BELLS,
    &acoustic::HAND_CHIMES,
    &acoustic::TUBULAR_GLOCKENSPIEL,
    &acoustic::BALAFON,
];

/// Plucked strings.
const PLUCKED: Family = &[
    &acoustic::PLUCKED_STRING,
    &acoustic::NYLON_GUITAR,
    &acoustic::STEEL_GUITAR,
    &acoustic::HARP,
    &acoustic::LUTE,
    &acoustic::KOTO,
    &acoustic::KORA,
];

/// Drums with a tone.
const DRUMS: Family = &[
    &acoustic::KICK,
    &acoustic::SNARE,
    &acoustic::TOM,
    &acoustic::RIM,
    &acoustic::BASS_DRUM,
    &acoustic::TIMPANI,
    &acoustic::FRAME_DRUM,
    &acoustic::HAND_DRUM,
    &acoustic::DJEMBE,
    &acoustic::BONGO,
    &acoustic::TABLA,
];

/// The clap, the hat, and the cymbals.
const CLAP_AND_CYMBALS: Family = &[&acoustic::CLAP, &acoustic::HAT, &acoustic::CRASH, &acoustic::RIDE];

/// Short strokes on wood and metal.
const WOOD_AND_METAL: Family = &[
    &acoustic::AGOGO,
    &acoustic::COWBELL,
    &acoustic::CLAVES,
    &acoustic::WOODBLOCK,
];

/// Bowed strings.
const BOWED: Family = &[
    &acoustic::BOWED_STRING,
    &acoustic::VIOLIN,
    &acoustic::VIOLA,
    &acoustic::CELLO,
    &acoustic::DOUBLE_BASS,
    &acoustic::VIOLA_DA_GAMBA,
    &acoustic::ERHU,
    &acoustic::STRING_SECTION,
];

kudelma_test::in_cases!(
    /// A modulated knob that is turned as far as it goes makes no click, on each module
    /// that has a tone to hear it in. The shaker and the snare's wires are noise.
    a_modulated_knob_makes_no_click,
    |family: Family| {
        let seen = check_turns(family);
        assert!(seen > 10, "only {seen} knobs glide");
    },
    {
        bars_and_bells = BARS_AND_BELLS,
        plucked = PLUCKED,
        drums = DRUMS,
        clap_and_cymbals = CLAP_AND_CYMBALS,
        wood_and_metal = WOOD_AND_METAL,
        bowed = BOWED,
    }
);

/// Exercise every continuous wind control. This includes the slide and
/// the pressure that can close a reed, but not the next attack's vent.
#[test]
fn the_wind_players_glide_without_a_click() {
    let seen = check_turns(&[
        &acoustic::BASSOON,
        &acoustic::BASS_CLARINET,
        &acoustic::CLARINET,
        &acoustic::DUDUK,
        &acoustic::FLUTE,
        &acoustic::HORN,
        &acoustic::OBOE,
        &acoustic::OCARINA,
        &acoustic::PAN_FLUTE,
        &acoustic::PICCOLO,
        &acoustic::SOPRANO_RECORDER,
        &acoustic::TROMBONE,
        &acoustic::TRUMPET,
        &acoustic::TUBA,
        &acoustic::SOPRANO_SAX,
        &acoustic::ALTO_SAX,
        &acoustic::TENOR_SAX,
        &acoustic::BARITONE_SAX,
    ]);
    assert_eq!(seen, 87);
}

/// Compare each turn against the curvature of the note at rest.
fn check_turns(descriptors: &[&'static ModuleDescriptor]) -> usize {
    let mut seen = 0;
    for &descriptor in descriptors {
        for (index, spec) in descriptor.params.iter().enumerate() {
            if spec.options.smooth_seconds == 0.0 {
                continue;
            }
            seen += 1;
            for (from, to) in [(spec.default, spec.min), (spec.default, spec.max)] {
                let mut still = turned(descriptor, index, from, from).max(turned(descriptor, index, to, to));
                if spec.name == "pressure" && to > 1.0 {
                    // A reed shuts at the high end. On the way there
                    // the wave has sharper bends than at either end.
                    // Include the same note held halfway to closure.
                    let middle = (from + to) * 0.5;
                    still = still.max(turned(descriptor, index, middle, middle));
                }
                let moved = turned(descriptor, index, from, to);
                assert!(
                    moved < 1.5 * still + 1e-3,
                    "{} {} to {to}: {moved}, not {still}",
                    descriptor.id,
                    spec.name
                );
            }
        }
    }
    seen
}

/// A second of a bowed module from `gate`, `arm` in hertz (0 for a still one), and an LFO
/// of `rate` hertz at full depth on Seed.
fn with_moving_seed(descriptor: &'static ModuleDescriptor, gate: f32, arm: f32, rate: f32) -> Vec<f32> {
    with_seed(descriptor, 30_000.0, gate, arm, rate)
}

/// The same, with the Seed at `at` before the LFO moves it.
fn with_seed(descriptor: &'static ModuleDescriptor, at: f32, gate: f32, arm: f32, rate: f32) -> Vec<f32> {
    let mut registry = kudelma_core::Registry::new();
    register_all(&mut registry).expect("built-ins");
    test_modules::register(&mut registry).expect("test modules");
    let config = EngineConfig {
        output_safety: OutputSafety::Off,
        ..EngineConfig::with_sample_rate(48_000.0)
    };
    let mut parts = create_engine(Arc::new(registry), config);
    #[expect(clippy::disallowed_methods, reason = "the module is one of a list")]
    let (gate_in, arm_in, out, seed) = (
        descriptor.input_key("gate"),
        descriptor.input_key("arm"),
        descriptor.output_key("out"),
        descriptor.param_key("seed"),
    );
    let controller = &mut parts.controller;
    let module = controller.add_module(descriptor).unwrap();
    controller.set(module, seed, at).unwrap();
    let up = steady(controller, gate);
    controller
        .connect_ports(up, output!(test_modules::LINEAR, "out"), module, gate_in)
        .unwrap();
    let lfo = |controller: &mut Controller, rate: f32| {
        let lfo = controller.add_module(&LFO).unwrap();
        controller.set(lfo, param!(LFO, "rate"), rate).unwrap();
        lfo
    };
    if arm > 0.0 {
        let arm = lfo(controller, arm);
        controller
            .connect_ports(arm, output!(LFO, "out"), module, arm_in)
            .unwrap();
    }
    let moving = lfo(controller, rate);
    controller
        .assign(moving, output!(LFO, "out"), module, seed, 1.0)
        .unwrap();
    let audio = controller.add_module(&io::AUDIO_OUT).unwrap();
    controller
        .connect_ports(module, out, audio, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    controller.commit().unwrap();
    render(&mut parts, 48_000)
}

/// An LFO on Seed leaves the sound whole. A held note takes one Seed, at its start, so it
/// sounds the same to the last bit whether the LFO goes on from there fast or slowly.
/// With the arm alone, each stroke takes one, with no click, and as loud as strokes with
/// a Seed that stays are. Other Seeds are other players, who are not all as loud, so the
/// level is held against that of several Seeds.
#[test]
fn a_moving_seed_leaves_the_sound_whole() {
    let size = |sound: &[f32]| (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt();
    for descriptor in [&acoustic::BOWED_STRING, &acoustic::STRING_SECTION] {
        let id = descriptor.id;
        let held = with_moving_seed(descriptor, 1.0, 0.0, 1.0);
        assert!(size(&held) > 0.02, "{id}: {}", size(&held));
        assert!(held == with_moving_seed(descriptor, 1.0, 0.0, 0.01), "{id}");
        // A slow LFO moves the Seed too, from stroke to stroke, but hardly within one.
        let still = with_moving_seed(descriptor, 0.0, 2.0, 0.01);
        let stay = [5_000.0, 15_000.0, 30_000.0, 45_000.0, 60_000.0]
            .map(|at| size(&with_seed(descriptor, at, 0.0, 2.0, 0.01)));
        let (quietest, loudest) = (
            stay.into_iter().fold(f32::MAX, f32::min),
            stay.into_iter().fold(0.0, f32::max),
        );
        for rate in [1.0, 7.0] {
            let moving = with_moving_seed(descriptor, 0.0, 2.0, rate);
            assert!(moving != still, "{id}: {rate} Hz picks nothing new");
            let level = size(&moving);
            assert!(
                (0.7 * quietest..1.4 * loudest).contains(&level),
                "{id} at {rate} Hz: {level}, not from {quietest} to {loudest}"
            );
            assert!(
                bend(&moving) < 1.5 * bend(&still),
                "{id} at {rate} Hz: {} {}",
                bend(&moving),
                bend(&still)
            );
        }
    }
}
