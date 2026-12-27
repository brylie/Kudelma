//! Tests for a curve that moves by itself, in the app (module-faces.md, A
//! curve that moves by itself).

use super::*;
use crate::Message;
use kudelma_canvas::{CanvasEvent, FacePicture};
use kudelma_core::{ModuleId, input, output, param};
use kudelma_modules::{filter, fx, math};
use std::time::Instant;

/// An app with one module of `d` on screen.
fn app_with(d: &'static ModuleDescriptor) -> (crate::App, ModuleId) {
    let mut app = crate::tests::app();
    app.clock = crate::clock::Clock::stepped(Instant::now());
    let id = app.session.controller.add_module(d).unwrap();
    app.commit();
    let _ = app.send(Message::Canvas(CanvasEvent::VisibleDisplays(vec![id.0])));
    (app, id)
}

/// Plays `frames` and takes the display values the app watches.
fn play_and_read(app: &mut crate::App, frames: usize) {
    app.process(frames);
    let lights = app.watched_lights().expect("the face's reads").read();
    let _ = app.send(Message::Lights(lights));
}

/// Turns reduced motion on.
fn reduce(app: &mut crate::App) {
    let _ = app.send(Message::Preferences(crate::settings::Message::ReducedMotion(
        crate::preferences::ReducedMotion::On,
    )));
}

/// The still picture of the face of `id`.
fn still(app: &crate::App, id: ModuleId) -> MovingPicture {
    let value = app.session.values.get(id.0, 0).expect("a value");
    match &value.face.as_ref().expect("a face").picture {
        FacePicture::Moving(picture) => picture.clone(),
        other => panic!("not a moving curve: {other:?}"),
    }
}

/// The Phaser's lines move as its sweep does, and the still picture, with its
/// two faint ends, is not built again. Both sides show, since Stereo offset
/// is not 0.
#[test]
fn the_phasers_curve_moves_with_its_sweep() {
    let (mut app, phaser) = app_with(&fx::phaser::PHASER);
    let before = still(&app, phaser);
    assert_eq!(before.faint.len(), 2);
    assert_eq!(before.words[1], "4 stages, 2 notches");
    play_and_read(&mut app, 9_600);
    let first = app.session.values.moving_lines(phaser.0, 0).expect("it runs").clone();
    assert_eq!(first.curves.len(), 2);
    assert_eq!(first.opposite.len(), 2);
    play_and_read(&mut app, 9_600);
    let second = app.session.values.moving_lines(phaser.0, 0).expect("it runs");
    assert_ne!(&first, second, "the sweep moved");
    assert_eq!(still(&app, phaser), before);
}

/// With the two sides at one place there is one curve.
#[test]
fn one_place_is_one_curve() {
    let (mut app, phaser) = app_with(&fx::phaser::PHASER);
    let c = &mut app.session.controller;
    c.set(phaser, param!(fx::phaser::PHASER, "stereo_offset"), 0.0).unwrap();
    app.commit();
    play_and_read(&mut app, 9_600);
    let lines = app.session.values.moving_lines(phaser.0, 0).expect("it runs");
    assert_eq!(lines.curves.len(), 1);
}

/// With reduced motion the Phaser's picture is its start and stands still
/// while the sweep runs, with the right side where Stereo offset puts it.
#[test]
fn with_reduced_motion_the_phaser_stands_at_its_start() {
    let (mut app, phaser) = app_with(&fx::phaser::PHASER);
    reduce(&mut app);
    play_and_read(&mut app, 9_600);
    assert!(app.session.values.moving_lines(phaser.0, 0).is_none());
    let rest = still(&app, phaser).rest.expect("a sweep has a start");
    assert_eq!(rest.curves.len(), 2, "the offset shows in the still picture");
}

/// A strike opens the gate, and its curve shows how far with nothing cabled
/// to Open: high after the strike, and gone once the gate has closed.
#[test]
fn a_strike_shows_how_far_the_gate_opens() {
    let (mut app, gate) = app_with(&filter::low_pass_gate::LOW_PASS_GATE);
    let c = &mut app.session.controller;
    let constant = c.add_module(&math::CONSTANT).unwrap();
    c.set(constant, param!(math::CONSTANT, "value"), 1.0).unwrap();
    app.commit();
    play_and_read(&mut app, 4_800);
    assert!(app.session.values.live_curves(gate.0, 0).is_empty(), "a closed gate");
    let c = &mut app.session.controller;
    c.connect_ports(
        constant,
        output!(math::CONSTANT, "out"),
        gate,
        input!(filter::low_pass_gate::LOW_PASS_GATE, "trigger"),
    )
    .unwrap();
    app.commit();
    play_and_read(&mut app, 1_024);
    assert_eq!(app.session.values.live_curves(gate.0, 0).len(), 1, "struck");
    play_and_read(&mut app, 4 * 48_000);
    app.clock.advance(std::time::Duration::from_secs(4));
    play_and_read(&mut app, 1_024);
    assert!(app.session.values.live_curves(gate.0, 0).is_empty(), "closed again");
}

/// With reduced motion a gate held open by a cable has a still band from the
/// set place to the used one, and no live curve.
#[test]
fn with_reduced_motion_a_gate_has_a_band() {
    let (mut app, gate) = app_with(&filter::low_pass_gate::LOW_PASS_GATE);
    reduce(&mut app);
    let c = &mut app.session.controller;
    let constant = c.add_module(&math::CONSTANT).unwrap();
    c.set(constant, param!(math::CONSTANT, "value"), 0.5).unwrap();
    c.connect_ports(
        constant,
        output!(math::CONSTANT, "out"),
        gate,
        input!(filter::low_pass_gate::LOW_PASS_GATE, "open"),
    )
    .unwrap();
    app.commit();
    // The first reading alone gives a band, before there is a range.
    play_and_read(&mut app, 24_000);
    assert!(app.session.values.band(gate.0, 0, "open").is_some(), "at once");
    // The band is over the last second's readings, which the light thread's
    // tracker keeps.
    let mut tracker = crate::lights::Tracker::default();
    for _ in 0..40 {
        app.process(1_584);
        let watch = app.watched_lights().expect("the face's read");
        let readings: Vec<f32> = watch.read().iter().map(|&(_, reading)| reading).collect();
        if let Some(change) = tracker.read(&watch.lights, &readings, app.clock.now()) {
            tracker.sent(&change);
            let _ = app.send(Message::Lights(change.snapshot));
        }
        app.clock.advance(std::time::Duration::from_millis(33));
    }
    let [from, to] = app.session.values.band(gate.0, 0, "open").expect("a band");
    assert!(from.abs() < 1e-3, "from closed: {from}");
    assert!((to - 0.5).abs() < 0.01, "to half open, half way along: {to}");
    assert!(app.session.values.live_curves(gate.0, 0).is_empty());
}

/// The handle's way runs from the bottom left of the graph to its right end,
/// and the faint curves are the gate at three places on it.
#[test]
fn the_handles_way_is_drawn() {
    let (app, gate) = app_with(&filter::low_pass_gate::LOW_PASS_GATE);
    let picture = still(&app, gate);
    assert_eq!(picture.faint.len(), 3);
    assert!(picture.rest.is_none());
    let (first, last) = (picture.path[0], *picture.path.last().expect("a way"));
    assert!(first[0] < 0.01 && first[1] < 0.01, "{first:?}");
    assert!(last[0] > 0.98 && last[1] > 0.5, "{last:?}");
}

/// A reading of 0 is from before the module ran: the band of the first
/// second starts at what is set, not at closed, and a gate that has not run
/// has none.
#[test]
fn a_reading_from_before_the_run_is_no_place() {
    let d = &filter::low_pass_gate::LOW_PASS_GATE;
    let face = d.panel.widgets.iter().find_map(|w| w.face_spec()).unwrap();
    let mut params = d.default_params();
    params[param!(filter::low_pass_gate::LOW_PASS_GATE, "open").index()] = 0.5;
    let context = kudelma_core::ResponseContext::from(48_000.0);
    let of = |range| band(d, face, &params, range, &context);
    assert_eq!(of([0.0, 0.0]), None);
    let [from, to] = of([0.0, 1.0]).expect("a band");
    assert!((from - 0.5).abs() < 0.01, "from what is set: {from}");
    assert!(to > 0.98, "to open: {to}");
    let [from, _] = of([0.2, 0.5]).expect("a gate that closed under what is set");
    assert!(from < 0.25, "{from}");
}

/// Working out where 16 Phasers' sweeps are takes at most 1 ms in a release
/// build, as 16 live curves do (module-faces.md, The live curve). Run it with
/// `cargo test --release -p kudelma-app --lib sixteen_sweeps -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, for a release build on a quiet machine"]
fn sixteen_sweeps_fit_a_millisecond() {
    let d = &fx::phaser::PHASER;
    let face = d.panel.widgets.iter().find_map(|w| w.face_spec()).unwrap();
    let context = kudelma_core::ResponseContext::from(48_000.0);
    // Choices of Stages: 4, the default, and 12, the most.
    for (choice, stages) in [(1.0, 4), (5.0, 12)] {
        let mut params = d.default_params();
        params[param!(fx::phaser::PHASER, "stages").index()] = choice;
        let mut times: Vec<f64> = (0..200)
            .map(|_| {
                let from = Instant::now();
                for _ in 0..16 {
                    std::hint::black_box(lines(d, face, &params, [0.3, 0.6], &context));
                }
                from.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        times.sort_by(f64::total_cmp);
        println!("stages {stages}: median {:.3} ms for 16", times[100]);
        assert!(times[100] <= 1.0, "stages {stages}: {:.3} ms", times[100]);
    }
}

/// Where the line `points` crosses the floor beside its lowest point nearest
/// to `place`: how far apart the two crossings are along the axis.
fn gap_at_the_floor(points: &[[f32; 2]], place: f32) -> f32 {
    let near = |i: &usize| (points[*i][0] - place).abs();
    let lowest = (0..points.len()).min_by(|a, b| near(a).total_cmp(&near(b))).unwrap();
    assert!(points[lowest][1] < 0.0, "a full notch goes past the floor at {place}");
    let crossing = |a: [f32; 2], b: [f32; 2]| a[0] + (b[0] - a[0]) * a[1] / (a[1] - b[1]);
    let left = points[..=lowest].windows(2).rfind(|pair| pair[0][1] >= 0.0).unwrap();
    let right = points[lowest..].windows(2).find(|pair| pair[1][1] >= 0.0).unwrap();
    crossing(right[0], right[1]) - crossing(left[0], left[1])
}

/// The two sides of a full notch meet at the floor: they stand less than the
/// curve's own thickness apart there, so a notch reads as one point.
#[test]
fn a_full_notch_is_one_point() {
    let (mut app, phaser) = app_with(&fx::phaser::PHASER);
    let c = &mut app.session.controller;
    c.set(phaser, param!(fx::phaser::PHASER, "stages"), 5.0).unwrap();
    c.set(phaser, param!(fx::phaser::PHASER, "feedback"), 0.0).unwrap();
    let node = c.graph().node(phaser).unwrap();
    let face = crate::faces::tests::face_of(node);
    let context = ResponseContext::from(48_000.0);
    let lines = lines(node.descriptor, face, &node.params, [0.5, 0.5], &context).expect("it sweeps");
    assert_eq!(lines.opposite.len(), 6);
    // The plot on a tile is about 415 px wide at 100%.
    let line = kudelma_style::DARK.faces.curve.width / 415.0;
    for dot in &lines.opposite {
        let gap = gap_at_the_floor(&lines.curves[0], dot[0]);
        assert!(gap < line, "at {}: {gap} against {line}", dot[0]);
    }
}
