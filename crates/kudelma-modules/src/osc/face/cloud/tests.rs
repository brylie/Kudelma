//! The cloud behind the copies: it stands where the copies the engine plays
//! do, and is empty where none can get (module-faces.md, The copies strip).

use super::*;
use kudelma_dsp::unison::{Settings, Unison};

/// The Oscillator's parameters with this Unison, Detune, and Drift.
fn params(unison: f32, detune: f32, drift: f32) -> Vec<f32> {
    let mut params: Vec<f32> = OSCILLATOR.params.iter().map(|spec| spec.default).collect();
    params[param_index!(OSCILLATOR, "unison")] = unison;
    params[param_index!(OSCILLATOR, "detune")] = detune;
    params[param_index!(OSCILLATOR, "drift")] = drift;
    params
}

/// Where along the axis `cents` stands: [`cents_at`] the other way.
fn place_of(cents: f32) -> f32 {
    0.5 + 0.5 * ((cents.abs() / BEND).ln_1p() / SPAN.ln_1p()).copysign(cents)
}

/// Without Drift there is no cloud, and none with one copy, whatever a cable
/// may do to Unison.
#[test]
fn nothing_drifts_without_drift_or_a_second_copy() {
    assert_eq!(cloud(&params(8.0, 14.0, 0.0)), CopiesCloud::default());
    assert_eq!(cloud(&params(1.0, 14.0, 1.0)), CopiesCloud::default());
}

/// The parts of the cloud stand where the engine's copies do with no drift, at
/// whole numbers of copies and between them, and each copy that drifts stays
/// within its part.
#[test]
fn the_cloud_stands_where_the_copies_do() {
    for unison in [1.4_f32, 2.0, 3.4, 8.0] {
        for drift in [0.0, 1.0] {
            let parts = parts(&params(unison, 40.0, 1.0));
            let settings = Settings {
                copies: unison,
                detune: 40.0,
                drift,
                drift_speed: 50.0,
                stereo: 0.0,
            };
            let mut played = Unison::new(48_000.0, 3);
            for frame in 0..48_000 {
                played.tick(settings, 0.001);
                if frame % 500 != 0 {
                    continue;
                }
                for (copy, part) in parts.iter().enumerate() {
                    let (cents, _) = played.shown(copy).expect("a copy for each part");
                    let away = (cents as f32 - part.home).abs();
                    let most = if drift == 0.0 { 1e-3 } else { part.reach + 1e-3 };
                    assert!(away <= most, "Unison {unison}, copy {copy}: {away}");
                }
                assert!(played.shown(parts.len()).is_none(), "a part for each copy");
            }
        }
    }
}

/// The measured share of time is the engine's: a copy is as often in each fifth
/// of its reach as the curve says, over many seeds.
#[test]
fn the_share_of_time_is_the_engines() {
    let settings = Settings {
        copies: 8.0,
        detune: 0.0,
        drift: 0.3,
        drift_speed: 20.0,
        stereo: 0.0,
    };
    let mut seen = [0.0_f32; 5];
    for seed in 0..40 {
        let mut played = Unison::new(4_000.0, seed);
        for _ in 0..80_000 {
            played.tick(settings, 0.0);
            for copy in 0..MOST_COPIES {
                let (cents, _) = played.shown(copy).unwrap();
                let away = cents.abs() / (0.3 * MOST_DRIFT);
                seen[((away * 5.0) as usize).min(4)] += 1.0;
            }
        }
    }
    let all: f32 = seen.iter().sum();
    let whole: f32 = TIME.iter().sum();
    for (fifth, seen) in seen.iter().enumerate() {
        let drawn: f32 = TIME[4 * fifth..4 * fifth + 4].iter().sum::<f32>() / whole;
        assert!(
            (seen / all - drawn).abs() < 0.03,
            "fifth {fifth}: {} and {drawn}",
            seen / all
        );
    }
}

/// Light is where a copy can get and nowhere else, at the narrowest drift too,
/// which is narrower than a column.
#[test]
fn light_is_only_where_a_copy_can_get() {
    for (unison, detune, drift) in [
        (2.0, 14.0, 0.01),
        (3.0, 100.0, 0.3),
        (8.0, 14.0, 0.3),
        (8.0, 100.0, 1.0),
    ] {
        let drawn = cloud(&params(unison, detune, drift));
        let column = 1.0 / (COLUMNS - 1) as f32;
        for (at, light) in drawn.light.iter().enumerate() {
            let at = at as f32 * column;
            let near = |room: f32| {
                let inside = |[from, to]: &[f32; 2]| at >= place_of(*from) - room && at <= place_of(*to) + room;
                drawn.reach.iter().any(inside)
            };
            assert!(
                near(column) || *light == 0.0,
                "{unison}, {detune}, {drift}: light at {at}"
            );
        }
        for [from, to] in &drawn.reach {
            let middle = place_of(0.5 * (from + to));
            let nearest = (middle / column).round() as usize;
            let light = drawn.light[nearest];
            assert!(light > 0.1, "{unison}, {detune}, {drift}: {light} at {middle}");
        }
    }
}

/// The points fill whole rows, are few enough for a mesh, stay from 0 to 1, and
/// fade to nothing at the top and the foot. The hue goes from low to high.
#[test]
fn the_points_make_a_soft_grid() {
    let drawn = cloud(&params(8.0, 14.0, 0.3));
    assert_eq!(drawn.points.len(), COLUMNS * ROWS);
    assert!(drawn.points.len() <= 4_096);
    assert!(drawn.points.iter().flatten().all(|share| (0.0..=1.0).contains(share)));
    let edges = drawn.points[..COLUMNS]
        .iter()
        .chain(&drawn.points[COLUMNS * (ROWS - 1)..]);
    assert!(edges.into_iter().all(|[bright, _]| *bright == 0.0));
    let row = &drawn.points[COLUMNS * (ROWS / 2)..][..COLUMNS];
    assert!(row.is_sorted_by(|a, b| a[1] < b[1]));
    assert!((row[0][1], row[COLUMNS - 1][1]) == (0.0, 1.0));
}

/// Ranges that touch are one stretch, and those apart stay apart.
#[test]
fn stretches_join_where_they_touch() {
    let reach = |unison, detune, drift| cloud(&params(unison, detune, drift)).reach;
    assert_eq!(reach(8.0, 14.0, 1.0), [[-34.0, 34.0]]);
    assert_eq!(reach(2.0, 50.0, 0.5), [[-60.0, -40.0], [40.0, 60.0]]);
}

/// The ripples come in over the first tenth of Drift and go as the copies get
/// quick.
#[test]
fn ripples_need_drift_and_no_hurry() {
    assert_eq!(ripples([0.0, 6.0]), 0.0);
    assert!((ripples([0.05, 6.0]) - 0.5).abs() < 1e-6);
    assert_eq!(ripples([0.3, 10.0]), 1.0);
    assert!((ripples([1.0, 17.5]) - 0.5).abs() < 1e-6);
    assert_eq!(ripples([1.0, 25.0]), 0.0);
    assert_eq!(ripples([1.0, 50.0]), 0.0);
}
