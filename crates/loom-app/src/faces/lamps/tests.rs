use super::*;
use loom_core::param;
use loom_modules::logic::STEP_SELECT;
use loom_modules::route::{DISTRIBUTOR, SELECTOR};

/// A new app with `descriptor` added, the module's id, and the index of
/// its face widget.
fn with_face(descriptor: &'static ModuleDescriptor) -> (crate::App, ModuleId, usize) {
    let mut app = crate::tests::app();
    let id = app.session.controller.add_module(descriptor).unwrap();
    let widget = descriptor
        .panel
        .widgets
        .iter()
        .position(|w| w.face_spec().is_some())
        .expect("a lamp column");
    (app, id, widget)
}

/// Readings in which the face read `values`, in its read order.
fn readings(id: ModuleId, widget: usize, values: &[f32]) -> FaceReadings {
    let mut readings = FaceReadings::default();
    for (read, value) in values.iter().enumerate() {
        readings.reads.insert((id.0, widget, read), *value);
    }
    readings
}

/// The column's live part and its words for `values` read.
fn live_and_words(app: &crate::App, id: ModuleId, widget: usize, values: &[f32]) -> (LampsLive, String) {
    let node = app.session.controller.graph().node(id).unwrap();
    let face = node.descriptor.panel.widgets[widget].face_spec().unwrap();
    let live = live(id, widget, face, node, &readings(id, widget, values));
    let words = live_words(node.descriptor, face, &live);
    (live, words)
}

/// The cells lit, from 0.
fn lit(live: &LampsLive) -> Vec<usize> {
    live.lit().collect()
}

/// A port read counts from 1, and only a port in use names a cell.
#[test]
fn a_port_counts_from_one() {
    assert_eq!(cell(0.0, 4), None);
    assert_eq!(cell(1.0, 4), Some(0));
    assert_eq!(cell(4.0, 4), Some(3));
    assert_eq!(cell(5.0, 4), None);
}

/// Step Select lights exactly the cell of the step that is high, and none
/// while not enabled, with its own words for each (module-faces.md, The
/// lamp column).
#[test]
fn step_select_lights_its_step_and_none_while_off() {
    let (app, id, widget) = with_face(&STEP_SELECT);
    for step in 1..=4 {
        let (live, words) = live_and_words(&app, id, widget, &[step as f32]);
        assert_eq!(lit(&live), [step - 1]);
        assert_eq!(live.fills[step - 1], 1.0);
        assert_eq!(words, format!("Gate {step} high."));
    }
    let (live, words) = live_and_words(&app, id, widget, &[0.0]);
    assert!(lit(&live).is_empty());
    assert_eq!(words, "Off: Enable is low.");
}

/// The picture has a cell for each step in use, and its rows are the
/// eight gates at every count, so the tile never changes size.
#[test]
fn the_cells_follow_the_count_and_the_rows_do_not() {
    let (mut app, id, _) = with_face(&STEP_SELECT);
    let face = STEP_SELECT.face().unwrap().1;
    for steps in [2.0, 4.0, 8.0] {
        let c = &mut app.session.controller;
        c.set(id, param!(STEP_SELECT, "steps"), steps).unwrap();
        let node = app.session.controller.graph().node(id).unwrap();
        let FacePicture::Lamps(picture) = value(&STEP_SELECT, face, node).picture else {
            panic!("a lamp picture");
        };
        assert_eq!(picture.cells, steps as usize);
        assert_eq!(picture.rows, 8);
    }
}

/// A read past the count, as just after Steps is turned down, lights
/// nothing rather than a cell that is not drawn.
#[test]
fn a_read_past_the_count_lights_nothing() {
    let (mut app, id, widget) = with_face(&STEP_SELECT);
    let c = &mut app.session.controller;
    c.set(id, param!(STEP_SELECT, "steps"), 2.0).unwrap();
    let (live, _) = live_and_words(&app, id, widget, &[5.0]);
    assert!(lit(&live).is_empty());
}

/// The Selector lights its pick whole when no fade runs, and during a
/// fade lights the pick by how far the fade has gone and the input it
/// leaves by the rest, saying which way it fades.
#[test]
fn a_selector_fade_lights_two_cells_in_part() {
    let (app, id, widget) = with_face(&SELECTOR);
    let (live, words) = live_and_words(&app, id, widget, &[2.0, 0.0, 1.0]);
    assert_eq!(lit(&live), [1]);
    assert_eq!(words, "In 2 passes.");
    let (live, words) = live_and_words(&app, id, widget, &[2.0, 1.0, 0.3]);
    assert_eq!(lit(&live), [0, 1]);
    assert!((live.fills[1] - 0.3).abs() < 1e-6 && (live.fills[0] - 0.7).abs() < 1e-6);
    assert_eq!(words, "Fading from In 1 to In 2.");
}

/// The Distributor's column speaks of its outputs.
#[test]
fn a_distributor_names_its_outputs() {
    let (app, id, widget) = with_face(&DISTRIBUTOR);
    let (_, words) = live_and_words(&app, id, widget, &[3.0, 0.0, 1.0]);
    assert_eq!(words, "Out 3 gets the input.");
    let (_, words) = live_and_words(&app, id, widget, &[3.0, 1.0, 0.5]);
    assert_eq!(words, "Fading from Out 1 to Out 3.");
}

/// The still words carry the face's name, its mode, and the count: "4
/// inputs." with the Selector at its defaults.
#[test]
fn the_still_words_name_the_mode_and_the_count() {
    let (app, id, _) = with_face(&SELECTOR);
    let node = app.session.controller.graph().node(id).unwrap();
    let face = SELECTOR.face().unwrap().1;
    let value = value(&SELECTOR, face, node);
    assert_eq!(value.line, "Selector lamp column, Step mode. 4 inputs.");
}

/// Plays Step Select on the bar at 240 BPM in 4/4 with 8 steps, a step
/// every 125 ms, for 3 s, as the window does: a frame every 33 ms, with its
/// lights. Gives the time in ms of each frame where the lit cell changed.
fn play(reduced: crate::preferences::ReducedMotion) -> Vec<u64> {
    use std::time::Duration;
    let (mut app, id, widget) = with_face(&STEP_SELECT);
    app.clock = crate::clock::Clock::stepped(std::time::Instant::now());
    let transport = app.session.controller.transport_module().expect("a Transport");
    let c = &mut app.session.controller;
    c.set(id, param!(STEP_SELECT, "steps"), 8.0).unwrap();
    c.set(transport, param!(loom_modules::transport::TRANSPORT, "tempo"), 240.0)
        .unwrap();
    c.set(transport, param!(loom_modules::transport::TRANSPORT, "run"), 1.0)
        .unwrap();
    app.commit();
    let _ = app.send(crate::Message::Canvas(loom_canvas::CanvasEvent::VisibleDisplays(vec![
        id.0,
    ])));
    let _ = app.send(crate::Message::Preferences(crate::settings::Message::ReducedMotion(
        reduced,
    )));
    let watch = app.watched_lights().expect("the face reads its displays");
    let mut tracker = crate::lights::Tracker::default();
    let start = std::time::Instant::now();
    let mut changes = Vec::new();
    let mut last = None;
    for n in 0..90_u64 {
        app.process(1_584);
        let readings: Vec<f32> = watch.read().iter().map(|&(_, r)| r).collect();
        let now = start + Duration::from_millis(n * 33);
        if let Some(change) = tracker.read(&watch.lights, &readings, now) {
            let _ = app.send(crate::Message::Lights(change.snapshot));
        }
        let _ = app.send(crate::Message::LiveFrame);
        let lit = app.session.values.lamps_live(id.0, widget).and_then(|live| live.now);
        if lit.is_some() && lit != last {
            changes.push(n * 33);
            last = lit;
        }
        app.clock.advance(Duration::from_millis(33));
    }
    changes
}

/// With full motion the lit cell moves with each step, each held at least
/// 100 ms as a readout is. With motion reduced it moves only at a 250 ms
/// step, so at most every 250 ms (module-faces.md, The lamp column,
/// Holding and Reduced motion).
#[test]
fn with_reduced_motion_the_lamps_step_every_250_ms() {
    use crate::preferences::ReducedMotion;
    let full = play(ReducedMotion::Off);
    assert!(full.len() >= 12, "the cell moves with the steps: {full:?}");
    for pair in full.windows(2) {
        assert!(pair[1] - pair[0] >= 99, "each held 100 ms: {full:?}");
    }
    let reduced = play(ReducedMotion::On);
    assert!(reduced.len() >= 5, "it still moves: {reduced:?}");
    assert!(reduced.len() < full.len(), "it moves less: {reduced:?}");
    for pair in reduced.windows(2).skip(1) {
        assert!(pair[1] - pair[0] >= 231, "at most every 250 ms: {reduced:?}");
    }
    for ms in reduced.iter().skip(1) {
        assert!(ms % 250 < 33, "only at a step, at {ms} ms: {reduced:?}");
    }
}
