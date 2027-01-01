//! Exercise the solo controls through their actual cables and knobs.
use super::*;
use crate::acoustic::playing::{self, held, make, play, size};
use kudelma_core::testing::{run, run_assigned};

const RING: usize = param_index!(MARIMBA, "ring");
const DAMP: usize = param_index!(MARIMBA, "damp");
const SOLOS: &[&ModuleDescriptor] = &[
    &MARIMBA,
    &XYLOPHONE,
    &VIBRAPHONE,
    &GLOCKENSPIEL,
    &TUBULAR_BELLS,
    &HAND_CHIMES,
    &TUBULAR_GLOCKENSPIEL,
    &BALAFON,
];

/// Give the module one trigger. Leave Pitch open unless the note is cabled.
fn stroke(d: &ModuleDescriptor, params: &[(usize, f32)], hz: Option<f32>, velocity: f32) -> Vec<f32> {
    let mut voice = make(d, params);
    let mut out = vec![0.0; 12000];
    let pitch = vec![hz.map_or(0.0, pitch::from_hz); out.len()];
    let gate = held(96, out.len());
    let strength = vec![velocity; out.len()];
    run(
        &mut *voice,
        playing::RATE,
        &[&pitch, &gate, &strength],
        &[hz.is_some(), true, true],
        &mut [&mut out],
        &[],
    );
    out
}

/// The same pitch cable wins over Tune on every solo instrument.
/// Zero velocity leaves the mallet at rest. The mixer acts on the whole hit.
#[test]
fn tune_velocity_and_mix_work_on_every_voice() {
    for d in SOLOS {
        let (level, pan, damp) = if d.id == HAND_CHIMES.id {
            (
                param_index!(HAND_CHIMES, "level"),
                param_index!(HAND_CHIMES, "pan"),
                param_index!(HAND_CHIMES, "damp"),
            )
        } else {
            (param_index!(MARIMBA, "level"), param_index!(MARIMBA, "pan"), DAMP)
        };
        let min = d.params[TUNE].min;
        let max = d.params[TUNE].max;
        let low = stroke(d, &[(TUNE, min)], None, 1.0);
        let high = stroke(d, &[(TUNE, max)], None, 1.0);
        assert_ne!(low, high);
        let hit = stroke(d, &[(TUNE, min)], Some(880.0), 1.0);
        assert_eq!(hit, stroke(d, &[(TUNE, max)], Some(880.0), 1.0));
        assert!(size(&hit) > 0.001);
        assert!(size(&stroke(d, &[], Some(880.0), 0.3)) < size(&hit));
        for quiet in [
            stroke(d, &[], None, 0.0),
            stroke(d, &[(level, 0.0)], None, 1.0),
            stroke(d, &[(pan, 1.0)], None, 1.0),
        ] {
            assert!(size(&quiet) < 1e-6);
        }
        let pressed = stroke(d, &[(damp, 1.0)], Some(880.0), 1.0);
        assert!(size(&pressed[6000..]) < 0.05 * size(&hit[6000..]));
    }
}

/// A modulation assignment can stop a ringing note before the next gate.
#[test]
fn a_damp_cable_stops_an_open_bar() {
    let mut voice = make(&MARIMBA, &[]);
    let mut out = vec![0.0; 12000];
    let damp: Vec<f32> = (0..out.len()).map(|i| if i < 2400 { 0.0 } else { 1.0 }).collect();
    let gate = held(1, out.len());
    run_assigned(
        &mut *voice,
        playing::RATE,
        &[&vec![0.0; out.len()], &gate, &vec![1.0; out.len()]],
        &[true; 3],
        &mut [&mut out],
        &[(DAMP, &damp)],
    );
    let open = stroke(&MARIMBA, &[], Some(261.62558), 1.0);
    assert!(size(&out[..2400]) > 0.001);
    assert!(size(&out[7200..]) < 0.01 * size(&open[7200..]));
}

/// The motor changes the lowest tone twice in half a second at four hertz.
/// A graph swap and a different block length cannot restart it.
#[test]
fn the_vibraphone_motor_runs_across_blocks_and_swaps() {
    let keys = vec![0.0; 24000];
    let high = vec![1.0; keys.len()];
    let inputs = [&keys[..], &high[..], &high[..]];
    let params = [(RATE, 4.0), (DEPTH, 1.0)];
    let mut a = make(&VIBRAPHONE, &params);
    let whole = play(&mut *a, 256, &inputs, 1);
    a.reset();
    let mut b = make(&VIBRAPHONE, &[]);
    let mut parts = play(&mut *a, 1, &inputs.map(|v| &v[..7501]), 1);
    assert!(b.copy_state_from(&*a));
    parts.extend(play(&mut *b, 127, &inputs.map(|v| &v[7501..]), 1));
    assert_eq!(whole, parts);
    let power = |i: usize| size(&whole[i - 500..i + 500]);
    assert!(power(12000) > 1.8 * power(6000));
    assert!(power(12000) > 1.8 * power(18000));
    let open = play(&mut *make(&VIBRAPHONE, &[]), 128, &inputs, 1);
    assert_eq!(open, play(&mut *make(&VIBRAPHONE, &[(RATE, 7.0)]), 128, &inputs, 1));
}

/// A huge input can leave a real note ringing after the harness settles.
/// Check the entire tail against an ordinary full strike at the same pitch.
#[test]
fn extreme_triggers_leave_only_the_expected_note() {
    for d in SOLOS {
        let sound = |pitch: f32, amount: f32| {
            let mut gate = vec![0.0; 16000];
            gate[0] = amount;
            let mut voice = make(d, &[]);
            play(
                &mut *voice,
                127,
                &[&vec![pitch; gate.len()], &gate, &vec![amount; gate.len()]],
                1,
            )
        };
        let note = sound(0.0, 1.0);
        assert!(size(&note[13504..]) > 1e-6);
        assert_eq!(sound(0.0, f32::MAX), note);
        assert_eq!(sound(f32::MIN, f32::MAX), sound(-1.0, 1.0));
    }
}

/// A solo bar has the same outline and strike point as its family setting.
/// The motor vane shows the mean opening over its full cycle.
#[test]
fn the_picture_follows_the_mallet_and_the_vane() {
    for (d, instrument) in [
        (&MARIMBA, Instrument::Marimba),
        (&XYLOPHONE, Instrument::Xylophone),
        (&VIBRAPHONE, Instrument::Vibraphone),
        (&GLOCKENSPIEL, Instrument::Glockenspiel),
        (&TUBULAR_GLOCKENSPIEL, Instrument::TubularGlockenspiel),
        (&BALAFON, Instrument::Balafon),
    ] {
        let (_, face) = d.face().unwrap();
        let FaceDraw::Body {
            shape, place, words, ..
        } = face.draws
        else {
            panic!("{} needs a body", d.id);
        };
        let mut p: Vec<_> = d.params.iter().map(|spec| spec.default).collect();
        assert_eq!(shape(&p), BodyShape::Struck(look(instrument, 1.0)));
        assert_eq!(words(&p), BodyWords::Time("Rings"));
        for (position, point) in [(0.0, 0.0), (0.5, 0.25), (1.0, 0.5)] {
            p[POSITION] = position;
            assert_eq!(place(&p), point);
        }
        if instrument == Instrument::Vibraphone {
            p[DEPTH] = 0.8;
            let BodyShape::Struck(bar) = shape(&p) else {
                panic!("a metal bar");
            };
            assert!(matches!(
                bar.under,
                UnderBar::Tube {
                    open: 60,
                    shaft: true,
                    ..
                }
            ));
        }
    }
}

/// Both bell faces draw the same pairs. Turning Beats to zero stops
/// the pairs without changing which modes belong to the tube.
#[test]
fn the_tube_picture_keeps_the_pairs_when_beating_stops() {
    let (_, face) = TUBULAR_BELLS.face().unwrap();
    let FaceDraw::Body {
        shape,
        place,
        words,
        tones: Some(tube),
        ..
    } = face.draws
    else {
        panic!("a tube with its modes");
    };
    let mut p: Vec<_> = TUBULAR_BELLS.params.iter().map(|spec| spec.default).collect();
    assert_eq!(shape(&p), BodyShape::Tube);
    assert_eq!(place(&p), 0.0);
    assert_eq!(words(&p), BodyWords::Time("Rings"));
    let mut family: Vec<_> = BELLS.params.iter().map(|spec| spec.default).collect();
    for beats in [0.0, 2.0] {
        p[BEATS] = beats;
        family[param_index!(BELLS, "beats")] = beats;
        let drawn = (tube.tones)(&p);
        assert_eq!(drawn, bell_tones(&family));
        let pairs = drawn.iter().filter_map(|tone| tone.beat).collect::<Vec<_>>();
        assert!(!pairs.is_empty());
        assert!(pairs.iter().all(|&beat| (beat > 0.0) == (beats > 0.0)));
    }
}

/// The readout shows the longer solo bar lifetime and falls with Ring.
/// A different instrument cannot inherit that note during a swap.
#[test]
fn the_solo_ring_readout_follows_the_sounding_bar() {
    let mut voice = make(&MARIMBA, &[]);
    let gate = held(1, 512);
    let pitch = vec![0.0; gate.len()];
    let velocity = vec![1.0; gate.len()];
    play(&mut *voice, 64, &[&pitch, &gate, &velocity], 1);
    let mut display = [0.0; 2];
    voice.displays(&mut display);
    let [swing, time] = display;
    assert!(swing > 0.0 && swing <= 1.0);
    let ordinary = Settings::usual(Instrument::Marimba, pitch::REFERENCE_HZ).rings();
    assert!((time - 2.0 * ordinary).abs() < 1e-4);
    voice.set_param(RING, 0.5);
    assert!(voice.param_glide(RING).is_some());
    let low = vec![0.0; 24000];
    play(&mut *voice, 128, &[&low, &low, &low], 1);
    voice.displays(&mut display);
    assert!((display[1] - ordinary).abs() < 1e-3);
    assert!(!make(&XYLOPHONE, &[]).copy_state_from(&*voice));
    assert!(!make(&VIBRAPHONE, &[]).copy_state_from(&*voice));
}

/// The clapper always meets the same tip, even when the contact gets harder.
#[test]
fn the_chime_shows_a_fixed_strike() {
    let (_, face) = HAND_CHIMES.face().unwrap();
    let FaceDraw::Body {
        shape, place, words, ..
    } = face.draws
    else {
        panic!("the chime needs a tine");
    };
    assert_eq!(face.shows, &["hardness"]);
    let mut p: Vec<_> = HAND_CHIMES.params.iter().map(|spec| spec.default).collect();
    for hardness in [0.0, 1.0] {
        p[HARDNESS] = hardness;
        assert_eq!(shape(&p), BodyShape::Tine);
        assert_eq!(place(&p), 0.96);
        assert_eq!(words(&p), BodyWords::Time("Rings"));
    }
}

/// A beater change under a held gate waits until the next blow.
#[test]
fn a_cable_can_choose_each_balafon_mallet() {
    let mut gate = held(1000, 12000);
    gate[6000] = 1.0;
    let hit = |next| {
        let mut voice = make(&BALAFON, &[]);
        let mut result = vec![0.0; gate.len()];
        let mut choice = vec![0.0; gate.len()];
        choice[128..].fill(next);
        run_assigned(
            &mut *voice,
            playing::RATE,
            &[&vec![0.1; gate.len()], &gate, &vec![1.0; gate.len()]],
            &[true; 3],
            &mut [&mut result],
            &[(MALLET, &choice)],
        );
        result
    };
    let [soft, rubber, hard] = [0.0, 1.0, 2.0].map(hit);
    assert_eq!(&soft[..6000], &hard[..6000]);
    assert_eq!(&soft[..6000], &rubber[..6000]);
    assert_ne!(soft, rubber);
    assert_ne!(hard, rubber);
    assert_ne!(hard, soft);
    assert_eq!(rubber, hit(1.0));
}
