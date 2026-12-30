use super::*;

/// The parameters in descriptor order: attack, decay, sustain, release,
/// mode, curve, delay, hold, loop.
fn params(mode: f32, looping: f32) -> [f32; 9] {
    [0.1, 0.2, 0.6, 0.3, mode, 0.0, 0.05, 0.0, looping]
}

/// The parts each mode draws, in order.
fn parts(params: &[f32]) -> Vec<ContourPart> {
    envelope_contour(params).stages().iter().map(|s| s.part).collect()
}

/// ADSR draws every stage with a plateau; AD stops after its decay; AR has
/// no hold or decay, and holds 1.
#[test]
fn each_mode_draws_its_stages() {
    use ContourPart::*;
    assert_eq!(parts(&params(0.0, 0.0)), [Delay, Attack, Hold, Decay, Sustain, Release]);
    assert_eq!(parts(&params(1.0, 0.0)), [Delay, Attack, Hold, Decay]);
    assert_eq!(parts(&params(2.0, 0.0)), [Delay, Attack, Sustain, Release]);
    let ar = envelope_contour(&params(2.0, 0.0));
    assert_eq!(ar.stages()[2].from, 1.0);
}

/// A loop in ADSR has no plateau, and the part from the sustain level up to 1
/// and back repeats. In AD the whole shape does. AR has no loop, and nothing
/// else about its shape changes.
#[test]
fn a_loop_repeats_a_part_of_the_shape() {
    use ContourPart::*;
    let repeat = |params: &[f32]| {
        let contour = envelope_contour(params);
        contour.repeat(&contour.axis(contour.seconds()))
    };
    assert_eq!(parts(&params(0.0, 1.0)), [Delay, Attack, Hold, Decay, Release]);
    let adsr = repeat(&params(0.0, 1.0)).expect("a part that repeats");
    assert_eq!(adsr.level, 0.6);
    // The delay is 50 of the 650 ms, and does not repeat.
    assert!(adsr.start > 50.0 / 650.0 && adsr.end < 1.0, "{adsr:?}");
    let ad = repeat(&params(1.0, 1.0)).expect("a part that repeats");
    assert!(ad.level == 0.0 && (ad.end - 1.0).abs() < 1e-6, "{ad:?}");
    assert!((ad.start - 50.0 / 350.0).abs() < 1e-6, "{ad:?}");
    assert_eq!(envelope_contour(&params(2.0, 1.0)), envelope_contour(&params(2.0, 0.0)));
    assert_eq!(repeat(&params(0.0, 0.0)), None);
}

/// AD never releases, so the hidden Release box leaves its shape alone.
#[test]
fn release_does_not_change_the_ad_shape() {
    let mut long = params(1.0, 0.0);
    long[Envelope::RELEASE] = 5.0;
    assert_eq!(envelope_contour(&params(1.0, 0.0)), envelope_contour(&long));
}
