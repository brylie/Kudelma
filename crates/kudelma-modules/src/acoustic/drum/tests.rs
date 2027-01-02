//! Drum against its specification.

use super::*;
use crate::acoustic::playing::{self, bend, brightness, held, play, play_as, size};
use kudelma_core::signal::pitch;
use kudelma_core::testing::run;

const HEADS: &[&ModuleDescriptor] = &[
    &KICK,
    &SNARE,
    &TOM,
    &RIM,
    &BASS_DRUM,
    &TIMPANI,
    &FRAME_DRUM,
    &HAND_DRUM,
    &DJEMBE,
    &BONGO,
    &TABLA,
];

/// The module with these parameters set.
fn make(params: &[(usize, f32)]) -> Box<dyn Module> {
    playing::make(&TOM, params)
}

/// The pitch signal of a note in hertz.
fn signal(hz: f32) -> f32 {
    (hz / pitch::to_hz(0.0)).log2() / 10.0
}

/// One stroke on a drum tuned to `hz`, heard for `frames` samples.
fn hit(drum: &mut dyn Module, hz: f32, velocity: f32, frames: usize) -> Vec<f32> {
    let (pitch, velocity) = (vec![signal(hz); frames], vec![velocity; frames]);
    play(drum, 512, &[&pitch, &held(frames / 2, frames), &velocity], 1)
}

/// `frames` samples with nothing played.
fn rest(drum: &mut dyn Module, hz: f32, frames: usize) -> Vec<f32> {
    let still = vec![0.0; frames];
    play(drum, 512, &[&vec![signal(hz); frames], &still, &still], 1)
}

/// Velocity makes a stroke louder and brighter, and no velocity makes none.
#[test]
fn velocity_is_loudness_and_brightness() {
    let with = |velocity| hit(&mut *make(&[]), 110.0, velocity, 9600);
    let (hard, soft) = (with(1.0), with(0.3));
    assert!(size(&hard) > 2.0 * size(&soft) && size(&soft) > 0.0);
    assert!(brightness(&hard) > 1.02 * brightness(&soft));
    assert_eq!(size(&with(0.0)), 0.0);
}

/// A hard stroke starts above its note and settles on it, and Pitch drop at 0
/// leaves that out.
#[test]
fn a_hard_stroke_falls_to_its_note() {
    let early = |velocity, drop| {
        let sound = hit(
            &mut *make(&[(param_index!(TOM, "sweep"), drop)]),
            110.0,
            velocity,
            48_000,
        );
        let near = |part: &[f32]| {
            let found = kudelma_analysis::tone::partial_near(part, f64::from(playing::RATE), 110.0, 500.0).unwrap();
            kudelma_analysis::tone::cents(found, 110.0)
        };
        [near(&sound[..4800]), near(&sound[24_000..])]
    };
    let [starts, settles] = early(1.0, 1.0);
    assert!(starts > 60.0, "{starts}");
    assert!(settles.abs() < 5.0, "{settles}");
    assert!(early(0.2, 1.0)[0] < 0.25 * starts);
    assert!(early(1.0, 0.0)[0].abs() < 5.0);
}

/// A huge positive gate makes a real stroke. When the pitch overflows
/// in hertz the drum keeps its last note. Compare every sample, including
/// the part of the ring after the recovery check's settling time.
#[test]
fn the_snare_rings_like_an_ordinary_stroke_after_huge_inputs() {
    use kudelma_test::{EXTREME_FLIP, EXTREME_FRAMES, EXTREME_RENDER, EXTREME_SETTLE, EXTREME_START};

    let end = EXTREME_START + EXTREME_FRAMES;
    let input = |rest, first, second| {
        let mut cable = vec![rest; EXTREME_RENDER];
        cable[EXTREME_START..EXTREME_FLIP].fill(first);
        cable[EXTREME_FLIP..end].fill(second);
        cable
    };
    let stroke = |pitch: &[f32], gate: &[f32], velocity: &[f32]| {
        let mut drum = playing::make(&SNARE, &[]);
        play(&mut *drum, 512, &[pitch, gate, velocity], 1)
    };
    let high = f32::MAX;
    let note = input(0.0, 0.0, 0.0);
    let loud = input(1.0, 1.0, 1.0);
    let ordinary = stroke(&note, &input(0.0, 1.0, 1.0), &loud);
    assert!(size(&ordinary[end + EXTREME_SETTLE..]) > 0.0);
    let all = |a, b| {
        let pair = input(0.0, a, b);
        stroke(&pair, &pair, &input(1.0, a, b))
    };
    assert_eq!(all(high, high), ordinary);
    assert!(all(-high, -high).iter().all(|&x| x == 0.0));
    // Both falling pitches reach the lowest note the drum plays.
    let bent = stroke(&input(0.0, 0.0, -1.0), &input(0.0, 1.0, 0.0), &loud);
    assert_eq!(all(high, -high), bent);
}

/// A very soft stroke leaves the wires still, and a hard one throws them.
/// Wires at rest still damp the skin a little, so the test hears only what
/// they add in the highs: the second difference takes away the skin's low
/// tones.
#[test]
fn a_soft_stroke_does_not_rattle() {
    let rattle = |velocity| {
        let set = |snares| [(param_index!(SNARE, "noise"), snares)];
        let mut with = playing::make(&SNARE, &set(1.0));
        let sound = hit(&mut *with, 185.0, velocity, 4800);
        let without = hit(&mut *playing::make(&SNARE, &set(0.0)), 185.0, velocity, 4800);
        let wires: Vec<f32> = sound.iter().zip(without).map(|(a, b)| a - b).collect();
        let highs: Vec<f32> = wires.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect();
        size(&highs)
    };
    assert!(rattle(0.03) < 1e-5, "{}", rattle(0.03));
    assert!(rattle(1.0) > 1e-3, "{}", rattle(1.0));
}

/// The controls that wait for a stroke change nothing on a skin that rings
/// (drum.md, rule 2).
#[test]
fn some_controls_wait_for_the_stroke() {
    for (index, value) in [
        (param_index!(TOM, "hardness"), 1.0),
        (param_index!(TOM, "position"), 0.0),
    ] {
        // A random hand can push both strokes to maximum hardness.
        // Compare the knob settings at the same touch.
        let fixed = [(VARIATION, 0.0)];
        let (mut same, mut other) = (make(&fixed), make(&fixed));
        let _ = hit(&mut *same, 110.0, 1.0, 4800);
        let _ = hit(&mut *other, 110.0, 1.0, 4800);
        other.set_param(index, value);
        assert_eq!(rest(&mut *same, 110.0, 4800), rest(&mut *other, 110.0, 4800), "{index}");
        assert_ne!(
            hit(&mut *same, 110.0, 1.0, 4800),
            hit(&mut *other, 110.0, 1.0, 4800),
            "{index}"
        );
    }
}

/// The controls that act at once make no click when they jump while the skin
/// rings.
#[test]
fn a_jump_makes_no_click() {
    for descriptor in HEADS {
        let instrument = descriptor.name;
        for index in [
            param_index!(TOM, "sweep"),
            param_index!(BASS_DRUM, "ring"),
            param_index!(BASS_DRUM, "damp"),
        ] {
            let spec = &descriptor.params[index];
            for (from, to) in [(spec.min, spec.max), (spec.max, spec.min)] {
                let jumps = |moves: bool| {
                    // The wires are noise, and would hide a click.
                    let mut drum = playing::make(descriptor, &[(index, from)]);
                    if descriptor.id == SNARE.id {
                        drum.set_param(param_index!(SNARE, "noise"), 0.0);
                        drum.reset();
                    }
                    let _ = hit(&mut *drum, 110.0, 1.0, 4800);
                    if moves {
                        drum.set_param(index, to);
                    }
                    bend(&rest(&mut *drum, 110.0, 4800))
                };
                let (still, moved) = (jumps(false), jumps(true));
                assert!(
                    moved < 1.5 * still + 1e-3,
                    "{instrument} {} {from}: {moved}, not {still}",
                    spec.name
                );
            }
        }
    }
}

/// The wires make no click either. They are noise, so a jump is compared with the
/// noise before it and the noise it settles on.
#[test]
fn a_jump_of_the_wires_makes_no_click() {
    for index in [param_index!(SNARE, "noise"), param_index!(SNARE, "tension")] {
        let spec = &SNARE.params[index];
        for (from, to) in [(spec.min, spec.max), (spec.max, spec.min)] {
            let jumps = |from: f32, to: f32| {
                let mut drum = playing::make(&SNARE, &[(index, from)]);
                let _ = hit(&mut *drum, 185.0, 1.0, 1200);
                drum.set_param(index, to);
                bend(&rest(&mut *drum, 185.0, 4800))
            };
            let still = jumps(from, from).max(jumps(to, to));
            let moved = jumps(from, to);
            assert!(moved < 1.5 * still + 1e-3, "{} {from}: {moved}, not {still}", spec.name);
        }
    }
}

/// The same strokes give the same samples in any block size and on any run.
#[test]
fn any_block_size_plays_the_same() {
    let frames = 9600;
    let gate: Vec<f32> = (0..frames).map(|i| f32::from(u8::from(i % 1500 < 700))).collect();
    let pitch: Vec<f32> = (0..frames).map(|i| (i / 400) as f32 * 0.01 - 0.1).collect();
    let velocity = vec![0.8; frames];
    for descriptor in HEADS {
        let with = |block| {
            let mut drum = playing::make(descriptor, &[]);
            play(&mut *drum, block, &[&pitch, &gate, &velocity], 1)
        };
        let whole = with(512);
        assert_eq!(whole, with(1));
        assert_eq!(whole, with(77));
    }
}

/// Another copy that takes over the state goes on with the same samples, the
/// wires' noise too.
#[test]
fn a_copy_goes_on_with_the_stroke() {
    let mut first = playing::make(&SNARE, &[(SEED, 9.0)]);
    let _ = hit(&mut *first, 185.0, 1.0, 1200);
    let mut second = playing::make(&SNARE, &[]);
    assert!(second.copy_state_from(&*first));
    assert_eq!(rest(&mut *first, 185.0, 4800), rest(&mut *second, 185.0, 4800));
}

/// The seed picks the noise of the wires, and a reset plays it again.
#[test]
fn the_seed_picks_the_noise() {
    let with = |seed| playing::make(&SNARE, &[(SEED, seed)]);
    let mut drum = with(1.0);
    let first = hit(&mut *drum, 185.0, 1.0, 4800);
    assert_ne!(first, hit(&mut *with(2.0), 185.0, 1.0, 4800));
    drum.reset();
    assert_eq!(first, hit(&mut *drum, 185.0, 1.0, 4800));
}

/// Inputs that are no numbers leave the sound finite, and the next good stroke
/// plays.
#[test]
fn bad_inputs_do_not_stay() {
    let mut drum = make(&[]);
    let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::NAN];
    let sound = play(&mut *drum, 4, &[&bad, &[0.0, 1.0, 0.0, 1.0], &bad], 1);
    assert!(sound.iter().all(|x| x.is_finite()));
    let _ = rest(&mut *drum, 110.0, 512);
    let after = hit(&mut *drum, 110.0, 1.0, 4800);
    assert!(after.iter().all(|x| x.is_finite()) && size(&after) > 1e-3);
}

/// A second voice has noise in the wires of its own, from the same Seed.
#[test]
fn each_voice_has_its_own_noise() {
    let frames = 4800;
    let (low, up) = (vec![0.0; frames], vec![1.0; frames]);
    let inputs: [&[f32]; 3] = [&low, &up, &up];
    let voice = |voice| play_as(voice, &mut *playing::make(&SNARE, &[]), &inputs, 1);
    assert_eq!(voice(1), voice(1));
    assert_ne!(voice(1), voice(2));
}

/// Seed picks a different upper ring on the bass drum. Reset repeats it.
#[test]
fn the_bass_drum_repeats_its_seed() {
    let with = |seed| playing::make(&BASS_DRUM, &[(SEED, seed)]);
    let mut drum = with(1.0);
    let first = hit(&mut *drum, 40.0, 1.0, 4800);
    assert_ne!(first, hit(&mut *with(2.0), 40.0, 1.0, 4800));
    drum.reset();
    assert_eq!(first, hit(&mut *drum, 40.0, 1.0, 4800));
}

/// A bass drum roll keeps the noise and the modes together across an edit.
/// A hand can stop that same stroke after the swap.
#[test]
fn the_bass_drum_keeps_its_tail_across_an_edit() {
    let params = [(param_index!(BASS_DRUM, "ring"), 3.0)];
    let mut first = playing::make(&BASS_DRUM, &params);
    for strength in [1.0, 0.4, 0.8] {
        let _ = hit(&mut *first, 40.0, strength, 3600);
    }
    let mut second = playing::make(&BASS_DRUM, &params);
    assert!(second.copy_state_from(&*first));
    assert_eq!(rest(&mut *first, 40.0, 4800), rest(&mut *second, 40.0, 4800));
    second.set_param(param_index!(BASS_DRUM, "damp"), 1.0);
    let open = rest(&mut *first, 40.0, 12_000);
    let stopped = rest(&mut *second, 40.0, 12_000);
    assert!(size(&stopped[9600..]) < 0.01 * size(&open[9600..]));
}

/// After a reset the module plays as a new one does, on the note it starts with.
#[test]
fn a_reset_forgets_the_note() {
    let mut drum = make(&[]);
    let _ = hit(&mut *drum, 300.0, 1.0, 4800);
    drum.reset();
    let mut new = make(&[]);

    assert_eq!(hit(&mut *drum, 90.0, 1.0, 4800), hit(&mut *new, 90.0, 1.0, 4800));
}

/// At Variation 0 two strokes with the same velocity are the same. Above 0
/// they differ, and the same seed repeats the difference (drum.md, rule 11).
#[test]
fn variation_is_a_repeatable_hand() {
    let two = |variation: f32| {
        let mut drum = playing::make(&SNARE, &[(VARIATION, variation), (param_index!(SNARE, "noise"), 0.0)]);
        let first = hit(&mut *drum, 185.0, 0.8, 9600);
        let _ = rest(&mut *drum, 185.0, 48_000);
        (first, hit(&mut *drum, 185.0, 0.8, 9600))
    };
    let (a, b) = two(0.0);
    let close = a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-4);
    assert!(close, "at 0 the second stroke differs");
    let (a, b) = two(1.0);
    assert_ne!(a, b);
    assert_eq!((a, b), two(1.0));
}

/// Play with normal tuning and a held gate. The optional cable drives Hat.
fn render(d: &ModuleDescriptor, params: &[(usize, f32)], open: Option<&[f32]>) -> Vec<f32> {
    let full = vec![1.0; 12000];
    strokes(d, params, open, &full, &full)
}

/// Play a sequence at the instrument's own tuning.
fn strokes(
    d: &ModuleDescriptor,
    params: &[(usize, f32)],
    open: Option<&[f32]>,
    gate: &[f32],
    velocity: &[f32],
) -> Vec<f32> {
    let mut module = playing::make(d, params);
    let mut out = vec![0.0; gate.len()];
    let zero = vec![0.0; out.len()];
    let inputs: Vec<&[f32]> = d
        .inputs
        .iter()
        .map(|port| match port.name {
            "gate" => gate,
            "velocity" => velocity,
            "open" => open.unwrap_or(&zero),
            _ => zero.as_slice(),
        })
        .collect();
    let connected: Vec<_> = d
        .inputs
        .iter()
        .map(|port| match port.name {
            "open" => open.is_some(),
            "pitch" => false,
            _ => true,
        })
        .collect();
    run(
        module.as_mut(),
        playing::RATE,
        &inputs,
        &connected,
        &mut [&mut out],
        &[],
    );
    out
}

/// Every panel with the shared one-shot and level controls.
fn kit() -> impl Iterator<Item = &'static ModuleDescriptor> {
    HEADS
        .iter()
        .copied()
        .chain([&CLAP, &HAT, &CRASH, &RIDE, &AGOGO, &COWBELL, &CLAVES, &WOODBLOCK])
}

/// The same three knobs work on every hit, including delayed hand contacts.
#[test]
fn the_one_shot_cuts_the_whole_stroke() {
    for d in kit() {
        let full = render(d, &[], None);
        let short = render(d, &[(DECAY, 0.03)], None);
        let slow = render(d, &[(ATTACK, 0.05)], None);
        assert!(size(&short[..1200]) > 0.00001, "{}", d.name);
        assert!(size(&full[..1200]) > size(&slow[..1200]), "{}", d.name);
        assert!(short[1450..].iter().all(|&x| x == 0.0), "{}", d.name);
        assert_eq!(full, render(d, &[], None));
        assert_eq!(size(&render(d, &[(LEVEL, 0.0)], None)), 0.0);
        assert_eq!(size(&render(d, &[(PAN, 1.0)], None)), 0.0);
        assert!(size(&render(d, &[(PAN, -1.0)], None)) > size(&full));
    }
}

/// A ghost note midway or late in the decay cannot restore the first
/// stroke's level. Allow 3 dB for different noise and interacting modes.
#[test]
fn a_soft_retrigger_keeps_the_old_hit_faded() {
    let peak = |x: &[f32]| x.iter().map(|v| v.abs()).fold(0.0_f32, f32::max);
    for d in kit() {
        for attack in [0.0, 0.01] {
            let params = [(ATTACK, attack), (DECAY, 0.3), (VARIATION, 0.0)];
            // The noise stream continues between hits. Measure several
            // isolated strikes so a single quiet clap cannot set the limit.
            let soft = [1.0, 2.0, 3.0, 4.0].map(|seed| {
                let mut settings = params.to_vec();
                settings.push((SEED, seed));
                strokes(d, &settings, None, &held(1, 4800), &[0.1; 4800])
            });
            let soft_peak = soft.iter().map(|x| peak(x)).fold(0.0, f32::max);
            let onset = soft.iter().map(|x| x[0].abs()).fold(0.0, f32::max);
            for decay_frames in [7200, 11520] {
                let at = (attack * playing::RATE) as usize + decay_frames;
                let mut gate = held(1, at + 4800);
                let mut velocity = vec![0.1; gate.len()];
                velocity[0] = 1.0;
                let loud = strokes(d, &params, None, &gate, &velocity);
                gate[at] = 1.0;
                let both = strokes(d, &params, None, &gate, &velocity);
                let limit = peak(&loud[at..]) + soft_peak;
                let after = peak(&both[at..]);
                let step = (both[at] - both[at - 1]).abs();
                let expected = (loud[at] - loud[at - 1]).abs() + onset;
                let label = format!("{} at {at}, attack {attack}", d.name);
                assert!(
                    after <= core::f32::consts::SQRT_2 * limit,
                    "{label}: {after} vs {limit}"
                );
                // An immediate hit can have a sharp onset of its own.
                // A slow attack must start at the preceding sample.
                let allowed = if attack == 0.0 { expected + 0.01 } else { 1e-7 };
                assert!(step <= allowed, "{label}: step {step} vs {allowed}");
            }
        }
    }
}

/// Centre pan loses 3 dB per side. The level control can restore it and
/// has another 3 dB available for matching quiet strokes.
#[test]
fn level_has_six_decibels_above_unity() {
    use kudelma_dsp::decibels::db_to_gain;
    for d in kit() {
        let level = d.params[LEVEL];
        assert_eq!(level.default, 1.0);
        assert_eq!(level.max, db_to_gain(6.0));
        let full = size(&render(d, &[], None));
        let boosted = size(&render(d, &[(LEVEL, level.max)], None));
        assert!((boosted / full - level.max).abs() < 1e-4, "{}", d.name);
    }
}

/// A falling cable chokes the tail even if the opening knob is turned up.
#[test]
fn close_the_hat_without_a_second_edge() {
    let mut pedal = vec![1.0; 12000];
    let setting = [(param_index!(HAT, "open"), 1.0)];
    let open = render(&HAT, &setting, None);
    assert_eq!(open, render(&HAT, &[], Some(&pedal)));
    pedal[1800..].fill(0.0);
    let shut = render(&HAT, &setting, Some(&pedal));
    assert_eq!(open[..1800], shut[..1800]);
    assert!(size(&shut[9600..]) < 0.25 * size(&open[9600..]));
}

/// The centre excites the air, the open tone the skin, the slap the high modes.
#[test]
fn three_djembe_strokes() {
    let [bass, tone, slap] = [0.0, 1.0, 2.0].map(|s| render(&DJEMBE, &[(param_index!(DJEMBE, "stroke"), s)], None));
    assert!(brightness(&bass) < brightness(&tone));
    assert!(brightness(&slap) > brightness(&tone));
    for (stroke, hz) in [(&bass, 75.0), (&tone, 350.0)] {
        let pitch = kudelma_analysis::tone::partial_near(stroke, 48000.0, hz, 100.0).unwrap();
        assert!((pitch / hz - 1.0).abs() < 0.03);
    }
}

/// A strike on one head leaves the other ringing through the next gate.
#[test]
fn pairs_overlap_and_muted_hits_die_early() {
    for d in [&BONGO, &TABLA] {
        let stroke = param_index!(BONGO, "stroke");
        let both = |a, b| {
            let mut module = playing::make(d, &[(VARIATION, 0.0)]);
            let _ = hit(&mut *module, 320.0, a, 1200);
            module.set_param(stroke, 2.0);
            hit(&mut *module, 320.0, b, 2400)
        };
        let (high, low, mixed) = (both(1.0, 0.0), both(0.0, 1.0), both(1.0, 1.0));
        assert!(size(&high) > 0.0 && size(&low) > 0.0);
        for ((a, b), c) in high.iter().zip(low).zip(mixed) {
            assert!((a + b - c).abs() < 1e-6);
        }
        let [open, mute] = [2.0, 3.0].map(|s| render(d, &[(stroke, s)], None));
        assert!(size(&open[4800..]) > size(&mute[4800..]));
    }
}

/// Guard the balance of a few audible bands against the recorded hits
/// in the kit research notes. Use differences so level cannot fake a fit.
#[test]
fn the_strokes_keep_their_colour() {
    // Voice, first and second octave centres in Hz, gap in the
    // recording in dB. Allow for different tuning, sticks and rooms.
    for (d, high, low, gap) in [
        (&TOM, 125.0, 500.0, 8.0),
        // The reference is a cross-stick (+3 dB). Rim also strikes the
        // skin and models bright stick flexure. Guard its own measured gap.
        (&RIM, 500.0, 4000.0, -4.0),
        (&CLAP, 2000.0, 500.0, 10.0),
        (&CRASH, 500.0, 2000.0, 12.0),
        (&RIDE, 8000.0, 2000.0, 12.0),
        (&TIMPANI, 500.0, 2000.0, 10.0),
        (&FRAME_DRUM, 125.0, 500.0, 10.0),
        (&HAND_DRUM, 125.0, 1000.0, 18.0),
    ] {
        let sound = render(d, &[(VARIATION, 0.0)], None);
        let levels = kudelma_analysis::tone::bands(&sound[..4800], f64::from(playing::RATE));
        let level = |hz| levels[kudelma_analysis::tone::BANDS.iter().position(|&x| x == hz).unwrap()];
        let difference = level(high) - level(low);
        assert!((difference - gap).abs() < 4.0, "{}: {difference} dB", d.name);
    }
}

/// Measured between 150 and 250 ms, the two open bongos have
/// lost about 27 dB relative to the first 10 ms in VCSL.
#[test]
fn open_bongos_keep_their_body() {
    for stroke in [0.0, 2.0] {
        let sound = render(
            &BONGO,
            &[(VARIATION, 0.0), (param_index!(BONGO, "stroke"), stroke)],
            None,
        );
        let lost = 20.0 * (size(&sound[..480]) / size(&sound[7200..])).log10();
        assert!((16.0..32.0).contains(&lost), "{stroke}: {lost} dB");
    }
}

/// Play two strokes 50 ms apart. Change the assigned control while the
/// first note rings to check which part of the sound can move.
fn assigned(d: &ModuleDescriptor, index: usize, first: f32, next: f32, strengths: [f32; 2]) -> Vec<f32> {
    let mut voice = playing::make(d, &[(VARIATION, 0.0)]);
    let mut out = vec![0.0; 12000];
    let mut gate = held(1, out.len());
    gate[2400] = 1.0;
    let mut velocity = vec![strengths[0]; out.len()];
    velocity[2400..].fill(strengths[1]);
    let mut cable = vec![first; out.len()];
    cable[800..].fill(next);
    kudelma_core::testing::run_assigned(
        &mut *voice,
        playing::RATE,
        &[&gate, &velocity],
        &[true; 2],
        &mut [&mut out],
        &[(index, &cable)],
    );
    out
}

/// The low bell carries on through a high stroke, with its own decay.
#[test]
fn the_two_bells_add_up_in_either_order() {
    let bell = param_index!(AGOGO, "bell");
    for (a, b) in [(0.0, 1.0), (1.0, 0.0)] {
        let one = assigned(&AGOGO, bell, a, b, [1.0, 0.0]);
        let two = assigned(&AGOGO, bell, a, b, [0.0, 0.8]);
        let both = assigned(&AGOGO, bell, a, b, [1.0, 0.8]);
        assert!(size(&one[2400..]) > 0.001 && size(&two[2400..]) > 0.001);
        assert!(
            one.iter()
                .zip(two)
                .zip(both)
                .all(|((&x, y), z)| (x + y - z).abs() < 1e-6)
        );
    }
}

/// A moving hand can stop the cowbell. Changing the beater, pair or
/// strike point only affects the next stroke.
#[test]
fn pressure_is_live_but_the_next_hit_waits_for_a_gate() {
    for (d, index) in [
        (&CLAVES, param_index!(CLAVES, "pair")),
        (&WOODBLOCK, param_index!(WOODBLOCK, "position")),
        (&COWBELL, param_index!(COWBELL, "hardness")),
        (&AGOGO, param_index!(AGOGO, "bell")),
    ] {
        let fixed = assigned(d, index, 0.0, 0.0, [1.0; 2]);
        let moved = assigned(d, index, 0.0, 1.0, [1.0; 2]);
        assert_eq!(&fixed[..2400], &moved[..2400]);
        assert_ne!(fixed, moved);
    }
    let mute = param_index!(COWBELL, "mute");
    let open = assigned(&COWBELL, mute, 0.0, 0.0, [1.0, 0.0]);
    let stopped = assigned(&COWBELL, mute, 0.0, 1.0, [1.0, 0.0]);
    let closed = assigned(&COWBELL, mute, 1.0, 1.0, [1.0, 0.0]);
    assert!(size(&stopped[7200..]) < 0.3 * size(&open[7200..]));
    assert!(brightness(&closed) > 2.0 * brightness(&open));
}

/// A schedule swap mid-contact preserves the hand, resonators and
/// envelope. A new copy with the same number of knobs is not enough.
#[test]
fn percussion_survives_a_swap_and_block_size_change() {
    let mut gate = held(12, 4096);
    gate[2000] = 1.0;
    let velocity = vec![0.9; gate.len()];
    let inputs = [&gate[..], &velocity[..]];
    for d in [&AGOGO, &COWBELL, &CLAVES, &WOODBLOCK] {
        let mut a = playing::make(d, &[]);
        let whole = play(&mut *a, 127, &inputs, 1);
        a.reset();
        let mut first = play(&mut *a, 1, &inputs.map(|x| &x[..3]), 1);
        let mut b = playing::make(d, &[]);
        assert!(b.copy_state_from(&*a));
        first.extend(play(&mut *b, 64, &inputs.map(|x| &x[3..]), 1));
        assert_eq!(whole, first);
    }
    assert!(!playing::make(&CLAVES, &[]).copy_state_from(&*playing::make(&WOODBLOCK, &[])));
}

/// Both bells ring past the recovery check. Even then the entire waveform
/// must equal an ordinary stroke at the input limits, including a retrigger.
#[test]
fn an_extreme_agogo_stroke_is_a_normal_full_hit() {
    use kudelma_test::{EXTREME_FRAMES, EXTREME_RENDER, EXTREME_SETTLE, EXTREME_START};

    let end = EXTREME_START + EXTREME_FRAMES;
    for bell in [0.0, 1.0] {
        let strike = |gate: f32, velocity: f32| {
            let mut voice = playing::make(&AGOGO, &[(param_index!(AGOGO, "bell"), bell)]);
            let mut gates = vec![0.0; EXTREME_RENDER];
            gates[EXTREME_START..end].fill(gate);
            gates[EXTREME_RENDER / 2] = 1.0;
            let mut strengths = vec![0.6; EXTREME_RENDER];
            strengths[EXTREME_START..end].fill(velocity);
            play(&mut *voice, 127, &[&gates, &strengths], 1)
        };
        let full = strike(1.0, 1.0);
        assert!(size(&full[end + EXTREME_SETTLE..EXTREME_RENDER / 2]) > 0.0);
        assert_eq!(strike(f32::MAX, f32::MAX), full);
        assert_eq!(strike(1.0, f32::MAX), full);
        assert_eq!(strike(f32::MAX, 1.0), full);
        assert_eq!(strike(f32::MAX, f32::MIN), strike(1.0, 0.0));
    }
}
