use super::*;
use crate::phase::test_support::{Player, backward, fires, outputs, ramp, wraps};
use kudelma_core::SlotData;
use kudelma_core::testing::run;
use std::sync::Arc;

/// The first output of `descriptor` over `phase`, with its parameters at
/// `params`.
fn process(descriptor: &'static ModuleDescriptor, params: &[(usize, f32)], phase: &[f32]) -> Vec<f32> {
    outputs(descriptor, params, &[(0, phase)]).swap_remove(0)
}

/// A curve through `points`, each `(x, y, bend)`.
fn drawn(points: &[(f32, f32, f32)]) -> Curve {
    let points = points.iter().map(|&(x, y, bend)| CurvePoint {
        bend,
        ..CurvePoint::new(x, y)
    });
    Curve::of_points(points.collect(), Vec::new())
}

/// Phase Warp over `phase`, with `amount` of `curve`.
fn played(curve: &Curve, amount: f32, phase: &[f32]) -> Vec<f32> {
    let mut player = Player::new(&WARP, &[(PhaseWarp::AMOUNT, amount)], phase.len());
    player.data = vec![SlotData::Curve(Arc::new(curve.clone()))];
    player.play(&[(PhaseWarp::PHASE_IN, phase)]);
    player.outputs.swap_remove(0)
}

/// A shape's name, its drawing, and its formula, by phase and amount.
type Known = (&'static str, Curve, fn(f32, f32) -> f32);

/// The three shapes that a phase is most often bent with, drawn, for an
/// amount `a` of each: a bend, an S-curve, and a skew.
fn shapes(a: f32) -> [Known; 3] {
    [
        ("bend", drawn(&[(0.0, 0.0, -a), (1.0, 1.0, 0.0)]), warp::bend),
        (
            "S-curve",
            drawn(&[(0.0, 0.0, -a), (0.5, 0.5, a), (1.0, 1.0, 0.0)]),
            warp::s_curve,
        ),
        (
            "skew",
            drawn(&[(0.0, 0.0, 0.0), (0.5 + 0.4375 * a, 0.5, 0.0), (1.0, 1.0, 0.0)]),
            warp::skew,
        ),
    ]
}

/// Drawn, each known shape plays its own theory's curve, by kudelma-dsp.
#[test]
fn a_drawn_shape_plays_its_curve() {
    let phase = ramp(100, 1);
    for a in [-1.0, -0.3, 0.8, 1.0] {
        for (name, curve, theory) in shapes(a) {
            for (out, &p) in played(&curve, 1.0, &phase).iter().zip(&phase) {
                assert!((out - theory(p, a)).abs() < 1e-6, "{name} at {a}, phase {p}: {out}");
            }
        }
    }
}

/// At amount 0 the phase passes through bit for bit, whatever is drawn, and
/// so it does with a straight line at any amount from 0 up, within rounding.
#[test]
fn amount_zero_passes_the_phase() {
    let phase = ramp(977, 2);
    for (_, curve, _) in shapes(0.7) {
        assert_eq!(played(&curve, 0.0, &phase), phase);
    }
    let straight = drawn(&[(0.0, 0.0, 0.0), (1.0, 1.0, 0.0)]);
    for (out, p) in played(&straight, 0.6, &phase).iter().zip(&phase) {
        assert!((out - p).abs() < 1e-6);
    }
}

/// Between 0 and 1 the output is that share of the way from the phase to the
/// curve, and below 0 the curve is turned half round, which for one bent line
/// is the opposite bend.
#[test]
fn the_amount_is_a_share_of_the_curve() {
    let phase = ramp(100, 1);
    let curve = drawn(&[(0.0, 0.0, 0.0), (0.4, 0.9, 0.0), (1.0, 1.0, 0.0)]);
    let whole = played(&curve, 1.0, &phase);
    for ((half, whole), p) in played(&curve, 0.5, &phase).iter().zip(&whole).zip(&phase) {
        assert!((half - (p + whole) * 0.5).abs() < 1e-6);
    }
    let [(_, bent, _), ..] = shapes(0.6);
    for (out, &p) in played(&bent, -1.0, &phase).iter().zip(&phase) {
        assert!((out - warp::bend(p, -0.6)).abs() < 1e-6, "at {p}: {out}");
    }
}

/// The trigger fires where the input's cycle starts, and nowhere else: not
/// where a drawn curve jumps down in the middle of the cycle.
#[test]
fn the_trigger_follows_the_input() {
    let phase = ramp(97, 5);
    let jump = drawn(&[(0.0, 0.0, 0.0), (0.5, 1.0, 0.0), (0.5, 0.0, 0.0), (1.0, 1.0, 0.0)]);
    let mut player = Player::new(&WARP, &[], phase.len());
    player.data = vec![SlotData::Curve(Arc::new(jump))];
    player.play(&[(PhaseWarp::PHASE_IN, &phase)]);
    assert_eq!(fires(&player.outputs[1]), wraps(&phase));
    assert_eq!(
        wraps(&player.outputs[0]).len(),
        10,
        "the bent phase itself wraps twice a cycle"
    );
}

/// The wraps of a drawn shape stay where they were, on a phase that rises and
/// one that falls.
#[test]
fn the_wraps_stay_where_they_were() {
    for frames in [17, 100, 4_801] {
        let rising = ramp(frames, 5);
        let falling = backward(&rising);
        for phase in [&rising, &falling] {
            for a in [-1.0, -0.5, 0.5, 1.0] {
                for (name, curve, _) in shapes(a) {
                    for amount in [1.0, -1.0, 0.5] {
                        assert_eq!(
                            wraps(&played(&curve, amount, phase)),
                            wraps(phase),
                            "{name} at {a}, amount {amount}, {frames} frames"
                        );
                    }
                }
            }
        }
    }
}

/// No output is 1, which is the same place as 0: not at the last values before
/// 1, where a curve can round up, nor on a curve that is flat at the top, nor
/// at the mirror's top.
#[test]
fn no_output_reaches_one() {
    let mut last = LAST;
    let mut edge: Vec<f32> = (0..1_000)
        .map(|_| {
            last = last.next_down();
            last.next_up()
        })
        .collect();
    edge.push(0.8);
    let flat = ("flat", drawn(&[(0.0, 0.0, 0.0), (0.5, 1.0, 0.0), (1.0, 1.0, 0.0)]));
    let curves = [-1.0, 0.5, 1.0]
        .into_iter()
        .flat_map(shapes)
        .map(|(name, curve, _)| (name, curve));
    for (name, curve) in curves.chain([flat]) {
        for amount in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let out = played(&curve, amount, &edge);
            assert!(out.iter().all(|x| (0.0..1.0).contains(x)), "{name} at {amount}");
        }
    }
    assert_eq!(process(&MIRROR, &[], &[0.5, -0.5, 1.5]), [LAST; 3]);
}

/// Bad phases and amounts keep the output in range.
#[test]
fn bad_values_stay_in_range() {
    let [(_, bent, _), ..] = shapes(0.5);
    let bad = [f32::NAN, f32::INFINITY, -f32::INFINITY, f32::MAX, -f32::MAX, -0.25];
    for out in [played(&bent, 1.0, &bad), process(&MIRROR, &[], &bad)] {
        assert_eq!(out[..3], [0.0; 3]);
        assert!(out.iter().all(|x| (0.0..1.0).contains(x)), "{out:?}");
    }
    assert_eq!(warped(&bent, 0.25, f32::NAN), 0.25);
}

/// The amount glides over 5 ms, so a turned knob does not jump the phase.
#[test]
fn the_amount_glides() {
    let mut player = Player::new(&WARP, &[(PhaseWarp::AMOUNT, 0.0)], 64);
    player.play(&[(PhaseWarp::PHASE_IN, &[0.5; 64])]);
    player.set(PhaseWarp::AMOUNT, 1.0);
    player.play(&[(PhaseWarp::PHASE_IN, &[0.5; 1_024])]);
    let out = &player.outputs[0];
    let step = out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    assert!(step < 0.01, "a step of {step}");
    let settled = played(&Curve::of_points(DEFAULT_CURVE.to_vec(), Vec::new()), 1.0, &[0.5])[0];
    assert!((out[1_087] - settled).abs() < 1e-3 && settled < 0.45);
}

/// The picture and the spoken line read the last finite phase and the output
/// there.
#[test]
fn the_picture_reads_the_phase_and_its_output() {
    let mut module = PhaseWarp::new(&ModuleConfig {
        sample_rate: 48_000.0,
        max_block: 512,
    });
    let data = [SlotData::played_default(&WARP.data[PhaseWarp::CURVE])];
    let ctx = ProcessContext::new(48_000.0, 3, &[]).with_data(&data);
    let (mut out, mut fired) = ([0.0; 3], [0.0; 3]);
    let phase = [0.1, 0.25, f32::NAN];
    kudelma_core::testing::run_with_context(&mut module, &ctx, &[&phase], &[true], &mut [&mut out, &mut fired]);
    let mut shown = [9.0; 4];
    module.displays(&mut shown);
    assert_eq!(shown[..3], [0.25, out[1], 1.0]);
    let line = spoken_line(&PanelRead {
        params: &[1.0],
        displays: &[0.25, 0.157, 1.0, 0.0],
        tempo: 120.0,
        quarters_per_bar: 4.0,
        inputs_cabled: 0,
        data: &[],
        link: None,
    });
    assert_eq!(line, "Phase Warp. Amount 1.00. Input 0.25, output 0.16.");
}

/// The dashed line of the picture is what the module plays, at any amount.
#[test]
fn the_picture_plays_the_curve_as_the_module_does() {
    let curve = SlotData::played_default(&WARP.data[PhaseWarp::CURVE]);
    let SlotData::Curve(curve) = &curve else {
        panic!("a curve");
    };
    let plays = DRAWN.played.expect("an amount").plays;
    for amount in [-1.0, -0.3, 0.0, 0.5, 1.0] {
        for x in ramp(97, 1) {
            assert_eq!(plays(&|x| curve.value_at(x), x, amount), warped(curve, x, amount));
        }
    }
    assert_eq!(plays(&|x| curve.value_at(x), 0.25, 0.0), 0.25, "0 is the straight line");
}

/// Mirror goes up in the first half of the cycle and back in the second.
#[test]
fn a_mirror_goes_up_and_back() {
    assert_eq!(
        process(&MIRROR, &[], &[0.0, 0.125, 0.25, 0.75, 0.875, 1.0, 1.25]),
        [0.0, 0.25, 0.5, 0.5, 0.25, 0.0, 0.5]
    );
}

/// A mirrored phase never wraps while its input moves smoothly, so a wrap
/// detector fires on its first frame only, where it starts at 0. A jump of the
/// input is still a jump.
#[test]
fn a_mirror_does_not_wrap() {
    for frames in [17, 1_000] {
        assert_eq!(wraps(&process(&MIRROR, &[], &ramp(frames, 3))), [0]);
    }
    let mut jumps = ramp(1_000, 1);
    jumps.truncate(450);
    jumps.extend(ramp(1_000, 1));
    assert_eq!(wraps(&process(&MIRROR, &[], &jumps)), [0, 450]);
}

/// Turn at 100% passes the wrapped phase and at 0% runs it backward, bit for
/// bit, and at the default it is the plain mirror.
#[test]
fn the_ends_of_turn_are_exact() {
    let mut phase = ramp(977, 2);
    phase.extend([1.25, -0.25, 1000.75, f32::NAN, f32::INFINITY, -1e-9]);
    let clean: Vec<f32> = phase
        .iter()
        .map(|&p| if p.is_finite() { wrap(p) } else { 0.0 })
        .collect();
    let turned = |turn| process(&MIRROR, &[(PhaseMirror::TURN, turn)], &phase);
    assert_eq!(turned(1.0), clean);
    assert_eq!(turned(0.0), backward(&clean));
    let mirrored: Vec<f32> = phase.iter().map(|&p| warp::mirror(p)).collect();
    assert_eq!(turned(0.5), mirrored);
    assert_eq!(process(&MIRROR, &[], &phase), mirrored);
}

/// A Turn that sweeps while the phase runs keeps the output inside the cycle,
/// and it glides, so a turned knob does not jump the phase.
#[test]
fn turn_glides_inside_the_cycle() {
    let mut player = crate::phase::test_support::Player::new(&MIRROR, &[], 64);
    let still = [0.3; 1_024];
    player.play(&[(0, &still[..64])]);
    player.set(PhaseMirror::TURN, 1.0);
    player.play(&[(0, &still)]);
    let out = &player.outputs[0];
    let step = out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    assert!(step < 0.02, "a step of {step}");
    assert!((out[1_087] - 0.3).abs() < 1e-3);
    for (turn, phase) in (0..=100).zip(ramp(101, 1)) {
        for p in ramp(97, 1).into_iter().chain([phase, LAST]) {
            let out = warp::turn(p, turn as f32 / 100.0);
            assert!((0.0..1.0).contains(&out), "turn {turn}, phase {p}: {out}");
        }
        if turn > 0 {
            assert!(
                warp::turn((turn as f32 / 100.0).min(LAST), turn as f32 / 100.0) > 0.999,
                "turn {turn}"
            );
        }
    }
}

/// The face reads the last finite phase of a block and the output there, so
/// it reads the same in one block as frame by frame, and a block with no
/// finite phase leaves it as it was.
#[test]
fn the_mirrors_face_reads_the_last_finite_phase() {
    let phase = [0.1, 0.25, f32::NAN];
    let shown = |blocks: &[&[f32]]| {
        let ModuleRole::Dsp(create) = MIRROR.role else {
            unreachable!()
        };
        let mut m = create(&kudelma_core::ModuleConfig {
            sample_rate: 48_000.0,
            max_block: 3,
        });
        for block in blocks {
            let mut outs = vec![vec![0.0; block.len()]; MIRROR.outputs.len()];
            let mut refs: Vec<&mut [f32]> = outs.iter_mut().map(Vec::as_mut_slice).collect();
            run(m.as_mut(), 48_000.0, &[block], &[true], &mut refs, &[]);
        }
        let mut values = [0.0; 3];
        m.displays(&mut values);
        [values[0], values[1]]
    };
    assert_eq!(shown(&[&phase]), [0.25, 0.5]);
    assert_eq!(shown(&[&phase[..1], &phase[1..2], &phase[2..]]), [0.25, 0.5]);
}
