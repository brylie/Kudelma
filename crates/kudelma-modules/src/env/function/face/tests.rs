use super::*;
use kudelma_core::testing::run;
use kudelma_core::{Module, ModuleConfig, ParamKey, param};

/// The defaults with `changes` set by name.
fn params(changes: &[(ParamKey, f32)]) -> Vec<f32> {
    let mut params = FUNCTION_GENERATOR.default_params();
    for &(key, value) in changes {
        params[key.index()] = value;
    }
    params
}

/// The peak stands at the rise's share of the whole time, and the end at
/// the axis's end, so the shape is at its true proportions.
#[test]
fn the_peak_and_the_end_stand_at_their_times() {
    let shape = contour(&params(&[
        (param!(FUNCTION_GENERATOR, "rise"), 0.1),
        (param!(FUNCTION_GENERATOR, "fall"), 0.3),
    ]));
    let axis = shape.axis(shape.seconds());
    let [x, y] = shape.handle(&axis, ContourPart::Rise).expect("the peak");
    assert!((x - 0.25).abs() < 1e-6 && y == 1.0, "{x}, {y}");
    let [x, y] = shape.handle(&axis, ContourPart::Fall).expect("the end");
    assert!((x - 1.0).abs() < 1e-6 && y == 0.0, "{x}, {y}");
}

/// With Hold on the top is a plateau and nothing falls, so the end has no
/// place to stand, and with Loop nothing repeats.
#[test]
fn hold_draws_a_plateau_and_no_fall() {
    let shape = contour(&params(&[
        (param!(FUNCTION_GENERATOR, "hold"), 1.0),
        (param!(FUNCTION_GENERATOR, "loop"), 1.0),
    ]));
    let axis = shape.axis(shape.seconds());
    assert!(shape.has_plateau());
    assert_eq!(shape.handle(&axis, ContourPart::Fall), None);
    assert_eq!(shape.repeat(&axis), None);
    let [x, y] = shape.dot(&axis, 8.5).expect("the dot at the top");
    assert!((x - 0.875).abs() < 1e-6 && y == 1.0, "{x}, {y}");
}

/// With Loop on the whole shape repeats, over the whole axis: it is drawn as
/// with Loop off.
#[test]
fn a_loop_repeats_the_whole_shape() {
    let once = contour(&params(&[]));
    let shape = contour(&params(&[(param!(FUNCTION_GENERATOR, "loop"), 1.0)]));
    let axis = shape.axis(shape.seconds());
    assert_eq!((shape.stages(), axis), (once.stages(), once.axis(once.seconds())));
    let round = shape.repeat(&axis).expect("a part that repeats");
    assert_eq!((round.start, round.level), (0.0, 0.0));
    assert!((round.end - 1.0).abs() < 1e-6);
}

/// In Notes the shape has the note lengths' proportions: a 1/4 rise and a
/// 1/2 fall put the peak at a third.
#[test]
fn notes_draw_at_the_note_lengths() {
    let index = |name: &str| {
        crate::clock::NOTE_LENGTHS
            .iter()
            .position(|note| *note == name)
            .expect("a note length") as f32
    };
    let shape = contour(&params(&[
        (param!(FUNCTION_GENERATOR, "time_mode"), 1.0),
        (param!(FUNCTION_GENERATOR, "rise_note"), index("1/4")),
        (param!(FUNCTION_GENERATOR, "fall_note"), index("1/2")),
    ]));
    let axis = shape.axis(shape.seconds());
    let [x, _] = shape.handle(&axis, ContourPart::Rise).expect("the peak");
    assert!((x - 1.0 / 3.0).abs() < 1e-5, "{x}");
}

/// The dot stands at the level the module plays, through a rise, a held top,
/// and a fall. The top and the fall lie on the drawn shape. The rise starts
/// from 0 and not from the input, so it lies under the shape, and its place
/// is how much of its time is gone.
#[test]
fn the_dot_stands_at_the_level_that_plays() {
    let rate = 1_000.0;
    let set = params(&[
        (param!(FUNCTION_GENERATOR, "rise"), 0.1),
        (param!(FUNCTION_GENERATOR, "fall"), 0.2),
        (param!(FUNCTION_GENERATOR, "curve"), 0.5),
    ]);
    let mut module = FunctionGenerator::new(&ModuleConfig {
        sample_rate: rate,
        max_block: 64,
    });
    for (index, &value) in set.iter().enumerate() {
        module.set_param(index, value);
    }
    module.reset();
    let shape = contour(&set);
    let axis = shape.axis(shape.seconds());
    let target = 0.25;
    for frame in 0..320 {
        let trigger = [f32::from(u8::from(frame < 110))];
        let (mut out, mut rising, mut end) = ([0.0], [0.0], [0.0]);
        run(
            &mut module,
            rate,
            &[&trigger, &[target]],
            &[true, true],
            &mut [&mut out, &mut rising, &mut end],
            &[],
        );
        let mut shown = [0.0; 4];
        module.displays(&mut shown);
        assert_eq!(shown[2], target);
        let Some([_, y]) = shape.dot(&axis, shown[1]) else {
            // At rest: the fall ended, on the input.
            assert!(frame >= 309, "no dot at frame {frame}");
            assert!((out[0] - target).abs() < 1e-5);
            continue;
        };
        assert_eq!(shown[3], out[0], "frame {frame}");
        let drawn = target + (1.0 - target) * y;
        if shown[1] >= 8.0 {
            assert!((drawn - out[0]).abs() < 2e-3, "frame {frame}: {drawn}, {}", out[0]);
        } else {
            let gone = (frame + 1) as f32 / 100.0;
            assert!((shown[1] - 7.0 - gone).abs() < 2e-3, "frame {frame}: {}", shown[1]);
            assert!(out[0] <= drawn, "frame {frame}: {drawn}, {}", out[0]);
        }
    }
}
