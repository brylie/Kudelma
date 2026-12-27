//! Tests for the step answer in the app, on Slew (module-faces.md, The step
//! answer).

use super::*;
use kudelma_core::param;
use kudelma_modules::{io, level::SLEW, math};

/// Slew's step answer.
fn step() -> StepDraw {
    SLEW.face().unwrap().1.time_trace().unwrap().step.unwrap()
}

/// Slew's parameters at these times, in seconds.
fn times_at(rise: f32, fall: f32) -> Vec<f32> {
    let mut params: Vec<f32> = SLEW.params.iter().map(|p| p.default).collect();
    params[param!(SLEW, "rise").index()] = rise;
    params[param!(SLEW, "fall").index()] = fall;
    params
}

/// Slew's face at these times, on the axis a drag holds.
fn at(rise: f32, fall: f32, held: Option<f32>) -> FaceValue {
    let (controller, id) = crate::faces::tests::one(&SLEW);
    let mut node = controller.graph().node(id).unwrap().clone();
    node.params = times_at(rise, fall);
    value(&SLEW, SLEW.face().unwrap().1, step(), &node, held)
}

/// The axis takes steps of 1, 2, and 5 and always leaves room for both
/// slopes, over the whole range of the two times.
#[test]
fn the_axis_steps_and_fits_both_slopes() {
    let axis = |rise, fall| seconds(&SLEW, step(), &times_at(rise, fall));
    assert!((axis(0.05, 0.05) - 0.2).abs() < 1e-6);
    assert!((axis(0.12, 0.2) - 0.5).abs() < 1e-6);
    assert!((axis(0.2, 0.12) - 0.5).abs() < 1e-6, "the longer one decides");
    assert!((axis(0.44, 0.1) - 1.0).abs() < 1e-6, "a full slope keeps its axis");
    assert!((axis(10.0, 0.0005) - 50.0).abs() < 1e-3);
    for n in 0..=60 {
        let time = 0.0005 * 10f32.powf(n as f32 / 60.0 * 20_000f32.log10());
        let share = time / axis(time, 0.0005);
        assert!(share <= LONGEST * 1.0001 && share > LONGEST / 2.6, "{time}: {share}");
    }
}

/// Each slope takes its share of the axis, and each handle stands where its
/// slope ends: Rise's at the top, Fall's on the floor.
#[test]
fn each_handle_stands_at_the_end_of_its_slope() {
    let value = at(0.12, 0.2, None);
    let [rise, fall] = [value.handles[0], value.handles[1]];
    assert!((rise.x - (EDGES[0] + 0.24)).abs() < 1e-5 && rise.y == 1.0);
    assert!((fall.x - (EDGES[1] + 0.4)).abs() < 1e-5 && fall.y.abs() < 1e-6);
    assert!(rise.shown && fall.shown);
    let points = &value.curves[0].points;
    assert_eq!(points[2], [rise.x, rise.y]);
    assert_eq!(points[4], [fall.x, fall.y]);
    // A drag's axis stays, so the handle moves along it.
    let held = at(0.06, 0.2, Some(0.5));
    assert!((held.handles[0].x - (EDGES[0] + 0.12)).abs() < 1e-5);
}

/// A slope too slow for a held axis is cut where the step turns, and the way
/// down starts from the height it reached; nothing leaves the picture.
#[test]
fn a_slope_too_slow_for_the_axis_is_cut() {
    let points = at(0.48, 1.0, Some(0.5)).curves[0].points.clone();
    assert!((points[2][0] - EDGES[1]).abs() < 1e-5, "{points:?}");
    assert!((points[2][1] - 0.5).abs() < 1e-5);
    assert!((points[4][0] - 1.0).abs() < 1e-5 && points[4][1] > 0.0);
    assert!(points.iter().flatten().all(|v| (0.0..=1.0001).contains(v)));
}

/// The words say the step, how long the axis is, and both times.
#[test]
fn the_words_say_the_step_and_both_times() {
    assert_eq!(
        at(0.12, 0.2, None).line,
        "Slew time trace. One step up and down, 500 ms across. Rise 120 ms, fall 200 ms."
    );
}

/// Modulated times draw their own slopes on the set axis, and none while
/// they agree.
#[test]
fn modulated_times_share_the_set_axis() {
    let set = times_at(0.12, 0.2);
    assert!(live_points(&SLEW, step(), (&set, &set), None).is_empty());
    let live = live_points(&SLEW, step(), (&set, &times_at(0.06, 0.2)), None);
    assert!((live[2][0] - (EDGES[0] + 0.12)).abs() < 1e-5, "{live:?}");
}

/// The step stands while nothing is cabled into Slew; a cable brings the
/// trace in its place, with no handle, and taking the cable away brings the
/// step back.
#[test]
fn a_cable_in_brings_the_trace() {
    use crate::faces::{Port, cabled};
    let (mut controller, slew) = crate::faces::tests::one(&SLEW);
    let source = controller.add_module(&math::CONSTANT).unwrap();
    let out = controller.add_module(&io::AUDIO_OUT).unwrap();
    controller.connect_named(slew, "out", out, "in").unwrap();
    let shown = |controller: &kudelma_core::Controller| {
        let node = controller.graph().node(slew).unwrap();
        let patched = cabled(controller.graph(), slew, &SLEW);
        assert_eq!(
            patched(Port::In("in")),
            !crate::time_traces::trace_faces(controller, &[slew.0]).is_empty(),
            "a trace is asked for only with a cable in"
        );
        let face = SLEW.face().unwrap().1;
        crate::faces::value(&SLEW, face, node, 48_000.0, crate::faces::tests::TEMPO, &patched)
    };
    assert!(matches!(shown(&controller).picture, FacePicture::Wave(_)));
    controller.connect_named(source, "out", slew, "in").unwrap();
    let trace = shown(&controller);
    assert!(matches!(trace.picture, FacePicture::TimeTrace));
    assert!(trace.handles.iter().all(|handle| !handle.shown));
    let input = kudelma_core::InputRef { module: slew, port: 0 };
    controller.disconnect(input).unwrap();
    assert!(matches!(shown(&controller).picture, FacePicture::Wave(_)));
}

/// During a drag of Rise's handle the axis keeps the width it had, as an
/// Envelope's does, so the handle stays under the pointer. It is chosen again
/// when the handle is let go, not before.
#[test]
fn the_axis_holds_still_during_a_drag() {
    use crate::ui_test::Ui;
    use kudelma_ui_core::Point;
    let mut app = crate::tests::app();
    let slew = app.session.controller.add_module(&SLEW).unwrap();
    app.commit();
    let mut ui = Ui::with_app(app);
    ui.centre_on(slew.0);
    let params = |ui: &Ui| ui.app().session.controller.graph().node(slew).unwrap().params.clone();
    let across = |ui: &Ui| {
        let value = ui.app().session.values.get(slew.0, 0).unwrap();
        value.face.as_ref().unwrap().parts[1].clone()
    };
    let snapshot = ui.app().ui_snapshot();
    let tile = snapshot.tiles.iter().find(|t| t.id == slew.0).unwrap();
    let target = tile.widgets[0].handles[0];
    let middle = Point::new(target.x + target.width / 2.0, target.y + target.height / 2.0);
    let handle = crate::faces::tests::on_screen(&mut ui, middle);
    let (first, before) = (across(&ui), seconds(&SLEW, step(), &params(&ui)));
    ui.move_to(handle);
    ui.press();
    for n in 1..=8 {
        ui.move_to(Point::new(handle.x + 15.0 * n as f32, handle.y));
        assert_eq!(across(&ui), first, "move {n}");
    }
    let after = seconds(&SLEW, step(), &params(&ui));
    assert!(after > before, "far enough to need a longer axis: {after}");
    ui.release();
    assert_ne!(across(&ui), first, "chosen again on the release");
}
