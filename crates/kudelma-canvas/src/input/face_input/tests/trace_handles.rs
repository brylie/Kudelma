//! How a time trace's handle moves (module-faces.md, Handles on a time trace).

use super::*;
use crate::face::Archetype;

/// A time trace with one level handle on knob 1, whose twin has the value 0 at
/// the plot's foot and 1 at its top, or the other way round when it `falls`.
fn traced(falls: bool) -> (Scene, PanelValues) {
    let level = HandleView {
        upright: true,
        ..handle(1, None)
    };
    let mut module = face_module(vec![level]);
    let WidgetViewKind::Face(face) = &mut module.panel.widgets[0].kind else {
        panic!("a face");
    };
    face.archetype = Archetype::TimeTrace { lane: true };
    face.readout_rows = 0;
    let mut values = values(&[HandlePlace { x: 0.0, ..MIDDLE }]);
    let mut shown = values.get(1, 0).unwrap().clone();
    let value = shown.face.as_mut().unwrap();
    value.travel = vec![Some([0.0, 1.0])];
    value.falls = vec![falls];
    values.set(1, 0, shown);
    (Scene::new(vec![module], Vec::new()), values)
}

/// A drag up by a quarter of the plot moves the value a quarter of the axis,
/// up is less on a handle that falls, a drag past the plot's end stops there,
/// and one sideways does nothing. The axis is held before the value moves.
#[test]
fn a_trace_handle_follows_the_pointer_up_and_down() {
    for (falls, up) in [(false, 0.25), (true, -0.25)] {
        let (scene, values) = traced(falls);
        let selected = BTreeSet::from([1]);
        let canvas = CanvasModel::new(&scene, &selected).values(&values);
        let (_, layout, value) = canvas.face_parts(1, 0).unwrap();
        let start = canvas.part_position(1, 1, ControlPart::Main);
        let height = crate::face::time_trace::plot_height(&layout, true);
        let place = value.handles[0];
        let drag = |dx: f32, dy: f32| {
            let now = Instant::now();
            let mut state = CanvasInput::default();
            let at = state.camera.to_screen(layout.handle_centre(place));
            drive(&canvas, &mut state, &Event::Pointer(PointerEvent::Moved), at, now);
            let press = Event::Pointer(PointerEvent::Pressed(PointerButton::Left));
            drive(&canvas, &mut state, &press, at, now);
            let to = Point::new(at.x + dx, at.y + dy);
            drive(&canvas, &mut state, &Event::Pointer(PointerEvent::Moved), to, now)
        };
        let events = drag(0.0, -0.25 * height);
        let moved = set(&events);
        assert_eq!(moved.len(), 1, "{moved:?}");
        assert!((moved[0].1 - (start + up)).abs() < 1e-4, "falls {falls}: {moved:?}");
        let held = events.iter().position(|e| matches!(e, CanvasEvent::HoldAxis { .. }));
        let sent = events.iter().position(|e| matches!(e, CanvasEvent::SetControl { .. }));
        assert!(held.is_some() && held < sent, "the axis is held first: {events:?}");
        let end = set(&drag(0.0, -3.0 * height));
        assert_eq!(end[0].1, if falls { 0.0 } else { 1.0 }, "it stops at the end");
        assert!(set(&drag(60.0, 0.0)).is_empty(), "sideways");
    }
}

/// The row under a time trace says its first handle, the level, at rest and
/// while no handle shows, and else the picked one's (module-faces.md, Handles
/// on a time trace).
#[test]
fn a_time_traces_row_says_its_level_at_rest() {
    let (scene, values) = traced(false);
    let WidgetViewKind::Face(mut face) = scene.module(1).unwrap().panel.widgets[0].kind.clone() else {
        panic!("a face");
    };
    face.handles = vec![handle(1, None), handle(2, None)];
    let mut value = values.get(1, 0).unwrap().face.clone().unwrap();
    value.handles = vec![MIDDLE, MIDDLE];
    value.readouts = ["Threshold", "Width"].map(|name| (name.into(), "0.50".into())).to_vec();
    let row = |value: &crate::face::FaceValue, picked| crate::face::readouts(&face, value, picked, 1);
    assert_eq!(row(&value, None), [[0]]);
    assert_eq!(row(&value, Some(1)), [[1]]);
    for place in &mut value.handles {
        place.shown = false;
    }
    assert_eq!(row(&value, None), [[0]], "with a cable");
    assert_eq!(row(&value, Some(1)), [[0]], "a hidden handle is not picked");
}

/// Only the handle in use has a line, across the whole plot at its level, so
/// it does not hang in empty space before the trace reaches it
/// (module-faces.md, Handles on a time trace).
#[test]
fn only_the_handle_in_use_has_a_level_line() {
    let (scene, values) = traced(false);
    let selected = BTreeSet::new();
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let (_, layout, value) = canvas.face_parts(1, 0).unwrap();
    let mut value = value.clone();
    value.picture = crate::face::FacePicture::TimeTrace;
    let style = &kudelma_style::DARK;
    let place = value.handles[0];
    let dashes = |lit: bool| -> Vec<Rect> {
        let shapes = crate::face::handle::marks(&layout, &value, (0, place), lit, style);
        let rects = shapes.iter().map(|shape| {
            let [x, y, width, height] = shape.rect();
            Rect::new(Point::new(x, y), Size::new(width, height))
        });
        let thin = style.faces.cutoff_line.width;
        rects.filter(|rect| (rect.height - thin).abs() < 1e-3).collect()
    };
    assert!(dashes(false).is_empty(), "a small handle has no line");
    let line = dashes(true);
    let (first, last) = (line.first().expect("a line"), line.last().expect("a line"));
    let plot = layout.plot;
    assert_eq!(first.x, plot.x);
    let gap = style.faces.cutoff_line.dash[1];
    assert!(last.x + last.width >= plot.x + plot.width - gap - 1e-3);
    let level = layout.handle_centre(place).y;
    assert!(line.iter().all(|r| (r.y + r.height * 0.5 - level).abs() < 1e-3));
}
