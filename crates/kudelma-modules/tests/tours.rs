//! The tours in the patch library: one tune that goes round every instrument of a
//! module, a new one each bar. Their notes name the instruments in order, so
//! these tests check that order.

use crate::common;

use common::{SAMPLE_RATE, patch_path, render};
use kudelma_core::{EngineConfig, ModuleId, OutputSafety, ProbeKind, SavedValue, create_engine, output};
use kudelma_modules::{io, math};
use kudelma_patch::{Patch, PatchModule};

/// One tour: its file, its tempo, and its instruments in the order its notes
/// give.
struct Tour {
    file: &'static str,
    tempo: f32,
    instruments: &'static [&'static str],
}

/// Every tour in the library.
const TOURS: [Tour; 3] = [
    Tour {
        file: "six-bars-one-tune.ron",
        tempo: 88.0,
        instruments: &[
            "Marimba",
            "Xylophone",
            "Vibraphone",
            "Glockenspiel",
            "Celesta",
            "Kalimba",
        ],
    },
    Tour {
        file: "six-plucked-strings-one-tune.ron",
        tempo: 84.0,
        instruments: &["Nylon guitar", "Steel guitar", "Harp", "Lute", "Koto", "Kora"],
    },
    Tour {
        file: "six-bowed-strings-one-tune.ron",
        tempo: 72.0,
        instruments: &["Violin", "Viola", "Cello", "Double bass", "Viola da gamba", "Erhu"],
    },
];

/// The id given to a module a test adds.
const ADDED: u32 = 99;

/// The left channel of `patch`, output safety off.
fn play(patch: &Patch, frames: usize) -> Vec<f32> {
    let config = EngineConfig {
        output_safety: OutputSafety::Off,
        ..EngineConfig::with_sample_rate(SAMPLE_RATE)
    };
    let mut parts = create_engine(kudelma_modules::registry(), config);
    patch.load_into(&mut parts.controller).expect("the patch loads");
    render(&mut parts, frames, 512, &[]).0
}

/// The row of instruments is at its first value in the first bar, and moves up
/// by one instrument each bar, then starts again.
#[test]
fn the_row_moves_on_by_one_instrument_each_bar() {
    for tour in TOURS {
        let mut patch = common::load_patch(&patch_path(tour.file));
        let source = patch.modulation[0].source.clone();
        let out = patch
            .modules
            .iter()
            .find(|m| m.kind == io::AUDIO_OUT.kind())
            .expect("an Audio Out")
            .id;
        patch.cables.retain(|c| c.to.0 != out);
        patch.cables.push(kudelma_patch::PatchCable {
            from: source,
            to: (out, "in".to_string()),
        });
        let patch = common::upstream_of(patch, &[out]);
        let bar = 4.0 * 60.0 / tour.tempo * SAMPLE_RATE;
        let count = tour.instruments.len();
        let row = play(&patch, ((count as f32 + 1.0) * bar) as usize);
        for number in 0..=count {
            let now = row[((number as f32 + 0.5) * bar) as usize];
            let wanted = (number % count) as f32 / (count - 1) as f32;
            assert!(
                (now - wanted).abs() < 0.001,
                "{}, bar {}: {now}, not {wanted}",
                tour.file,
                number + 1
            );
        }
    }
}

/// Each value of the row plays what the instrument its notes name plays when it is
/// chosen by hand, sample for sample.
#[test]
fn each_value_of_the_row_is_the_instrument_the_notes_name() {
    let frames = SAMPLE_RATE as usize;
    for tour in TOURS {
        let patch = common::load_patch(&patch_path(tour.file));
        let target = patch.modulation[0].target.0;
        let last = (tour.instruments.len() - 1) as f32;
        for (number, &name) in tour.instruments.iter().enumerate() {
            let mut by_row = patch.clone();
            let mut value = PatchModule::new(ADDED, math::CONSTANT.kind());
            value
                .params
                .insert("value".to_string(), SavedValue::Number(number as f32 / last));
            by_row.modules.push(value);
            by_row.modulation[0].source = (ADDED, "out".to_string());

            let mut by_hand = patch.clone();
            by_hand.modulation.clear();
            let module = by_hand
                .modules
                .iter_mut()
                .find(|m| m.id == target)
                .expect("the instrument");
            module
                .params
                .insert("instrument".to_string(), SavedValue::Choice(name.to_string()));

            let sound = play(&by_row, frames);
            assert!(common::rms(&sound) > 0.001, "{}: {name} sounds", tour.file);
            assert!(sound == play(&by_hand, frames), "{}: {name}", tour.file);
        }
    }
}

/// The lanes that move once a bar in the showcase patches, by file and label, with
/// the tempo of the patch. Each shares its patch with parts that follow the
/// transport.
const ONCE_A_BAR: [(&str, &str, f32); 7] = [
    ("six-bars-one-tune.ron", "Which instrument", 88.0),
    ("six-plucked-strings-one-tune.ron", "Which instrument", 84.0),
    ("six-bowed-strings-one-tune.ron", "Which instrument", 72.0),
    ("pizzicato-and-bow.ron", "Roots", 76.0),
    ("pizzicato-and-bow.ron", "High line", 76.0),
    ("pocket-orchestra.ron", "Roots", 80.0),
    ("drum-draws-the-bow.ron", "Cello notes", 90.0),
];

/// Back to bar 1 while the patch plays, a lane that moves once a bar is at its first
/// step again, as the chords and the tune are, so the parts stay together.
#[test]
fn a_reset_takes_the_once_a_bar_lanes_back_to_the_start() {
    const BLOCK: usize = 512;
    for (file, label, tempo) in ONCE_A_BAR {
        let mut patch = common::load_patch(&patch_path(file));
        let id_of =
            |found: &dyn Fn(&PatchModule) -> bool| patch.modules.iter().find(|m| found(m)).expect("the module").id;
        let lane = id_of(&|m| m.label.as_deref() == Some(label));
        let out = id_of(&|m| m.kind == io::AUDIO_OUT.kind());
        patch.cables.retain(|c| c.to.0 != out);
        patch.cables.push(kudelma_patch::PatchCable {
            from: (lane, "value1".to_string()),
            to: (out, "in".to_string()),
        });
        let patch = common::upstream_of(patch, &[out]);
        let config = EngineConfig {
            output_safety: OutputSafety::Off,
            ..EngineConfig::with_sample_rate(SAMPLE_RATE)
        };
        let mut parts = create_engine(kudelma_modules::registry(), config);
        patch.load_into(&mut parts.controller).expect("the patch loads");
        let bar = (4.0 * 60.0 / tempo * SAMPLE_RATE) as usize;
        // In the third bar, where each lane is away from its first step.
        let reset = (5 * bar / 2).next_multiple_of(BLOCK);
        let row = common::render_with(&mut parts, reset + 2 * bar, BLOCK, &[], |start, parts| {
            if start == reset {
                parts.controller.reset_transport().expect("the reset is sent");
            }
        })
        .0;
        for after in [bar / 4, bar / 2, 5 * bar / 4] {
            assert_eq!(
                row[reset + after],
                row[after],
                "{file}, {label}, {after} frames after the reset"
            );
        }
        assert!(
            row[bar / 2] != row[3 * bar / 2] || row[bar / 2] != row[reset - 1],
            "{file}, {label}: the lane moves"
        );
    }
}

/// The example of the Scene module starts for its chorus at bar 5, is there at bar 9,
/// and is back in the verse at bar 17. The change creeps in, and on the way back its
/// curve runs backwards.
#[test]
fn the_verse_opens_into_the_chorus_and_back() {
    let patch = common::load_patch(&patch_path("verse-and-chorus.ron"));
    let control = |name: &str| {
        let controls = &patch.scenes[0].controls;
        controls.iter().find(|c| c.target.1 == name).expect("a held control")
    };
    let (cutoff, kick) = (control("cutoff"), control("level2"));
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::with_sample_rate(SAMPLE_RATE));
    patch.load_into(&mut parts.controller).expect("the patch loads");
    let bar = (4.0 * 60.0 / 104.0 * SAMPLE_RATE) as usize;
    let mut played = 0;
    let mut reads = |bars: f32| {
        let until = (bars * bar as f32) as usize;
        render(&mut parts, until - played, 128, &[]);
        played = until;
        parts.controller.sync_midi();
        let read = |control: &kudelma_patch::PatchSceneControl| {
            let node = parts.controller.graph().node(ModuleId(control.target.0));
            let node = node.expect("the module");
            // By name, as the patch file has it.
            let index = node.descriptor.params.iter().position(|p| p.name == control.target.1);
            node.params[index.expect("the parameter")]
        };
        (read(cutoff), read(kick))
    };
    let verse = reads(3.9);
    assert_eq!(verse, (240.0, 0.0), "the verse");
    // Half of the time is a quarter of the way: Slow start. The knob of the cutoff
    // is logarithmic.
    let quarter = 240.0 * (4200.0_f32 / 240.0).powf(0.25);
    let half = reads(6.0);
    assert!((half.0 / quarter - 1.0).abs() < 0.02, "half of the time: {}", half.0);
    assert!(half.1 > 0.0 && half.1 < 0.9, "the kick comes in: {}", half.1);
    let chorus = reads(8.1);
    assert_eq!(chorus, (4200.0, 0.9), "the chorus");
    assert_eq!(reads(11.9), chorus, "the chorus stays");
    let back = reads(14.0);
    assert!((back.0 / quarter - 1.0).abs() < 0.02, "the way back: {}", back.0);
    assert_eq!(reads(16.1), verse, "back in the verse");
}

/// A library patch with scenes opens in its first scene: each control's own value is
/// the one the scene holds. With another value the way to the next scene starts from
/// there, and the way back does not end where the patch began.
#[test]
fn a_patch_with_scenes_opens_in_its_first() {
    let mut seen = 0;
    for entry in std::fs::read_dir(patch_path("")).expect("the library's folder") {
        let path = entry.expect("a folder entry").path();
        if path.extension().is_none_or(|e| e != "ron") {
            continue;
        }
        let patch = common::load_patch(&path);
        for control in patch.scenes.iter().flat_map(|scene| &scene.controls) {
            let (id, name) = &control.target;
            let module = patch.modules.iter().find(|m| m.id == *id).expect("the module");
            let own = module.params.get(name);
            assert_eq!(own, control.values.first(), "{}: {name} of {id}", path.display());
            seen += 1;
        }
    }
    assert!(seen > 0, "a library patch has scenes");
}

/// In the example of two parts that take turns, part A plays for four bars, then part
/// B for four, and then part A again, and never both: by the gates that go into the Play
/// of their tiles, and by the notes of the tune and the harp.
#[test]
fn the_two_parts_take_turns() {
    use kudelma_modules::logic::STATE_MACHINE;
    use kudelma_modules::seq::PHRASE_SEQUENCER;
    let patch = common::load_patch(&patch_path("two-parts-that-take-turns.ron"));
    let tiles = [
        ("Which part plays", output!(STATE_MACHINE, "state1")),
        ("Part A, tune", output!(PHRASE_SEQUENCER, "gate")),
        ("Which part plays", output!(STATE_MACHINE, "state2")),
        ("Part B, harp", output!(PHRASE_SEQUENCER, "gate")),
    ];
    let ids = tiles.map(|(label, _)| {
        let named = |module: &&PatchModule| module.label.as_deref() == Some(label);
        patch.modules.iter().find(named).expect(label).id
    });
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::with_sample_rate(SAMPLE_RATE));
    let patch = common::upstream_of(patch, &ids);
    patch.load_into(&mut parts.controller).expect("the patch loads");
    let probes: [_; 4] = std::array::from_fn(|tile| {
        let port = parts.controller.output(ModuleId(ids[tile]), tiles[tile].1).unwrap();
        parts.controller.add_probe(port, ProbeKind::Scope).unwrap()
    });
    parts.controller.commit().unwrap();
    let bar = f64::from(SAMPLE_RATE) * 4.0 * 60.0 / 104.0;
    let mut gates: [Vec<f32>; 4] = Default::default();
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    while (gates[0].len() as f64) < 11.0 * bar {
        parts.engine.process(&mut left, &mut right);
        for chunk in parts.telemetry.scope() {
            let tile = probes.iter().position(|&id| id == chunk.probe).unwrap();
            gates[tile].extend_from_slice(chunk.samples());
        }
    }
    // Whether each gate is high at some time between two bars. The few frames after a
    // line are for the logic that hands over.
    let plays = |from: f64, to: f64| {
        let span = (from * bar) as usize + 64..(to * bar) as usize - 64;
        gates
            .each_ref()
            .map(|gate| gate[span.clone()].iter().any(|&gate| gate > 0.5))
    };
    assert_eq!(plays(0.0, 4.0), [true, true, false, false], "part A");
    assert_eq!(plays(4.0, 8.0), [false, false, true, true], "part B");
    assert_eq!(plays(8.0, 11.0), [true, true, false, false], "part A again");
}
