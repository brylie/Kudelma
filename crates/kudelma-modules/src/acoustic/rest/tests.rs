//! Rest against its rule (polyphony.md, rule 34), in each kind of instrument.

use super::{Rest, SILENT};
use crate::acoustic::playing::{RATE, held, make, size};
use crate::acoustic::{self as all, STILL, STRING_SECTION, VIBRAPHONE, VIOLIN};
use kudelma_core::testing::run;
use kudelma_core::{Module, ModuleDescriptor};
use kudelma_dsp::bowed::Technique;
use kudelma_test::in_cases;

/// Samples in `seconds`.
fn samples(seconds: f32) -> usize {
    (seconds * RATE) as usize
}

/// The index of a control by its name.
fn control(d: &ModuleDescriptor, name: &str) -> usize {
    d.params.iter().position(|spec| spec.name == name).expect("a control")
}

/// Every output of `d`'s `module` while `gate` plays one note and the input `also`,
/// by its name, has a cable. Plays blocks of `block` samples.
fn outputs(
    d: &ModuleDescriptor,
    module: &mut dyn Module,
    block: usize,
    gate: &[f32],
    also: Option<(&str, &[f32])>,
) -> Vec<Vec<f32>> {
    let frames = gate.len();
    let (note, full, none) = (vec![0.1; frames], vec![1.0; frames], vec![0.0; frames]);
    let inputs: Vec<(&[f32], bool)> = d
        .inputs
        .iter()
        .map(|port| match port.name {
            "gate" => (gate, true),
            "pitch" => (&note[..], true),
            "velocity" => (&full[..], true),
            name => also
                .filter(|also| also.0 == name)
                .map_or((&none[..], false), |also| (also.1, true)),
        })
        .collect();
    let connected: Vec<bool> = inputs.iter().map(|input| input.1).collect();
    let mut outs = vec![vec![0.0; frames]; d.outputs.len()];
    for start in (0..frames).step_by(block) {
        let end = (start + block).min(frames);
        let parts: Vec<&[f32]> = inputs.iter().map(|input| &input.0[start..end]).collect();
        let mut slices: Vec<&mut [f32]> = outs.iter_mut().map(|out| &mut out[start..end]).collect();
        run(module, RATE, &parts, &connected, &mut slices, &[]);
    }
    outs
}

/// The first output, in blocks of 512 samples.
fn sound(d: &ModuleDescriptor, module: &mut dyn Module, gate: &[f32]) -> Vec<f32> {
    outputs(d, module, 512, gate, None).swap_remove(0)
}

/// Silence, and then a key that is down for a tenth of `after` seconds.
fn late(silence: f32, after: f32) -> Vec<f32> {
    let mut gate = vec![0.0; samples(silence)];
    gate.extend(held(samples(0.1 * after), samples(after)));
    gate
}

/// The settings of `d` that let a note end soon, where it has them.
fn short(d: &ModuleDescriptor) -> Vec<(usize, f32)> {
    (0..)
        .zip(d.params)
        .filter(|(_, spec)| ["let_ring", "ring"].contains(&spec.name))
        .map(|(index, spec)| (index, spec.min))
        .collect()
}

/// One of each kind of instrument that rests.
fn kinds() -> [&'static ModuleDescriptor; 9] {
    [
        &STRING_SECTION,
        &VIOLIN,
        &all::TRUMPET,
        &all::FLUTE,
        &all::ALTO_SAX,
        &all::HARP,
        &all::BARS,
        &all::BELLS,
        &all::MARIMBA,
    ]
}

/// Half a second of silence, with no key down, and not less.
#[test]
fn it_waits_for_half_a_second_of_silence() {
    let mut rest = Rest::new(1000.0);
    for _ in 0..499 {
        rest.hear(SILENT, false);
    }
    assert!(!rest.is_on());
    rest.hear(2.0 * SILENT, false);
    for _ in 0..499 {
        rest.hear(-SILENT, false);
    }
    assert!(!rest.is_on(), "a louder sample starts the wait again");
    rest.hear(0.0, false);
    assert!(rest.is_on());
    rest.hear(0.0, true);
    assert!(!rest.is_on(), "a key that is down keeps it awake");
}

/// A released note fades under -140 dB, and within 0.75 s the voice plays exact
/// zero. The next note is as loud as the first.
#[test]
fn a_note_that_rang_out_ends() {
    for d in kinds() {
        let mut module = make(d, &short(d));
        let first = sound(d, &mut *module, &held(samples(0.1), samples(7.0)));
        let heard = first.iter().rposition(|x| x.abs() > SILENT).expect("a sound");
        let over = &first[heard + 1 + samples(0.75)..];
        assert!(over.len() > samples(0.5), "{}: {heard}", d.id);
        assert!(over.iter().all(|&x| x == 0.0), "{} goes on", d.id);
        // A swing that has stopped is not shown as one that goes on.
        let mut shown = vec![1.0; d.displays.len()];
        module.displays(&mut shown);
        let swing = d.displays.iter().position(|spec| spec.name == "swing");
        assert!(swing.is_none_or(|swing| shown[swing] < STILL), "{}: {shown:?}", d.id);
        let second = sound(d, &mut *module, &held(samples(0.1), samples(0.3)));
        let ratio = size(&second) / size(&first[..second.len()]);
        assert!((0.6..1.6).contains(&ratio), "{}: {ratio}", d.id);
    }
}

/// A voice goes to rest and wakes on its own samples, so every block size gives the
/// same bits at every output.
#[test]
fn rest_is_the_same_at_every_block_size() {
    let gate = late(0.8007, 0.2);
    for d in kinds() {
        let whole = outputs(d, &mut *make(d, &[]), 512, &gate, None);
        for block in [1, 77] {
            let parts = outputs(d, &mut *make(d, &[]), block, &gate, None);
            assert!(whole == parts, "{} at {block}", d.id);
        }
    }
}

/// Players who are added while a section rests sit down before the next note, also
/// where nobody is late and a finger plucks: all of them play it.
#[test]
fn players_who_join_at_rest_play_the_next_note() {
    let d = &STRING_SECTION;
    let plucks = Technique::ALL.iter().position(|&t| t == Technique::Pizzicato);
    let set = |players: f32| {
        make(
            d,
            &[
                (control(d, "players"), players),
                (control(d, "difference"), 0.0),
                (control(d, "technique"), plucks.expect("a pluck") as f32),
            ],
        )
    };
    let (silence, note) = (vec![0.0; samples(0.9)], held(samples(0.1), samples(0.3)));
    let mut joined = set(0.0);
    sound(d, &mut *joined, &silence);
    joined.set_param(control(d, "players"), 5.0);
    sound(d, &mut *joined, &silence);
    let mut always = set(5.0);
    sound(d, &mut *always, &silence);
    sound(d, &mut *always, &silence);
    let ratio = size(&sound(d, &mut *joined, &note)) / size(&sound(d, &mut *always, &note));
    assert!((ratio - 1.0).abs() < 0.1, "{ratio}");
}

/// An arm that moves with no note wakes a bowed string that rests.
#[test]
fn an_arm_wakes_a_bowed_string() {
    for d in [&VIOLIN, &STRING_SECTION] {
        let gate = vec![0.0; samples(1.3)];
        let arm: Vec<f32> = (0..gate.len())
            .map(|i| (i.saturating_sub(samples(0.9)) as f32 / RATE * 2.0).min(1.0))
            .collect();
        let swung = outputs(d, &mut *make(d, &[]), 512, &gate, Some(("arm", &arm))).swap_remove(0);
        assert_eq!(size(&swung[..samples(0.9)]), 0.0, "{}", d.id);
        assert!(size(&swung[samples(1.0)..]) > 1e-3, "{}", d.id);
    }
}

/// With a cable in Lungs, Breath follows it also while no note plays.
#[test]
fn breath_follows_its_cable_with_no_note() {
    let d = &all::FLUTE;
    let breath = d.outputs.iter().position(|port| port.name == "breath").expect("Breath");
    let gate = vec![0.0; samples(0.9)];
    let lungs: Vec<f32> = (0..gate.len()).map(|i| 0.9 * i as f32 / gate.len() as f32).collect();
    let outs = outputs(d, &mut *make(d, &[]), 512, &gate, Some(("lungs", &lungs)));
    assert_eq!(outs[breath], lungs);
}

/// The motor of a Vibraphone turns while nothing sounds: a whole turn later a note
/// meets it at the same place, and half a turn later it does not.
#[test]
fn a_vibraphone_motor_turns_with_no_note() {
    let d = &VIBRAPHONE;
    let after = |silence: f32| {
        let params = [(control(d, "rate"), 4.0), (control(d, "depth"), 1.0)];
        sound(d, &mut *make(d, &params), &late(silence, 0.2)).split_off(samples(silence))
    };
    let apart = |a: &[f32], b: &[f32]| size(&a.iter().zip(b).map(|(a, b)| a - b).collect::<Vec<_>>());
    let (first, half, whole) = (after(0.5), after(0.625), after(0.75));
    assert!(apart(&first, &whole) < 0.01 * size(&first));
    assert!(apart(&first, &half) > 0.1 * size(&first));
}

/// The mean level of the first 80 ms of `N` notes with four seconds between them,
/// and how far the notes vary around it as a part of it. A control that is set again
/// and again to what it is keeps a voice awake. The other voice rests before each note.
fn starts<const N: usize>(d: &ModuleDescriptor, params: &[(usize, f32)], awake: bool) -> [f32; 2] {
    let mut module = make(d, params);
    let (index, value) = params.first().map_or((0, d.params[0].default), |&own| own);
    let levels = [(); N].map(|()| {
        let note = sound(d, &mut *module, &held(samples(0.1), samples(0.2)));
        let gap = vec![0.0; 2048];
        let mut last = Vec::new();
        for _ in 0..samples(4.0) / gap.len() {
            if awake {
                module.set_param(index, value);
            }
            last = sound(d, &mut *module, &gap);
        }
        assert!(awake || size(&last) == 0.0, "{} did not rest", d.id);
        size(&note[..samples(0.08)])
    });
    let mean = levels.iter().sum::<f32>() / levels.len() as f32;
    let apart: Vec<f32> = levels.iter().map(|level| level / mean - 1.0).collect();
    [mean, size(&apart)]
}

/// Notes after a rest start as loud as those of a voice that goes on running, and
/// still vary from one to the next, so a rest does not make a player mechanical.
fn starts_as_running<const N: usize>(d: &ModuleDescriptor, params: &[(usize, f32)]) {
    let ([rested, varies], [running, usual]) = (starts::<N>(d, params, false), starts::<N>(d, params, true));
    assert!((rested / running - 1.0).abs() < 0.05, "{}: {rested} {running}", d.id);
    assert!(varies >= 0.5 * usual, "{}: {varies} {usual}", d.id);
}

in_cases!(
    /// A note after a rest starts as the note of a voice that went on running.
    a_note_after_a_rest_starts_as_after_silence,
    |d| starts_as_running::<24>(d, &short(d)),
    {
        violin = &VIOLIN,
        trumpet = &all::TRUMPET,
        flute = &all::FLUTE,
        alto_sax = &all::ALTO_SAX,
        harp = &all::HARP,
        bars = &all::BARS,
        bells = &all::BELLS,
        marimba = &all::MARIMBA,
    }
);

/// A section in legato that leans fully, whose players are alike, so that two bows do
/// not drift in and out of step.
fn leans() -> [(usize, f32); 7] {
    let legato = Technique::ALL.iter().position(|&t| t == Technique::Legato);
    [
        ("lean", 1.0),
        ("instrument", 0.0),
        ("technique", legato.expect("legato") as f32),
        ("players", 0.0),
        ("difference", 0.0),
        ("wander", 0.0),
        ("vibrato", 0.0),
    ]
    .map(|(name, value)| (control(&STRING_SECTION, name), value))
}

/// So do the players of a section that leans fully, which hears how long the gap was.
#[test]
fn a_section_leans_after_a_rest() {
    starts_as_running::<8>(&STRING_SECTION, &leans());
}

/// A section counts the whole gap for its lean before it rests, also after a plain
/// stroke so short and high that it is silent at once. The next note is legato.
#[test]
fn a_section_counts_the_gap_before_it_rests() {
    let d = &STRING_SECTION;
    let technique = control(d, "technique");
    let leant = |awake: bool| {
        let mut module = make(d, &leans());
        module.set_param(control(d, "octave"), 2.0);
        module.set_param(technique, 0.0);
        sound(d, &mut *module, &held(1, 512));
        for _ in 0..samples(2.0) / 512 {
            if awake {
                module.set_param(technique, 0.0);
            }
            sound(d, &mut *module, &[0.0; 512]);
        }
        for (index, value) in leans() {
            module.set_param(index, value);
        }
        size(&sound(d, &mut *module, &vec![1.0; samples(0.08)]))
    };
    let ratio = leant(false) / leant(true);
    // One note differs by chance. With a third of the lean missing it is 1.7 times as loud.
    assert!((0.7..1.35).contains(&ratio), "{ratio}");
}
