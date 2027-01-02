//! Musical behaviour when a host splits an event stream into different blocks.
use crate::{api::*, engine::*, keyboard::N, state::*};

/// Send a single identified note to the first MIDI channel.
fn key(e: &mut Engine, s: &Shared, kind: i16, pitch: i16) {
    kp_note(e, s, kind, pitch, 0, i32::from(pitch), 0.79);
}

/// Render a timed sequence with arbitrary interruptions between its events.
fn passage(rate: f32, model: f64, block: usize) -> Vec<[f32; 2]> {
    let mut e = Engine::new(rate);
    let s = Shared::new();
    s.set(MODEL, model);
    let mut stereo = Vec::new();
    for (event, frames) in [91, 503, 28, 637, 89, 113, 2049, 215].into_iter().enumerate() {
        e.begin(&s);
        match event {
            0 => key(&mut e, &s, ON, 34),
            1 => e.controller(&s, 64, 0.54),
            2 => key(&mut e, &s, OFF, 34),
            3 => {
                s.set(VOICING, 1.);
                key(&mut e, &s, ON, 64);
            }
            4 => e.controller(&s, 128, 0.87),
            5 => {
                s.set(ROOM, 0.9);
                s.set(LID, 0.18);
                s.set(HAMMER, 0.9);
                key(&mut e, &s, ON, 64);
            }
            6 => e.controller(&s, 123, 0.),
            _ => e.controller(&s, 121, 0.),
        }
        let mut left = frames;
        while left > 0 {
            let count = left.min(block);
            let audio = e.render(&s, count);
            stereo.extend((0..count).map(|i| [audio[i], audio[N + i]]));
            left -= count;
            if left > 0 {
                e.begin(&s);
            }
        }
    }
    stereo
}

/// Every channel agrees down to the last bit, including the low-rate filter history.
#[test]
fn timed_notes_and_controls_sound_the_same_in_every_block_size() {
    for rate in [8000., 44100., 48000.] {
        for model in [0., 1.] {
            let single = passage(rate, model, 1);
            assert!(single.iter().any(|[l, r]| l != r));
            assert!(single.iter().flatten().all(|v| v.is_finite() && v.abs() <= 0.96));
            for block in [257, N] {
                assert_eq!(single, passage(rate, model, block));
            }
        }
    }
}

/// Read the energy in one window of both output channels.
fn energy(e: &mut Engine, s: &Shared) -> f32 {
    e.render(s, N).iter().map(|x| x * x).sum()
}

/// Compare one release with the same hammer blow at three pedal depths.
#[test]
fn half_pedal_gives_a_partial_release() {
    for model in [0., 1.] {
        let [dry, half, full] = [0., 0.5, 1.].map(|travel| {
            let mut e = Engine::new(48000.);
            let s = Shared::new();
            s.set(MODEL, model);
            s.set(ROOM, 0.);
            e.controller(&s, 64, travel);
            key(&mut e, &s, ON, 60);
            for _ in 0..10 {
                e.render(&s, N);
            }
            key(&mut e, &s, OFF, 60);
            for _ in 0..15 {
                e.render(&s, N);
            }
            energy(&mut e, &s)
        });
        assert!(dry < half && half < full, "dry {dry}, half {half}, full {full}");
    }
}

/// The sostenuto captures an existing key on its rising edge only.
#[test]
fn sostenuto_does_not_catch_later_strikes() {
    let s = Shared::new();
    let mut e = Engine::new(48000.);
    key(&mut e, &s, ON, 48);
    e.render(&s, N);
    e.controller(&s, 66, 64. / 127.);
    key(&mut e, &s, ON, 57);
    e.controller(&s, 66, 1.);
    e.render(&s, N);
    e.controller(&s, 123, 0.);
    for _ in 0..187 {
        e.render(&s, N);
    }
    assert_eq!(kp_pedal(&s, 2), 1.);
    assert!(e.alive(48, 0, 48));
    assert!(!e.alive(57, 0, 57));
    e.controller(&s, 66, 63. / 127.);
    for _ in 0..187 {
        e.render(&s, N);
    }
    assert_eq!(kp_pedal(&s, 2), 0.);
    assert!(!e.alive(48, 0, 48));
}

/// External controls can travel beyond a saved setting without editing the preset.
#[test]
fn pedal_reset_restores_the_saved_floor() {
    let mut e = Engine::new(48000.);
    let s = Shared::new();
    s.set(DAMPER, 0.31);
    s.set(SOFT, 0.22);
    let start = s.snapshot();
    e.controller(&s, 64, 0.91);
    e.controller(&s, 67, 0.19);
    e.controller(&s, 66, 1.);
    e.begin(&s);
    assert_eq!([kp_pedal(&s, 0), kp_pedal(&s, 1), kp_pedal(&s, 2)], [0.91, 0.22, 1.]);
    e.controller(&s, 67, 0.78);
    e.render(&s, 1);
    assert_eq!(kp_pedal(&s, 1), 0.78);
    e.controller(&s, 121, 0.);
    e.render(&s, 1);
    assert_eq!([kp_pedal(&s, 0), kp_pedal(&s, 1), kp_pedal(&s, 2)], [0.31, 0.22, 0.]);
    assert_eq!(s.snapshot(), start);
}

/// A muted master can reopen mid-note. Bypass and a change of piano must erase it.
#[test]
fn fading_is_distinct_from_stopping() {
    for rate in [8000., 48000.] {
        let s = Shared::new();
        let mut e = Engine::new(rate);
        s.set(LEVEL, 0.);
        s.set(ROOM, 0.);
        key(&mut e, &s, ON, 38);
        assert_eq!(energy(&mut e, &s), 0.);
        assert!(e.motion());
        s.set(LEVEL, 0.6);
        s.set(ROOM, 1.);
        s.set(VOICING, 1.);
        assert!(energy(&mut e, &s) > 0.001);
        assert!(e.alive(38, 0, 38));
        s.set(MODEL, 1.);
        assert_eq!(energy(&mut e, &s), 0.);
        assert!(!e.alive(38, 0, 38));
        key(&mut e, &s, ON, 43);
        assert!(energy(&mut e, &s) > 0.001);
        s.set(BYPASS, 1.);
        key(&mut e, &s, ON, 57);
        assert_eq!(energy(&mut e, &s), 0.);
        assert_eq!(kp_held(&s, 57), 0.);
        s.set(BYPASS, 0.);
        assert_eq!(energy(&mut e, &s), 0.);
        key(&mut e, &s, ON, 108);
        assert!(energy(&mut e, &s) > 0.);
        e.controller(&s, 120, 0.);
        assert_eq!(energy(&mut e, &s), 0.);
    }
}

/// The offline player and the native hosts start from identical physical settings.
#[test]
fn every_browser_voicing_matches_the_native_piano() {
    use crate::{controls::WORKLET, web};
    for upright in [false, true] {
        for deep in [false, true] {
            let s = Shared::new();
            s.set(MODEL, f64::from(upright));
            s.set(VOICING, f64::from(deep));
            let mut host = Engine::new(48000.);
            host.begin(&s);
            web::init(48000.);
            for i in 0..WORKLET.len() {
                web::control(i, web::factory(upright, deep, i));
            }
            web::control(usize::MAX, 1.);
            assert_eq!(web::gain(0.6), web::factory(upright, deep, 8));
            web::clear();
            for pitch in [29, 62, 93] {
                key(&mut host, &s, ON, pitch);
                web::note(pitch as usize, 0.79);
            }
            for _ in 0..4 {
                let ptr = web::render(N);
                // SAFETY: the worklet keyboard stays on this thread. Both output planes
                // have N samples and no other worklet call occurs during the comparison.
                let samples = unsafe { std::slice::from_raw_parts(ptr, N * 2) };
                assert_eq!(samples, host.render(&s, N));
            }
        }
    }
}

/// Measure one frequency in a Hann window after the last pitch change.
fn amplitude(signal: &[f64], hz: f64) -> f64 {
    use std::f64::consts::TAU;
    let (mut real, mut imag) = (0., 0.);
    for (i, sample) in signal.iter().enumerate() {
        let phase = TAU * i as f64;
        let windowed = sample * (1. - (phase / signal.len() as f64).cos());
        let (sin, cos) = (phase * hz / 48_000.).sin_cos();
        real += windowed * cos;
        imag += windowed * sin;
    }
    real.hypot(imag) / signal.len() as f64
}

/// A soft repeat leaves most energy in the old strings. Both blows must
/// follow the final wheel move from A3 or A sharp to B3.
#[test]
fn the_pitch_wheel_moves_the_fading_blow_too() {
    for piano in [0., 1.] {
        let s = Shared::new();
        s.set(MODEL, piano);
        s.set(ROOM, 0.);
        for wheel in [0.5, 0.5 + 2048. / 8191.] {
            let mut e = Engine::new(48_000.);
            let mut mono = Vec::new();
            for frame in (0..13_920).step_by(480) {
                kp_begin(&mut e, &s);
                match frame {
                    0 => kp_note(&mut e, &s, ON, 57, 0, 1, 1.),
                    3840 => kp_controller(&mut e, &s, 128, wheel, 0),
                    4800 => kp_note(&mut e, &s, ON, 57, 0, 2, 0.08),
                    5280 => kp_controller(&mut e, &s, 128, 1., 0),
                    _ => {}
                }
                let audio = e.render(&s, 480);
                if frame >= 5760 {
                    mono.extend((0..480).map(|i| f64::from(audio[i] + audio[N + i])));
                }
            }
            let target = amplitude(&mono, 246.94165);
            let earlier = amplitude(&mono, 220.).max(amplitude(&mono, 233.08188));
            assert!(
                target > 0.001 && target > 7. * earlier,
                "{piano} {wheel} {target} {earlier}"
            );
        }
    }
}
