//! Exercise the solo controls through their actual cables and knobs.
use super::*;
use crate::acoustic::playing::{self, held, make, play, size};
use kudelma_core::testing::{run, run_assigned};

const SOLOS: &[&ModuleDescriptor] = &[&MARIMBA, &XYLOPHONE, &VIBRAPHONE, &GLOCKENSPIEL, &TUBULAR_BELLS];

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
            stroke(d, &[(LEVEL, 0.0)], None, 1.0),
            stroke(d, &[(PAN, 1.0)], None, 1.0),
        ] {
            assert!(size(&quiet) < 1e-6);
        }
        let pressed = stroke(d, &[(DAMP, 1.0)], Some(880.0), 1.0);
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
