use super::*;

/// An ADSR contour of 10 ms, 200 ms, sustain 0.5, 300 ms, straight.
fn adsr() -> Contour {
    let mut c = Contour::new(1.0);
    c.push(ContourStage::new(ContourPart::Delay, 0.0, 0.0, 0.0, false));
    c.push(ContourStage::new(ContourPart::Attack, 0.1, 0.0, 1.0, true));
    c.push(ContourStage::new(ContourPart::Hold, 0.0, 1.0, 1.0, false));
    c.push(ContourStage::new(ContourPart::Decay, 0.2, 1.0, 0.5, true));
    c.push(ContourStage::new(ContourPart::Sustain, 0.0, 0.5, 0.5, false));
    c.push(ContourStage::new(ContourPart::Release, 0.3, 0.5, 0.0, true));
    c
}

/// The timed stages share 75% of the axis by their times, and the plateau
/// takes 25%, so the whole shape spans the axis.
#[test]
fn the_plateau_takes_a_quarter_and_times_share_the_rest() {
    let c = adsr();
    assert!((c.seconds() - 0.6).abs() < 1e-6);
    let axis = c.axis(c.seconds());
    let attack_end = c.handle(&axis, ContourPart::Attack).unwrap();
    assert!((attack_end[0] - 0.125).abs() < 1e-6);
    assert_eq!(attack_end[1], 1.0);
    let decay = c.handle(&axis, ContourPart::Decay).unwrap();
    assert!((decay[0] - 0.375).abs() < 1e-6);
    assert_eq!(decay[1], 0.5);
    let sustain = c.handle(&axis, ContourPart::Sustain).unwrap();
    assert!((sustain[0] - 0.5).abs() < 1e-6);
    assert_eq!(sustain[1], 0.5);
    let release = c.handle(&axis, ContourPart::Release).unwrap();
    assert!((release[0] - 1.0).abs() < 1e-6);
    assert_eq!(release[1], 0.0);
}

/// A held axis keeps the handles where they were: doubling the attack
/// under the old span moves only the attack's corner and what follows.
#[test]
fn a_held_axis_does_not_rescale() {
    let held = adsr().seconds();
    let mut c = Contour::new(1.0);
    for stage in adsr().stages() {
        let mut s = *stage;
        if s.part == ContourPart::Attack {
            s.seconds = 0.2;
        }
        c.push(s);
    }
    let axis = c.axis(held);
    let attack_end = c.handle(&axis, ContourPart::Attack).unwrap();
    assert!((attack_end[0] - 0.25).abs() < 1e-6);
}

/// The dot sits on the drawn shape: halfway through a straight decay is
/// halfway between its corners, and idle has no dot.
#[test]
fn the_dot_sits_on_the_shape() {
    let c = adsr();
    let axis = c.axis(c.seconds());
    assert_eq!(c.dot(&axis, 0.0), None);
    let [x, y] = c.dot(&axis, 4.5).unwrap();
    assert!((x - 0.25).abs() < 1e-6, "{x}");
    assert!((y - 0.75).abs() < 1e-6, "{y}");
    let [x, y] = c.dot(&axis, 5.0).unwrap();
    assert!((x - 0.375).abs() < 1e-6);
    assert_eq!(y, 0.5);
}

/// An ADSR contour that loops, with a hold: 100 ms up, 100 ms at 1, 200 ms down
/// to 0.5, and a release of 200 ms. The bend is `power`.
fn looping(power: f32) -> Contour {
    let mut c = Contour::new(power);
    c.push(ContourStage::new(ContourPart::Attack, 0.1, 0.0, 1.0, true));
    c.push(ContourStage::new(ContourPart::Hold, 0.1, 1.0, 1.0, false));
    c.push(ContourStage::new(ContourPart::Decay, 0.2, 1.0, 0.5, true));
    c.push(ContourStage::new(ContourPart::Release, 0.2, 0.5, 0.0, true));
    c.loops = true;
    c
}

/// The part that repeats starts where the first rise passes the level that the
/// fall ends at, on a bent rise too, and ends with the fall. A contour that does
/// not loop has none.
#[test]
fn the_repeat_starts_where_the_rise_passes_its_level() {
    let c = looping(1.0);
    let axis = c.axis(c.seconds());
    let round = c.repeat(&axis).expect("a part that repeats");
    assert!((round.start - 0.5 / 6.0).abs() < 1e-5, "{round:?}");
    assert!((round.end - 4.0 / 6.0).abs() < 1e-6 && round.level == 0.5);
    let bent = looping(4.0);
    let start = bent.repeat(&axis).expect("a part that repeats").start;
    assert!((bent.level_in(0, start * 6.0) - 0.5).abs() < 1e-4, "{start}");
    assert!(start < round.start, "a bent rise is there sooner");
    let once = adsr();
    assert_eq!(once.repeat(&once.axis(once.seconds())), None);
}

/// The dot of a repeated round stays in the part that repeats, at the level that
/// plays: a rise from there to 1, the hold, and the fall. Half of the rise from
/// 0.5 is at 0.75, where the first rise is three quarters done.
#[test]
fn the_dot_of_a_repeated_round_stays_in_the_repeat() {
    for power in [1.0, 4.0] {
        let c = looping(power);
        let axis = c.axis(c.seconds());
        let round = c.repeat(&axis).expect("a part that repeats");
        for n in 0..=100 {
            let place = 5.0 + 0.999 * n as f32 / 100.0;
            let [x, y] = c.dot(&axis, place).expect("a dot");
            assert!((round.start - 1e-4..=round.end).contains(&x), "{place}: {x}");
            assert!((round.level - 1e-4..=1.0).contains(&y), "{place}: {y}");
        }
        let [start, _] = c.dot(&axis, 5.0).expect("a dot");
        assert!((start - round.start).abs() < 1e-4);
    }
    let c = looping(1.0);
    let axis = c.axis(c.seconds());
    let near = |place: f32, [x, y]: [f32; 2]| {
        let dot = c.dot(&axis, place).expect("a dot");
        assert!(
            (dot[0] - x).abs() < 1e-3 && (dot[1] - y).abs() < 1e-3,
            "{place}: {dot:?}"
        );
    };
    near(5.0 + 0.5 / 3.0, [0.75 / 6.0, 0.75]);
    near(5.5, [1.5 / 6.0, 1.0]);
    near(5.0 + 2.5 / 3.0, [3.0 / 6.0, 0.75]);
    near(2.5, [0.5 / 6.0, 0.5]);
}

/// A bent stage follows the sound's own fall: at the start and end it
/// meets its corners, and between them it lies off the straight line.
#[test]
fn a_bent_stage_meets_its_corners() {
    let mut c = adsr();
    c.power = 4.0;
    assert_eq!(c.level_in(3, 0.0), 1.0);
    assert_eq!(c.level_in(3, 1.0), 0.5);
    assert!(c.level_in(3, 0.5) < 0.75);
    let axis = c.axis(c.seconds());
    let mut points = Vec::new();
    c.points(&axis, 8, &mut points);
    assert_eq!(points.first(), Some(&[0.0, 0.0]));
    assert!((points.last().unwrap()[0] - 1.0).abs() < 1e-6);
}

/// A stage past the most is dropped, so a contour never allocates.
#[test]
fn a_full_contour_drops_more_stages() {
    let mut c = Contour::new(1.0);
    for _ in 0..CONTOUR_STAGES + 2 {
        c.push(ContourStage::new(ContourPart::Hold, 1.0, 1.0, 1.0, false));
    }
    assert_eq!(c.stages().len(), CONTOUR_STAGES);
}
