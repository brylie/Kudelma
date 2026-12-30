//! Tests for how a handle looks and is taken: its glow, and when it shows
//! (module-faces.md, The look of a handle).

use super::*;

/// A handle glows while the pointer is over it, and through a drag that
/// leaves it; the keys alone give no glow (module-faces.md, The look of a
/// handle).
#[test]
fn a_handle_glows_under_the_pointer_and_while_dragged() {
    let scene = Scene::new(vec![face_module(vec![handle(1, None)])], Vec::new());
    let selected = BTreeSet::from([1]);
    let values = values(&[MIDDLE]);
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let glow = kudelma_ui::paint::packed(DARK.handle_glow());
    let glows = |state: &CanvasInput| {
        let shapes = canvas.overlay(state, &LinesCache::default()).shapes;
        shapes.iter().filter(|s| s.border() == glow).count()
    };
    let mut state = CanvasInput {
        focus: FocusState::at(1, 0, true, FocusMode::Browse),
        ..CanvasInput::default()
    };
    assert_eq!(glows(&state), 0, "focused, with no pointer on it");
    let (_, layout, _) = canvas.face_parts(1, 0).expect("the face");
    let centre = state.camera.to_screen(centre(&layout, MIDDLE));
    let now = Instant::now();
    let send = |state: &mut CanvasInput, event, at| {
        drive(&canvas, state, &Event::Pointer(event), at, now);
    };
    send(&mut state, PointerEvent::Moved, centre);
    assert_eq!(glows(&state), 1, "under the pointer");
    send(&mut state, PointerEvent::Pressed(PointerButton::Left), centre);
    let away = Point::new(centre.x + 60.0, centre.y);
    send(&mut state, PointerEvent::Moved, away);
    assert!(!matches!(state.hover, Some(Hit::Handle { .. })), "the pointer left it");
    assert_eq!(glows(&state), 1, "while it is dragged");
    send(&mut state, PointerEvent::Released(PointerButton::Left), away);
    assert_eq!(glows(&state), 0, "let go");
}

/// A tile whose face is a map with one reticle, which knobs 1 and 2 move, and
/// its values.
fn map() -> (Scene, PanelValues) {
    let mut module = face_module(vec![handle(1, Some(2))]);
    if let WidgetViewKind::Face(face) = &mut module.panel.widgets[0].kind {
        face.archetype = crate::face::Archetype::StateSpace {
            signal: kudelma_style::SignalRole::Modulation,
            path: crate::PathForm::Point,
            timed: false,
        };
        face.readout_rows = 0;
    }
    let picture = crate::face::FacePicture::StateSpace(crate::StatePicture {
        signal: kudelma_style::SignalRole::Modulation,
        runs: Vec::new(),
        live: Vec::new(),
        held: None,
        marks: Vec::new(),
        moving: false,
        image: false,
    });
    let mut values = values(&[MIDDLE]);
    for (knob, text) in [(1, "0.30"), (2, "-0.20")] {
        let mut value = values.get(1, knob).cloned().expect("a knob");
        value.text = text.into();
        values.set(1, knob, value);
    }
    values.set(
        1,
        0,
        WidgetValue {
            face: Some(FaceValue {
                handles: vec![MIDDLE],
                picture,
                ..FaceValue::default()
            }),
            ..WidgetValue::default()
        },
    );
    (Scene::new(vec![module], Vec::new()), values)
}

/// While the pointer is on a reticle, or the keys are, the two controls it
/// moves show their values in the value colour. At rest they show their names.
/// The keys' ring goes round the reticle and not round the map
/// (module-faces.md, The look of a handle).
#[test]
fn a_reticles_numbers_are_lit_with_it() {
    use kudelma_ui::paint::testing::{Painted, Recorder};
    let (scene, values) = map();
    let selected = BTreeSet::from([1]);
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let lit = |state: &CanvasInput| {
        let mut recorder = Recorder::default();
        state.paint(
            &canvas,
            Rect::new(Point::ORIGIN, Size::new(800.0, 600.0)),
            &mut recorder,
        );
        let texts = recorder.painted.into_iter().filter_map(|piece| match piece {
            Painted::Text { text, run } if run.colour == DARK.roles.value => Some(text),
            _ => None,
        });
        texts.collect::<Vec<_>>()
    };
    let (_, layout, _) = canvas.face_parts(1, 0).expect("the face");
    let mut state = CanvasInput::default();
    assert!(lit(&state).is_empty(), "at rest");
    let (at, now) = (state.camera.to_screen(centre(&layout, MIDDLE)), Instant::now());
    drive(&canvas, &mut state, &Event::Pointer(PointerEvent::Moved), at, now);
    assert_eq!(lit(&state), ["0.30", "-0.20"], "pointed at");

    let still = Still {
        focus: Some((1, 0)),
        ..Still::default()
    };
    let keyed = CanvasInput::still(&canvas, still, now);
    assert_eq!(lit(&keyed), ["0.30", "-0.20"], "with the keys");
    let blue = kudelma_ui::paint::packed(DARK.roles.focus);
    let shapes = canvas.overlay(&keyed, &LinesCache::default()).shapes;
    let rings: Vec<_> = shapes
        .iter()
        .filter(|shape| shape.border() == blue)
        .map(Shape::rect)
        .collect();
    assert!(!rings.is_empty(), "a focus ring");
    assert!(rings.iter().all(|ring| ring[2] < layout.area.width * 0.5), "{rings:?}");
}

/// A reticle shows with no player near, at the Full and the Reduced steps, and
/// the pointer over it is an open hand, which closes for the drag.
#[test]
fn a_reticle_always_shows_and_takes_a_hand() {
    let (scene, values) = map();
    let selected = BTreeSet::new();
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let ink = kudelma_ui::paint::packed(DARK.surfaces.text);
    let drawn = |zoom| {
        let mut state = CanvasInput::default();
        state.camera.zoom = zoom;
        let shapes = canvas.overlay(&state, &LinesCache::default()).shapes;
        shapes.iter().filter(|shape| shape.fill() == ink).count()
    };
    assert!(drawn(1.0) > 4, "a ring and four lines");
    assert_eq!(drawn(0.54), drawn(1.0), "at the reduced step too");
    let (_, layout, _) = canvas.face_parts(1, 0).expect("the face");
    let mut state = CanvasInput::default();
    let (at, now) = (state.camera.to_screen(centre(&layout, MIDDLE)), Instant::now());
    drive(&canvas, &mut state, &Event::Pointer(PointerEvent::Moved), at, now);
    assert_eq!(state.cursor(&canvas, true), Cursor::Grab);
    let press = Event::Pointer(PointerEvent::Pressed(PointerButton::Left));
    drive(&canvas, &mut state, &press, at, now);
    assert_eq!(state.cursor(&canvas, true), Cursor::Grabbing);
}

/// At rest a picture shows no handle and no line that belongs to one. With the
/// pointer anywhere in the picture all of them show, small and plain. The one
/// under the pointer is large and in the value colour, and through a drag that
/// leaves the picture they stay. They go when the pointer leaves the tile or
/// the window (module-faces.md, The look of a handle).
#[test]
fn handles_show_only_while_a_player_is_in_the_picture() {
    let scene = Scene::new(vec![face_module(vec![handle(1, None), handle(2, None)])], Vec::new());
    let selected = BTreeSet::new();
    let values = values(&[HandlePlace { x: 0.2, ..MIDDLE }, HandlePlace { x: 0.8, ..MIDDLE }]);
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let sides = |state: &CanvasInput| {
        let shapes = canvas.overlay(state, &LinesCache::default()).shapes;
        let handle = &DARK.faces.handle;
        let orange = kudelma_ui::paint::packed(DARK.roles.value);
        [(handle.size * handle.quiet, false), (handle.size, true)].map(|(side, lit)| {
            let sized = shapes.iter().filter(|s| (s.rect()[2] - side).abs() < 1e-3);
            sized
                .filter(|s| s.rect()[2] == s.rect()[3] && (s.fill() == orange) == lit)
                .count()
        })
    };
    let (_, layout, value) = canvas.face_parts(1, 0).expect("the face");
    let mut state = CanvasInput::default();
    let now = Instant::now();
    let shapes = canvas.overlay(&state, &LinesCache::default()).shapes;
    assert!(shapes.is_empty(), "none at rest, and no dashed line");
    let screen = |state: &CanvasInput, at| state.camera.to_screen(at);
    let send = |state: &mut CanvasInput, event, at| drive(&canvas, state, &Event::Pointer(event), at, now);
    let clear = screen(&state, Point::new(layout.plot.center_x(), layout.plot.y + 2.0));
    let first = screen(&state, centre(&layout, value.handles[0]));
    let outside = Point::new(-50.0, -50.0);
    send(&mut state, PointerEvent::Moved, clear);
    assert_eq!(sides(&state), [2, 0], "in the picture, on no handle");
    send(&mut state, PointerEvent::Moved, first);
    assert_eq!(sides(&state), [1, 1], "on the first");
    send(&mut state, PointerEvent::Pressed(PointerButton::Left), first);
    send(&mut state, PointerEvent::Moved, outside);
    assert_eq!(sides(&state), [1, 1], "a drag that left the picture");
    send(&mut state, PointerEvent::Released(PointerButton::Left), outside);
    assert_eq!(sides(&state), [0, 0], "let go outside");
    send(&mut state, PointerEvent::Moved, clear);
    assert_eq!(sides(&state), [2, 0]);
    send(&mut state, PointerEvent::LeftWindow, clear);
    assert_eq!(sides(&state), [0, 0], "out of the window");
}

/// The canvas asks for a redraw as the pointer enters a picture with handles,
/// leaves it for the rest of the tile, or leaves the window, so they come and go
/// at once, and not as it moves inside, where nothing changes.
#[test]
fn a_pointer_that_crosses_a_pictures_edge_redraws() {
    let scene = Scene::new(vec![face_module(vec![handle(1, None)])], Vec::new());
    let selected = BTreeSet::new();
    let values = values(&[HandlePlace { x: 0.2, ..MIDDLE }]);
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let (_, layout, _) = canvas.face_parts(1, 0).expect("the face");
    let mut state = CanvasInput::default();
    let mut redraws = |event, at| {
        let mut out = Reaction::default();
        let (screen, bounds) = (
            state.camera.to_screen(at),
            Rect::new(Point::ORIGIN, Size::new(800.0, 600.0)),
        );
        let event = Event::Pointer(event);
        canvas.handle(&mut state, Some(&event), Some(screen), bounds, Instant::now(), &mut out);
        out.redraw
    };
    let y = layout.plot.y + 2.0;
    let inside = Point::new(layout.plot.center_x(), y);
    let beside = Point::new(layout.area.x + layout.area.width + 2.0, y);
    redraws(PointerEvent::Moved, beside);
    assert!(redraws(PointerEvent::Moved, inside), "in");
    assert!(
        !redraws(PointerEvent::Moved, Point::new(inside.x + 3.0, y)),
        "along inside it"
    );
    assert!(redraws(PointerEvent::Moved, beside), "out to the tile");
    redraws(PointerEvent::Moved, inside);
    assert!(redraws(PointerEvent::LeftWindow, inside), "out of the window");
}

/// A handle's pointer shape gives the ways it moves, over it and through a
/// drag: sideways, up and down, or both (module-faces.md, The look of a
/// handle).
#[test]
fn the_pointer_says_which_way_a_handle_goes() {
    let mut level = handle(1, None);
    level.upright = true;
    let handles = [
        (handle(1, None), Cursor::ResizeHorizontal),
        (level, Cursor::ResizeVertical),
        (handle(1, Some(2)), Cursor::Crosshair),
    ];
    for (handle, shape) in handles {
        let scene = Scene::new(vec![face_module(vec![handle])], Vec::new());
        let selected = BTreeSet::new();
        let values = values(&[MIDDLE]);
        let canvas = CanvasModel::new(&scene, &selected).values(&values);
        let (_, layout, _) = canvas.face_parts(1, 0).expect("the face");
        let mut state = CanvasInput::default();
        let (at, now) = (state.camera.to_screen(centre(&layout, MIDDLE)), Instant::now());
        drive(&canvas, &mut state, &Event::Pointer(PointerEvent::Moved), at, now);
        assert_eq!(state.cursor(&canvas, true), shape, "over it");
        let press = Event::Pointer(PointerEvent::Pressed(PointerButton::Left));
        drive(&canvas, &mut state, &press, at, now);
        assert!(matches!(state.interaction, Interaction::Handle { .. }));
        assert_eq!(state.cursor(&canvas, true), shape, "dragged");
    }
}
