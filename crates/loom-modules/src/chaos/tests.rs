use super::*;
use loom_core::ParamKey;
use loom_core::param;
use loom_core::testing::{output_high, run};

const RATE: f32 = 48_000.0;

/// Attractor with these parameters set and reset.
fn make(params: &[(ParamKey, f32)]) -> Box<dyn Module> {
    let ModuleRole::Dsp(create) = ATTRACTOR.role else {
        unreachable!()
    };
    let mut m = create(&ModuleConfig {
        sample_rate: RATE,
        max_block: 64,
    });
    for &(key, value) in params {
        m.set_param(key.index(), value);
    }
    m.reset();
    m
}

/// Renders `frames` frames in blocks of `block`, with the phase unpatched
/// or on `phase` when given, and no reset.
fn render(m: &mut dyn Module, phase: Option<&[f32]>, frames: usize, block: usize) -> [Vec<f32>; 5] {
    let mut outs: [Vec<f32>; 5] = core::array::from_fn(|_| vec![0.0; frames]);
    let zeros = vec![0.0; frames];
    let phase_in = phase.unwrap_or(&zeros);
    for start in (0..frames).step_by(block) {
        let end = (start + block).min(frames);
        let mut slices: Vec<&mut [f32]> = outs.iter_mut().map(|o| &mut o[start..end]).collect();
        run(
            m,
            RATE,
            &[&phase_in[start..end], &zeros[start..end]],
            &[phase.is_some(), false],
            &mut slices,
            &[],
        );
    }
    outs
}

/// Lorenz at full Chaos, unpatched, visits both lobes: X crosses 0 and
/// Side follows it, and Step fires at Z's peaks.
#[test]
fn lorenz_visits_both_lobes() {
    let mut m = make(&[(param!(ATTRACTOR, "rate"), 10.0)]);
    let [x, _, z, side, step] = render(m.as_mut(), None, 48_000, 64);
    assert!(x.iter().any(|&v| v > 0.25) && x.iter().any(|&v| v < -0.25));
    assert!(x.iter().zip(&side).all(|(&x, &s)| (s == 1.0) == (x > 0.0)));
    assert!(x.iter().chain(&z).all(|v| (-1.0..=1.0).contains(v)));
    let peaks = step.iter().filter(|&&v| output_high(v)).count();
    assert!((5..20).contains(&peaks), "{peaks}");
}

/// Hénon steps once per cycle of the phase: at 10 Hz for one second, ten
/// steps, and Z stays 0.
#[test]
fn henon_steps_once_per_cycle() {
    let mut m = make(&[(param!(ATTRACTOR, "system"), 1.0), (param!(ATTRACTOR, "rate"), 10.0)]);
    let [x, _, z, _, step] = render(m.as_mut(), None, 48_000, 64);
    let steps = step.iter().filter(|&&v| output_high(v)).count();
    assert!((9..=10).contains(&steps), "{steps}");
    assert!(z.iter().all(|&v| v == 0.0));
    assert!(x.iter().any(|&v| v != 0.0));
}

/// A phase cable drives it: a held phase stops Lorenz, and the same ramp
/// as the own phase plays the same.
#[test]
fn a_phase_cable_drives_it() {
    let mut held = make(&[]);
    let [x, ..] = render(held.as_mut(), Some(&[0.3; 4_800]), 4_800, 64);
    assert!(x.windows(2).skip(1).all(|w| w[0] == w[1]));
    let ramp: Vec<f32> = (0..4_800).map(|i| ((i as f64 * 0.5 / 48_000.0) % 1.0) as f32).collect();
    let mut cabled = make(&[]);
    let [moved, ..] = render(cabled.as_mut(), Some(&ramp), 4_800, 64);
    assert!(moved[4_799] != moved[0]);
}

/// The same output in blocks of 1 and of 64.
#[test]
fn block_size_invariant() {
    for system in [0.0, 1.0] {
        let params = [(param!(ATTRACTOR, "system"), system), (param!(ATTRACTOR, "rate"), 15.0)];
        let mut a = make(&params);
        let mut b = make(&params);
        assert_eq!(render(a.as_mut(), None, 9_600, 1), render(b.as_mut(), None, 9_600, 64));
    }
}

/// Low Chaos settles: Lorenz comes to rest on a lobe.
#[test]
fn low_chaos_settles() {
    let mut m = make(&[(param!(ATTRACTOR, "chaos"), 0.0), (param!(ATTRACTOR, "rate"), 20.0)]);
    let [x, ..] = render(m.as_mut(), None, 480_000, 64);
    let tail = &x[470_000..];
    assert!(
        tail.iter().all(|v| (v - tail[0]).abs() < 1e-4),
        "{} {}",
        tail[0],
        tail[9_999]
    );
}
