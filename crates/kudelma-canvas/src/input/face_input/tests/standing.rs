//! A handle takes no press and no focus while it has nowhere to stand.

use super::*;

/// The values of a face with two handles, the second shown or not.
fn two(shown: bool) -> PanelValues {
    let second = HandlePlace {
        x: 0.8,
        shown,
        ..MIDDLE
    };
    values(&[MIDDLE, second])
}

/// A handle whose face says it does not show takes no press and no focus,
/// though its knob twin shows.
#[test]
fn a_handle_with_nowhere_to_stand_is_not_there() {
    let scene = Scene::new(vec![face_module(vec![handle(1, None), handle(2, None)])], Vec::new());
    let selected = BTreeSet::from([1]);
    for shown in [true, false] {
        let values = two(shown);
        let canvas = CanvasModel::new(&scene, &selected).values(&values);
        let (_, layout, value) = canvas.face_parts(1, 0).expect("the face");
        let at = centre(&layout, value.handles[1]);
        assert_eq!(canvas.handle_at(1, at).is_some(), shown);
        assert_eq!(canvas.handle_shown(1, 0, 1), shown);
        assert!(canvas.handle_shown(1, 0, 0), "the other stays");
    }
}

/// A drag is no click: a second press soon after it on the same handle starts
/// a drag and resets nothing. Two presses with only a small shake between them still reset.
#[test]
fn a_press_soon_after_a_drag_resets_nothing() {
    let place = HandlePlace { x: 0.4, ..MIDDLE };
    let scene = Scene::new(vec![face_module(vec![handle(1, None)])], Vec::new());
    let selected = BTreeSet::from([1]);
    let values = values(&[place]);
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let (_, layout, _) = canvas.face_parts(1, 0).expect("the face");
    for (across, resets) in [(40.0, false), (2.0, true)] {
        let mut state = CanvasInput::default();
        let (at, now) = (state.camera.to_screen(centre(&layout, place)), Instant::now());
        let to = Point::new(at.x + across, at.y);
        let mut send = |event, at| drive(&canvas, &mut state, &Event::Pointer(event), at, now);
        send(PointerEvent::Moved, at);
        send(PointerEvent::Pressed(PointerButton::Left), at);
        send(PointerEvent::Moved, to);
        send(PointerEvent::Released(PointerButton::Left), to);
        send(PointerEvent::Moved, at);
        let events = send(PointerEvent::Pressed(PointerButton::Left), at);
        let reset = events
            .iter()
            .any(|event| matches!(event, CanvasEvent::ResetControl { .. }));
        assert_eq!(reset, resets, "{across} px: {events:?}");
    }
}
