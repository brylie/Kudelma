//! Settings that hold still take a shorter way through some modules, which
//! reads each one once and not on every frame. It must give the same bits as
//! the full way.
//!
//! An assignment that holds a parameter at the value it already has takes the
//! full way and changes nothing, so the two can be compared.

use kudelma_core::testing::run_assigned_with_context;
use kudelma_core::{Module, ModuleConfig, ModuleDescriptor, ModuleRole, PortDefault, ProcessContext};
use kudelma_modules::{filter, level, lfo, osc, phase, voice};

/// The sample rate of these tests.
const RATE: f32 = 48_000.0;

/// How many frames each run lasts.
const FRAMES: usize = 6_000;

/// The frame where a test turns a knob. It glides from here, and rests again
/// well before the end.
const TURN: usize = 2_000;

/// The frame where a new call starts after the glide, so the short way runs
/// once more.
const SETTLED: usize = 4_500;

/// Host buffer sizes the full way is compared at.
const BLOCKS: [usize; 4] = [1, 7, 64, 500];

/// A module at `params`, with its glides at rest.
fn module(descriptor: &ModuleDescriptor, params: &[(&str, f32)]) -> Box<dyn Module> {
    let ModuleRole::Dsp(create) = descriptor.role else {
        panic!("{} is an ordinary module", descriptor.id);
    };
    let mut module = create(&ModuleConfig {
        sample_rate: RATE,
        max_block: FRAMES,
    });
    for (name, _) in params {
        assert!(descriptor.params.iter().any(|spec| spec.name == *name), "no {name}");
    }
    for (index, spec) in descriptor.params.iter().enumerate() {
        let set = params.iter().find(|(name, _)| *name == spec.name);
        module.set_param(index, set.map_or(spec.default, |&(_, value)| value));
    }
    module.reset();
    module
}

/// A signal for input `port` that moves, wraps as a phase does, and holds a few
/// values no knob gives: too large, infinite, and not a number.
fn signal(port: usize) -> Vec<f32> {
    let step = 0.003_1 * (port + 1) as f32;
    let mut signal: Vec<f32> = (0..FRAMES).map(|i| (i as f32 * step).fract() * 0.9).collect();
    let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, -0.0];
    for (n, value) in odd.into_iter().enumerate() {
        signal[1_000 + 101 * n + port] = value;
        signal[5_000 + 101 * n + port] = value;
    }
    signal
}

/// Every output of `module` over the inputs `cabled`, in buffers of `block`,
/// with parameter `held` assigned its value. Other inputs read their default.
/// At [`TURN`] parameter `turned` takes a new value.
fn play(
    descriptor: &ModuleDescriptor,
    module: &mut dyn Module,
    cabled: &[&str],
    block: usize,
    held: Option<(usize, f32)>,
    turned: (usize, f32),
) -> Vec<Vec<f32>> {
    for name in cabled {
        assert!(descriptor.inputs.iter().any(|input| input.name == *name), "no {name}");
    }
    let connected: Vec<bool> = descriptor
        .inputs
        .iter()
        .map(|input| cabled.contains(&input.name))
        .collect();
    let inputs: Vec<Vec<f32>> = descriptor
        .inputs
        .iter()
        .enumerate()
        .map(|(port, input)| match input.default {
            _ if connected[port] => signal(port),
            PortDefault::Value(value) => vec![value; FRAMES],
            _ => vec![0.0; FRAMES],
        })
        .collect();
    let mut outputs = vec![vec![0.0; FRAMES]; descriptor.outputs.len()];
    let mut start = 0;
    while start < FRAMES {
        if start == TURN {
            module.set_param(turned.0, turned.1);
        }
        let part = [TURN, SETTLED, FRAMES].into_iter().find(|&end| start < end);
        let end = (start + block).min(part.unwrap_or(FRAMES));
        let ctx = ProcessContext::new(RATE, end - start, &[]).with_voice(3, 8);
        let inputs: Vec<&[f32]> = inputs.iter().map(|input| &input[start..end]).collect();
        let mut outs: Vec<&mut [f32]> = outputs.iter_mut().map(|out| &mut out[start..end]).collect();
        let values = vec![held.map_or(0.0, |(_, value)| value); end - start];
        let assigned: Vec<(usize, &[f32])> = held.iter().map(|&(index, _)| (index, &values[..])).collect();
        run_assigned_with_context(module, &ctx, &inputs, &connected, &mut outs, &assigned);
        start = end;
    }
    outputs
}

/// The place of parameter `name` in `descriptor`.
fn place(descriptor: &ModuleDescriptor, name: &str) -> usize {
    let place = descriptor.params.iter().position(|spec| spec.name == name);
    place.unwrap_or_else(|| panic!("no {name}"))
}

/// Checks that the short way through `descriptor` has the bits of the full one,
/// which an assignment on `held` brings about: at rest, while the knob `turned`
/// glides to its new value, and at rest there.
#[track_caller]
fn same_both_ways(
    descriptor: &ModuleDescriptor,
    params: &[(&str, f32)],
    cabled: &[&str],
    held: &str,
    turned: (&str, f32),
) {
    let index = place(descriptor, held);
    let set = params.iter().find(|(name, _)| *name == held);
    let value = set.map_or(descriptor.params[index].default, |&(_, value)| value);
    let turned = (place(descriptor, turned.0), turned.1);
    let short = play(
        descriptor,
        module(descriptor, params).as_mut(),
        cabled,
        FRAMES,
        None,
        turned,
    );
    for block in BLOCKS {
        let mut full = module(descriptor, params);
        let full = play(descriptor, full.as_mut(), cabled, block, Some((index, value)), turned);
        for (port, (short, full)) in descriptor.outputs.iter().zip(short.iter().zip(&full)) {
            let differs = short.iter().zip(full).position(|(a, b)| {
                // The sign and payload of a NaN carry nothing.
                a.to_bits() != b.to_bits() && !(a.is_nan() && b.is_nan())
            });
            assert_eq!(differs, None, "{} {}, buffers of {block}", descriptor.id, port.name);
        }
    }
}

/// The LFO on its own phase and on a cable, reset now and then, at every slow
/// shape and in both of its speeds.
#[test]
fn an_lfo_at_rest_is_the_same_wave() {
    for (shape, speed) in (0..5).flat_map(|shape| [(shape, 0.0), (shape, 1.0)]) {
        let params = [
            ("rate_mode", speed),
            ("shape", shape as f32),
            ("skew", 0.4),
            ("amount", 0.7),
            ("offset", 0.1),
            ("rate", 7.0),
            ("start", 0.3),
        ];
        for cabled in [&["reset"][..], &["phase", "reset"]] {
            for turned in [("skew", -0.3), ("offset", -0.2), ("rate", 3.0)] {
                same_both_ways(&lfo::LFO, &params, cabled, "amount", turned);
            }
        }
    }
}

/// The Oscillator at every shape, on its own phase and on a cable.
#[test]
fn an_oscillator_at_rest_is_the_same_wave() {
    for shape in 0..4 {
        let params = [("shape", shape as f32), ("width", 0.3)];
        for cabled in [&["pitch"][..], &["phase"]] {
            same_both_ways(
                &osc::OSCILLATOR,
                &params,
                cabled,
                "width",
                ("shape", (3 - shape) as f32),
            );
        }
    }
}

/// The Amplifier with a level that moves, on both of its curves.
#[test]
fn an_amplifier_at_rest_is_the_same_gain() {
    for response in [0.0, 1.0] {
        let params = [("gain", 1.3), ("response", response)];
        let turned = ("response", 1.0 - response);
        same_both_ways(&level::AMP, &params, &["in", "level"], "gain", turned);
    }
}

/// Depth and Offset, also at a depth that overflows.
#[test]
fn a_depth_at_rest_is_the_same_line() {
    for depth in [0.35, -0.0, 4.0] {
        let params = [("depth", depth), ("offset", 0.2)];
        same_both_ways(&level::SCALE, &params, &["in"], "depth", ("offset", -0.7));
    }
}

/// Voice Spread in each of its modes, with and without Drift.
#[test]
fn a_spread_at_rest_wanders_the_same_way() {
    for mode in 0..3 {
        for drift in [0.0, 0.6] {
            let params = [("mode", mode as f32), ("drift", drift), ("amount", 0.05)];
            for turned in [("drift", 0.3), ("mode", ((mode + 1) % 3) as f32)] {
                same_both_ways(&voice::SPREAD, &params, &["in"], "amount", turned);
            }
        }
    }
}

/// The filters with a cutoff that moves by cable, with key track off and on,
/// while each knob that a kept result depends on turns.
#[test]
fn a_filter_with_its_knobs_at_rest_filters_the_same() {
    for filter in [&filter::SVF, &filter::ONEPOLE, &filter::LADDER] {
        for track in [0.0, 1.0] {
            let params = [("cutoff", 900.0), ("key_track", track)];
            let held = "key_track_amount";
            for turned in [("cutoff", 300.0), ("resonance", 0.8), ("drive", 0.6), ("slope", 0.0)] {
                if filter.params.iter().any(|spec| spec.name == turned.0) {
                    same_both_ways(filter, &params, &["in", "cutoff", "pitch"], held, turned);
                }
            }
        }
    }
}

/// The Phase Generator runs its own phase in one go while Reset stays low. An
/// edge on the last frame sends it the full way, and the frames before must
/// not change.
#[test]
fn a_phase_with_no_reset_is_the_same_phase() {
    let descriptor = &phase::PHASE;
    let pitch = signal(0);
    let mut plays = [false, true].map(|edge| {
        let mut module = module(descriptor, &[("tune", 3.0)]);
        let phase = vec![0.0; FRAMES];
        let mut reset = phase.clone();
        reset[FRAMES - 1] = f32::from(u8::from(edge));
        let mut outputs = [vec![0.0; FRAMES], vec![0.0; FRAMES]];
        let [a, b] = &mut outputs;
        run_assigned_with_context(
            module.as_mut(),
            &ProcessContext::new(RATE, FRAMES, &[]),
            &[&pitch, &phase, &reset],
            &[true, false, edge],
            &mut [a, b],
            &[],
        );
        outputs.map(|mut out| {
            out.pop();
            out.iter().map(|value| value.to_bits()).collect::<Vec<_>>()
        })
    });
    let [quiet, full] = &mut plays;
    assert!(quiet[1].iter().any(|&bits| bits != 0), "the trigger fires");
    assert_eq!(quiet, full);
}
