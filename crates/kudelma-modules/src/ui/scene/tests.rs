//! Tests of the Scene module alone: when it starts, and how far it is.

use super::*;
use kudelma_core::{TimeSignature, TransportSettings};

/// Frames in a bar at 120 BPM in 4/4, at 48 kHz.
const BAR: u64 = 96_000;

/// The transport at `frame`, counted from bar 1.
fn at(frame: u64, tempo: f64, running: bool) -> TransportInfo {
    let settings = TransportSettings {
        tempo,
        running,
        time_signature: TimeSignature::default(),
    };
    TransportInfo::new(48_000.0, settings, 0.0).later(if running { frame as usize } else { 0 })
}

/// A Scene of `count` scenes.
fn scene(count: usize) -> Scene {
    let mut scene = Scene::new(48_000.0);
    scene.set_count(count);
    // The first step puts the parts of the bar in order.
    scene.step(0, &at(0, 120.0, true), false);
    scene
}

/// Runs the driver as the engine does until it arrives. Returns the frames
/// where it started and arrived.
fn run(scene: &mut Scene, mut frame: u64, tempo: f64) -> (u64, u64) {
    let mut started = None;
    loop {
        let wake = scene.wake(frame, &at(frame, tempo, true), false).expect("work to do");
        assert!(wake >= frame && wake.is_multiple_of(TRANSPORT_GRID as u64));
        frame = wake;
        // The engine asks again on the frame itself.
        assert_eq!(scene.wake(frame, &at(frame, tempo, true), false), Some(frame));
        let step = scene.step(frame, &at(frame, tempo, true), false);
        if step.start.is_some() {
            started = Some(frame);
        }
        if step.arrived.is_some() {
            return (started.expect("it started"), frame);
        }
        frame += 1;
    }
}

/// It sleeps until the bar line, and a morph of 4 bars ends on one.
#[test]
fn it_starts_and_ends_on_a_bar_line() {
    let mut scene = scene(2);
    scene.ask(1);
    assert_eq!(run(&mut scene, 1000, 120.0), (BAR, BAR * 5));
    assert_eq!(scene.state().there, 1);
    assert_eq!(scene.state().ends, [Some(0), Some(1)]);
}

/// Where a line falls between two grid points, it uses the one before.
#[test]
fn it_uses_the_grid_point_before_the_line() {
    let mut scene = scene(2);
    scene.ask(1);
    let bar = 4.0 * 60.0 / 121.0 * 48_000.0;
    let grid = |line: f64| (line / GRID).floor() as u64 * TRANSPORT_GRID as u64;
    assert_eq!(run(&mut scene, 1000, 121.0), (grid(bar), grid(bar * 5.0)));
}

/// A request read one grid step after the line counts from the line.
#[test]
fn a_request_just_after_the_line_is_in_time() {
    let mut scene = scene(2);
    scene.ask(1);
    assert_eq!(run(&mut scene, BAR + 1, 120.0), (BAR + 32, BAR * 5));
    scene.ask(0);
    assert_eq!(run(&mut scene, BAR * 6 + 33, 120.0).0, BAR * 7);
}

/// The scene that is there takes a wait away, a later request takes the place
/// of the first, and the scene on its way changes nothing.
#[test]
fn requests_replace_each_other() {
    let mut scene = scene(3);
    scene.ask(1);
    scene.ask(2);
    assert_eq!(scene.state().coming, Some(2));
    scene.ask(0);
    assert_eq!(scene.state().coming, None);
    // Asked for at rest, the scene that is there brings the controls back.
    scene.ask(0);
    assert_eq!(scene.state().coming, Some(0));
    scene.ask(1);
    scene.step(BAR, &at(BAR, 120.0, true), false);
    scene.ask(1);
    assert_eq!(scene.bar.waiting(), None);
    let step = scene.step(BAR * 2, &at(BAR * 2, 120.0, true), false);
    assert_eq!(step.start, None);
    assert_eq!(step.travel, Some(0.25));
}

/// Two quick presses of Next go two scenes on, and it goes round.
#[test]
fn next_counts_from_the_last_request() {
    let mut scene = scene(3);
    for _ in 0..2 {
        scene.read(1.0, 0.0, None);
        scene.read(0.0, 0.0, None);
    }
    assert_eq!(scene.state().coming, Some(2));
    scene.read(1.0, 0.0, None);
    assert_eq!(scene.bar.asked(), 0);
    scene.read(0.0, 1.0, None);
    assert_eq!(scene.bar.asked(), 2);
}

/// Seconds run while the transport is stopped, and bars are a cut.
#[test]
fn a_stopped_transport() {
    let still = at(0, 120.0, false);
    let mut scene = scene(2);
    scene.ask(1);
    assert!(scene.step(0, &still, false).arrived.is_some());
    scene.set_param(UNIT, 2.0);
    scene.ask(0);
    assert_eq!(scene.step(32, &still, false).travel, Some(0.0));
    assert_eq!(scene.step(32 + 96_000, &still, false).travel, Some(0.5));
    assert!(scene.step(32 + 192_000, &still, false).arrived.is_some());
}

/// A copy that follows shows the same scene, fires Done with it, and has no
/// work of its own.
#[test]
fn a_follower_shows_the_same() {
    let (mut first, mut copy) = (scene(2), scene(2));
    copy.follow(&first.state());
    first.ask(1);
    first.set_param(MORPH, 0.0);
    first.step(BAR, &at(BAR, 120.0, true), false);
    copy.follow(&first.state());
    assert!(copy.bar.take_done());
    assert_eq!(copy.state().there, 1);
    assert_eq!(copy.wake(0, &at(0, 120.0, true), true), None);
}

/// Setting the letter ends a change.
#[test]
fn setting_the_letter_ends_the_change() {
    let mut scene = scene(2);
    scene.ask(1);
    scene.step(BAR, &at(BAR, 120.0, true), false);
    scene.set_param(OWN.scene, 0.0);
    assert_eq!(scene.state().coming, None);
    let step = scene.step(BAR + 32, &at(BAR + 32, 120.0, true), false);
    assert!(step.placed, "and the bar goes to it with no control moved");
    assert_eq!(scene.wake(0, &at(0, 120.0, true), false), None);
}
