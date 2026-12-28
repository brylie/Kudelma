//! Tests for the decay face in the app: its glow, its two numbers, the edge at
//! the values that play, and its light.

use super::*;
use crate::faces::tests::one;
use kudelma_core::{FaceDraw, input, output, param_index};
use kudelma_modules::{fx::reverb::REVERB, io::AUDIO_OUT, osc::NOISE};

const TEMPO: Tempo = Tempo {
    bpm: 120.0,
    quarters_per_bar: 4.0,
};

/// The Reverb's face and what it draws.
fn face() -> (usize, &'static FaceSpec, DecayDraw) {
    let (widget, face) = REVERB.face().unwrap();
    let FaceDraw::Decay(draw) = face.draws else {
        panic!("a decay face");
    };
    (widget, face, draw)
}

/// The Reverb's picture with `changes` set.
fn picture(changes: &[(usize, f32)]) -> DecayPicture {
    let (controller, id) = one(&REVERB);
    let mut node = controller.graph().node(id).unwrap().clone();
    for &(index, to) in changes {
        node.params[index] = to;
    }
    match value(&REVERB, &face().2, &node, (48_000.0, TEMPO), 1).picture {
        FacePicture::Decay(picture) => picture,
        other => panic!("{other:?}"),
    }
}

/// The two numbers are the knobs' own words, and there are no other words.
#[test]
fn the_two_numbers_are_the_knobs_own() {
    let plain = picture(&[]);
    assert_eq!(plain.times, ["20.0 ms", "2.8 s"]);
    assert!(plain.mesh.is_some());
    let long = picture(&[(param_index!(REVERB, "decay"), 10.0)]);
    assert_eq!(long.times[1], "10.0 s");
    assert!(long.ends[1] > plain.ends[1]);
}

/// The dashed edge is there only while the values that play are not the set
/// ones (module-faces.md, The decay face).
#[test]
fn the_dashed_edge_shows_only_what_moves() {
    let (_, _, draw) = face();
    let set: Vec<f32> = REVERB.params.iter().map(|spec| spec.default).collect();
    assert!(live_points(&draw, (&set, &set), 48_000.0).is_empty());
    let mut played = set.clone();
    played[param_index!(REVERB, "decay")] = 10.0;
    assert!(!live_points(&draw, (&set, &played), 48_000.0).is_empty());
}

/// The light runs with the module's own reading, rests with it, and with
/// reduced motion is a still glow in its place.
#[test]
fn the_light_follows_the_modules_reading() {
    let (controller, id) = one(&REVERB);
    let node = controller.graph().node(id).unwrap();
    let (widget, spec, draw) = face();
    let read = spec.reads.iter().position(|read| *read == draw.edge).unwrap();
    let now = |share: f32, reduced: bool| {
        let mut readings = FaceReadings {
            reduced,
            ..FaceReadings::default()
        };
        readings.reads.insert((id.0, widget, read), share);
        live((id, node), widget, (spec, &draw), &readings)
    };
    assert!(!now(0.0, false).shows());
    assert!(!now(0.0, true).shows());
    let (early, late) = (now(0.2, false).at.unwrap(), now(0.9, false).at.unwrap());
    assert!(0.0 < early && early < late && late < 1.0);
    assert_eq!(now(0.5, true), DecayLive { at: None, glow: true });
    assert_eq!(
        live((id, node), widget, (spec, &draw), &FaceReadings::default()),
        DecayLive::default(),
        "before a reading"
    );
}

/// At 20 and 60 s, as at the default, the light is never drawn more than a
/// step behind its reading, so it moves evenly; near its end, where it hardly
/// moves, it asks for fewer frames than it is read. With reduced motion one
/// change lights it and one ends it (module-faces.md, The decay face).
#[test]
fn the_light_moves_evenly_at_a_long_decay() {
    let (controller, id) = one(&REVERB);
    let mut node = controller.graph().node(id).unwrap().clone();
    let interval = crate::lights::INTERVAL.as_secs_f32();
    for decay in [2.8, 20.0, 60.0] {
        node.params[param_index!(REVERB, "decay")] = decay;
        let run = Run::of(&node, face().0).unwrap();
        let reads = (decay / interval) as usize;
        let count = |reduced: bool| {
            let (mut last, mut shown, mut frames) = (run.step(0.0, reduced), 0.0, 0);
            for read in 1..reads {
                let share = read as f32 * interval / decay;
                let step = run.step(share, reduced);
                if step != last {
                    (last, shown) = (step, run.place(share));
                    frames += 1;
                }
                let behind = run.place(share) - shown;
                assert!(
                    reduced || behind <= 1.0 / STEPS,
                    "{decay} s, read {read}: {behind} behind"
                );
            }
            frames
        };
        assert_eq!(count(true), 1, "{decay} s, still");
        assert_eq!(run.step(0.0, true), 0);
        if decay > 10.0 {
            assert!(count(false) < reads * 2 / 3, "{decay} s: {} of {reads}", count(false));
        }
    }
}

/// Runs `app` for one frame of 33 ms, with the light thread's `tracker`
/// reading what the face reads, as it does. Returns whether a light changed.
fn frame(app: &mut crate::App, tracker: &mut crate::lights::Tracker) -> bool {
    app.process(1_584);
    let watch = app.watched_lights().expect("the face's read");
    let readings: Vec<f32> = watch.read().iter().map(|&(_, read)| read).collect();
    let change = tracker.read(&watch.lights, &readings, app.clock.now());
    let changed = change.is_some();
    if let Some(change) = change {
        tracker.sent(&change);
        let _ = app.send(crate::Message::Lights(change.snapshot));
    }
    app.clock.advance(std::time::Duration::from_millis(33));
    changed
}

/// An app with noise into a Reverb with a short decay, shown on the canvas.
/// Gives the ids of the noise and the Reverb.
fn sounding() -> (crate::App, ModuleId, ModuleId) {
    let mut app = crate::tests::app();
    app.clock = crate::clock::Clock::stepped(std::time::Instant::now());
    let controller = &mut app.session.controller;
    let noise = controller.add_module(&NOISE).unwrap();
    let reverb = controller.add_module(&REVERB).unwrap();
    controller
        .set_param(reverb, param_index!(REVERB, "decay"), 0.5)
        .unwrap();
    controller
        .connect_ports(noise, output!(NOISE, "out"), reverb, input!(REVERB, "in"))
        .unwrap();
    app.commit();
    let _ = app.send(crate::Message::Canvas(kudelma_canvas::CanvasEvent::VisibleDisplays(
        vec![reverb.0],
    )));
    (app, noise, reverb)
}

/// At the start of a run of 60 s the light thread sends the light at every
/// reading, since its place moves fast there, though its share of the decay
/// hardly does (module-faces.md, The decay face).
#[test]
fn a_long_run_starts_with_no_jumps() {
    let (mut app, _, reverb) = sounding();
    app.session
        .controller
        .set_param(reverb, param_index!(REVERB, "decay"), 60.0)
        .unwrap();
    app.refresh_values();
    let mut tracker = crate::lights::Tracker::default();
    frame(&mut app, &mut tracker);
    for read in 0..12 {
        assert!(frame(&mut app, &mut tracker), "read {read}");
    }
}

/// A light that moves, and a knob turned on another tile, build no point of
/// the glow; a turn of its own Decay builds it once (module-faces.md, The
/// decay face). When the sound stops the light finishes its run and rests,
/// and then the face asks for no more frames.
#[test]
fn only_the_modules_own_settings_build_the_glow() {
    let builds = || kudelma_canvas::stats::RenderCounts::this_thread().mesh_builds;
    let (mut app, noise, reverb) = sounding();
    let widget = face().0;
    let mut tracker = crate::lights::Tracker::default();
    let place = |app: &crate::App| app.session.values.decay_live(reverb.0, widget).and_then(|live| live.at);
    for _ in 0..3 {
        frame(&mut app, &mut tracker);
    }
    let (built, from) = (builds(), place(&app));
    let steady = app.session.values.steady_generation();
    for _ in 0..4 {
        assert!(frame(&mut app, &mut tracker), "the light moves");
    }
    assert!(from.is_some() && place(&app) > from, "{from:?} to {:?}", place(&app));
    assert_eq!(app.session.values.steady_generation(), steady, "nothing to build");
    assert_eq!(builds(), built, "a moving light");

    let turn = |app: &mut crate::App, module: ModuleId, param: usize, to: f32| {
        app.session.controller.set_param(module, param, to).unwrap();
        app.refresh_values();
    };
    turn(&mut app, noise, param_index!(NOISE, "colour"), 1.0);
    assert_eq!(builds(), built, "a knob on another tile");
    turn(&mut app, reverb, param_index!(REVERB, "output"), 0.5);
    turn(&mut app, reverb, param_index!(REVERB, "mix"), 0.5);
    assert_eq!(builds(), built, "Output and Mix, which it does not show");
    turn(&mut app, reverb, param_index!(REVERB, "decay"), 0.4);
    assert_eq!(builds(), built + 1, "its own Decay");
    let out = app.session.controller.add_module(&AUDIO_OUT).unwrap();
    app.commit();
    let built = builds();
    app.session
        .controller
        .connect_ports(reverb, output!(REVERB, "out"), out, input!(AUDIO_OUT, "in"))
        .unwrap();
    app.commit();
    app.session
        .controller
        .disconnect(kudelma_core::InputRef { module: out, port: 0 })
        .unwrap();
    app.commit();
    assert_eq!(builds(), built, "a first cable on Out, and none again");

    app.session.controller.remove_module(noise).unwrap();
    app.commit();
    for _ in 0..30 {
        frame(&mut app, &mut tracker);
    }
    assert_eq!(place(&app), None, "at rest");
    assert!(!frame(&mut app, &mut tracker), "no frame at rest");
}
