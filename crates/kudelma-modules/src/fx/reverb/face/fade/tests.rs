use super::super::tests::params;
use super::*;
use crate::fx::reverb::REVERB;
use kudelma_core::{FaceDraw, PanelRead};

const RATE: f64 = 48_000.0;

/// Where the light stands at these parameters.
fn light(params: &[f32], share: f32) -> f32 {
    super::light(times(params), share)
}

/// How bright the picture is at `hz`, `share` of the decay after the start,
/// with no swell.
fn bright(params: &[f32], hz: f64, share: f32) -> f64 {
    let y = TOP + (1.0 - place_of(hz)) * TALL;
    let x = f64::from(light(params, share)) * WELL[0];
    Fade::new(params, RATE).plain().bright(x, y)
}

/// The share of the decay at which the picture at `hz` is last brighter than
/// the outline's level.
fn end_of(params: &[f32], hz: f64) -> f32 {
    (0..=400)
        .map(|i| i as f32 / 400.0)
        .rfind(|&share| bright(params, hz, share) >= FADED)
        .unwrap_or(0.0)
}

/// Every mode at the settings' ends gives a whole grid of points from 0 to 1,
/// something bright, an outline that closes, and an end inside the well.
#[test]
fn every_setting_gives_a_whole_picture() {
    for mode in 0..6u8 {
        for decay in [0.1, 2.8, 60.0] {
            for predelay in [0.0, 0.25] {
                for ends in [0.0, 1.0] {
                    let p = params(&[
                        (Reverb::MODE, f32::from(mode)),
                        (Reverb::DECAY, decay),
                        (Reverb::PREDELAY, predelay),
                        (Reverb::SIZE, ends),
                        (Reverb::DIFFUSION, ends),
                        (Reverb::DAMPING, ends),
                        (Reverb::MODULATION, ends),
                    ]);
                    let case = format!("mode {mode}, {decay} s, pre-delay {predelay}, others {ends}");
                    let picture = picture(&p, RATE);
                    assert_eq!((picture.columns, picture.points.len()), (COLUMNS, COLUMNS * ROWS));
                    assert!(
                        picture.points.iter().flatten().all(|v| (0.0..=1.0).contains(v)),
                        "{case}"
                    );
                    let most = picture.points.iter().map(|p| p[0]).fold(0.0, f32::max);
                    assert!(most > 0.35, "{case}: the brightest is {most}");
                    assert!(picture.outline.len() > 6, "{case}: {} points", picture.outline.len());
                    assert_eq!(picture.outline.first(), picture.outline.last(), "{case}");
                    assert!(
                        picture.outline.iter().flatten().all(|v| (0.0..=1.0).contains(v)),
                        "{case}"
                    );
                    let [start, end] = picture.ends;
                    assert!(start < end && end < 1.0, "{case}: {start} to {end}");
                }
            }
        }
    }
}

/// The four sides of the grid are dark, so the picture has no edge of its own.
#[test]
fn the_picture_fades_out_before_the_wells_edge() {
    let picture = picture(&params(&[(Reverb::DECAY, 60.0)]), RATE);
    for (i, [level, _]) in picture.points.iter().enumerate() {
        let (column, row) = (i % COLUMNS, i / COLUMNS);
        if column == 0 || column == COLUMNS - 1 || row == 0 || row == ROWS - 1 {
            assert!(*level < 1e-3, "{level} at column {column}, row {row}");
        }
    }
}

/// With damping the high sounds end first, each at the end of its own decay
/// as the module's filter gives it; with none they last as long as the low.
#[test]
fn damping_ends_the_high_sounds_first() {
    let at = |damping: f32| params(&[(Reverb::DAMPING, damping)]);
    let own = |damping: f32, hz: f64| {
        let p = at(damping);
        60.0 / Fade::new(&p, RATE).pitch(hz).fall / decay_of(p[Reverb::DECAY])
    };
    assert!((own(0.7, 5000.0) - 0.37).abs() < 0.03, "{}", own(0.7, 5000.0));
    assert!((own(0.7, 100.0) - 1.0).abs() < 0.01);
    assert!((own(0.0, 5000.0) - 1.0).abs() < 0.01);
    let last = own(0.7, 5000.0) as f32;
    assert!(bright(&at(0.7), 5000.0, last * 1.05) < 0.01);
    assert!(bright(&at(0.7), 1000.0, last * 1.05) > 0.1);
    let ends = |damping| [end_of(&at(damping), 1000.0), end_of(&at(damping), 5000.0)];
    let (damped, open) = (ends(0.7), ends(0.0));
    assert!(damped[1] < 0.7 * damped[0], "{damped:?}");
    assert!(open[1] > 0.8 * open[0], "{open:?}");
}

/// Decay moves the end and Pre-delay the start; neither moves the other's
/// scale.
#[test]
fn the_two_times_set_the_two_ends() {
    let ends = |decay: f32, predelay: f32| {
        picture(&params(&[(Reverb::DECAY, decay), (Reverb::PREDELAY, predelay)]), RATE).ends
    };
    let (short, long) = (ends(0.5, 0.0), ends(8.0, 0.0));
    assert_eq!(short[0], long[0]);
    assert!(short[1] + 0.2 < long[1], "{short:?}, {long:?}");
    let late = ends(0.5, 0.25);
    assert!((late[0] - short[0] - (GAP / WELL[0]) as f32).abs() < 1e-5);
    assert!((late[1] - late[0] - (short[1] - short[0])).abs() < 1e-5);
}

/// The time scale and its way back agree, and the light starts at the
/// picture's start and ends at its end.
#[test]
fn the_light_runs_from_the_start_to_the_end() {
    for seconds in [0.001, 0.1, 1.0, 20.0] {
        assert!((unspread(spread(seconds)) / seconds - 1.0).abs() < 1e-9);
    }
    let p = params(&[]);
    let ends = picture(&p, RATE).ends;
    assert_eq!([light(&p, 0.0), light(&p, 1.0)], ends);
    assert!(light(&p, 0.5) > ends[0] && light(&p, 0.5) < ends[1]);
}

/// Spring's bounces stand one round trip apart, as its loops give them: a
/// larger size sets them further apart.
#[test]
fn springs_bounces_stand_a_round_trip_apart() {
    let gap = |size: f32| {
        let fade = Fade::new(
            &params(&[
                (Reverb::MODE, SPRING as f32),
                (Reverb::SIZE, size),
                (Reverb::DAMPING, 0.0),
            ]),
            RATE,
        );
        let chain = fade.chain.as_ref().expect("Spring has a chain");
        let pitch = fade.pitch(500.0);
        let lit: Vec<f64> = (0..2000)
            .map(|i| fade.bounces(chain, f64::from(i) * 2e-4, &pitch, 1.0))
            .collect();
        let tops: Vec<usize> = (1..lit.len() - 1)
            .filter(|&i| lit[i] > lit[i - 1] && lit[i] >= lit[i + 1])
            .collect();
        let held = chain.delay_at(core::f64::consts::TAU * 500.0 / RATE) / RATE;
        let trip = SPRING_ROUND_TRIP * Reverb::tap_scale(size) + held;
        // The first one also shows how the sound comes in, so the next two.
        let drawn = (tops[2] - tops[1]) as f64 * 2e-4;
        assert!(
            (drawn / trip - 1.0).abs() < 0.05,
            "size {size}: {drawn} drawn, {trip} in the loop"
        );
        drawn
    };
    assert!(gap(1.0) > 1.3 * gap(0.4));
}

/// Room and Hall show each reflection as a brighter place, at the module's own
/// time. The other modes draw none: Shimmer has its wisps there.
#[test]
fn the_reflections_stand_at_the_modules_times() {
    for (mode, count) in [
        (0, SHAPES[0].taps.0),
        (1, SHAPES[1].taps.0),
        (2, 0),
        (3, 0),
        (4, 0),
        (5, 0),
    ] {
        let fade = Fade::new(&params(&[(Reverb::MODE, mode as f32)]), RATE);
        assert_eq!(fade.early.len(), count, "mode {mode}");
        let mut without = Fade::new(&params(&[(Reverb::MODE, mode as f32)]), RATE);
        without.early.clear();
        for &[time, _, pitch] in &fade.early {
            let x = fade.start + TAIL * spread(time) / spread(LONGEST);
            let y = TOP + (1.0 - pitch) * TALL;
            let (lit, plain) = (fade.bright(x, y), without.bright(x, y));
            assert!(lit > plain + 0.005, "mode {mode}, {time} s: {lit} over {plain}");
        }
    }
    let first = |size: f32| Fade::new(&params(&[(Reverb::SIZE, size)]), RATE).early[0][0];
    let taps = Taps::stratified(TAP_SEEDS[1], SHAPES[1].taps.0, SHAPES[1].taps.1, SHAPES[1].taps.2);
    assert!((first(1.0) / (taps.seconds(0) * Reverb::tap_scale(1.0)) - 1.0).abs() < 1e-9);
    assert!(first(0.0) < first(1.0));
}

/// Shimmer's light climbs with the tail for an interval up and sinks for the
/// octave down; at 0% it is Hall's picture.
#[test]
fn shimmer_climbs_or_sinks() {
    let middle = |interval: f32, share: f32| {
        let p = params(&[
            (Reverb::MODE, SHIMMER as f32),
            (Reverb::SHIMMER, 1.0),
            (Reverb::INTERVAL, interval),
            (Reverb::DAMPING, 0.0),
        ]);
        let levels: Vec<(f64, f64)> = (1..40)
            .map(|i| f64::from(i) / 40.0)
            .map(|up| (up, bright(&p, pitch_at(up), share)))
            .collect();
        levels.iter().map(|(up, b)| up * b).sum::<f64>() / levels.iter().map(|(_, b)| b).sum::<f64>()
    };
    assert!(middle(0.0, 0.6) > middle(0.0, 0.1) + 0.05);
    assert!(middle(2.0, 0.6) < middle(2.0, 0.1) - 0.05);
    let none = |mode: u32| {
        let p = params(&[(Reverb::MODE, mode as f32), (Reverb::SHIMMER, 0.0)]);
        (bright(&p, 400.0, 0.3), bright(&p, 2000.0, 0.3))
    };
    let (hall, shimmer) = (none(1), none(SHIMMER));
    assert!((hall.0 - shimmer.0).abs() < 0.12 && (hall.1 - shimmer.1).abs() < 0.12);
}

/// The outline goes round Shimmer's tail and its wisps as one shape: from the
/// highest pitch down, its end moves out to one tip and then back, and it never
/// turns in between two wisps.
#[test]
fn the_outline_goes_round_all_the_wisps() {
    for interval in [0.0, 1.0, 2.0] {
        let p = params(&[
            (Reverb::MODE, SHIMMER as f32),
            (Reverb::SHIMMER, 1.0),
            (Reverb::DECAY, 6.0),
            (Reverb::INTERVAL, interval),
        ]);
        let line = outline(&p, RATE);
        // The line climbs along the start, then comes down along the end.
        let top = line.windows(2).position(|pair| pair[1][1] <= pair[0][1]).unwrap();
        let end: Vec<f32> = line[top + 1..line.len() - 1].iter().map(|point| point[0]).collect();
        let tip = end.iter().copied().fold(0.0, f32::max);
        let out = end.iter().position(|&x| x == tip).unwrap();
        assert!(end[..=out].is_sorted(), "interval {interval}: {end:?}");
        assert!(end[out..].iter().rev().is_sorted(), "interval {interval}: {end:?}");
    }
}

/// The settings the face leaves out change neither the picture nor the line
/// that is spoken.
#[test]
fn the_left_out_settings_change_nothing() {
    let FaceDraw::Decay(draw) = super::super::REVERB_FACE.draws else {
        panic!("a decay face");
    };
    let say = |params: &[f32]| {
        (draw.line)(&PanelRead {
            data: &[],
            displays: &[0.0],
            params,
            tempo: 120.0,
            quarters_per_bar: 4.0,
            inputs_cabled: 0,
            link: None,
        })
    };
    let read = |params: &[f32]| (picture(params, RATE), say(params));
    let base = params(&[]);
    for name in draw.leaves_out {
        let index = REVERB.params.iter().position(|param| param.name == *name).unwrap();
        let spec = &REVERB.params[index];
        for value in [spec.min, spec.max] {
            assert_eq!(read(&base), read(&params(&[(index, value)])), "{name}");
        }
    }
}

/// The picture is the same every time, so a still tile never changes.
#[test]
fn the_picture_is_the_same_every_time() {
    let p = params(&[]);
    assert_eq!(picture(&p, RATE), picture(&p, RATE));
}
