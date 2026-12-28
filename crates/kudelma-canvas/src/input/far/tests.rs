//! Tests of the canvas far out (zoom.md): the edges, the way out and back,
//! a tile as one target, and where names stand.

use super::*;
use crate::scene::{CableView, ModuleView, PanelView, PortShape, PortView, WidgetView};

/// The canvas's size in the tests.
const SIZE: Size = Size::new(1280.0, 720.0);

/// A tile with one input and one output at `x`, `y`.
fn module(id: u32, x: f32, y: f32) -> ModuleView {
    let port = || PortView {
        label: "p".into(),
        hover: crate::scene::HoverText::default(),
        signal: kudelma_style::SignalRole::Audio,
        shape: PortShape::Circle,
        badge: 0,
        follows_transport: None,
        unused: false,
        response: None,
    };
    ModuleView {
        size: None,
        unknown: false,
        voices: 1,
        id,
        title: format!("Module {id}"),
        hover: crate::scene::HoverText::default(),
        family: None,
        icon: None,
        position: Point::new(x, y),
        inputs: vec![port()],
        outputs: vec![port()],
        panel: PanelView::default(),
    }
}

/// A knob on a tile, so the keys can be on a control.
fn with_knob(mut tile: ModuleView) -> ModuleView {
    tile.panel = PanelView {
        width: 3,
        height: 3,
        widgets: vec![WidgetView {
            takes_modulation: true,
            level: false,
            joined: None,
            kind: WidgetViewKind::Knob { steps: 0 },
            x: 0,
            y: 0,
            label: String::new(),
            hover: crate::scene::HoverText::default(),
            hidden: false,
            exposed: false,
            inert: false,
            unused: None,
            given_size: None,
        }],
        ..PanelView::default()
    };
    tile
}

/// A cable from the first output of `from` to the first input of `to`.
fn cable(from: u32, to: u32) -> CableView {
    CableView {
        from: (from, 0),
        to: (to, 0),
        signal: kudelma_style::SignalRole::Audio,
        width: crate::CableWidth::Mono,
        delayed: false,
    }
}

/// Three tiles in a chain, far apart: 1 -> 2 -> 3, and 4 under 1.
fn scene() -> Scene {
    Scene::new(
        vec![
            with_knob(module(1, 0.0, 0.0)),
            module(2, 900.0, 0.0),
            module(3, 1800.0, 0.0),
            module(4, 0.0, 700.0),
        ],
        vec![cable(1, 2), cable(2, 3)],
    )
}

/// The canvas at the origin of the window.
fn bounds() -> Rect {
    Rect::new(Point::ORIGIN, SIZE)
}

/// Sends `event` with the pointer at `at`, at `now`.
fn send(
    model: &CanvasModel<'_>,
    state: &mut CanvasInput,
    event: &Event,
    at: Option<Point>,
    now: Instant,
) -> Vec<CanvasEvent> {
    let moment = Moment {
        pointer: at,
        bounds: bounds(),
        now,
    };
    state.handle(model, event, moment).events
}

/// One wheel step in (`y` above 0) or out.
fn wheel(y: f32) -> Event {
    Event::Pointer(PointerEvent::Scrolled(ScrollDelta::Lines { x: 0.0, y }))
}

/// A key press with no modifiers.
fn key(key: Key) -> Event {
    key_with(key, Modifiers::NONE)
}

/// A key press with `modifiers`.
fn key_with(key: Key, modifiers: Modifiers) -> Event {
    Event::Key(KeyEvent::Pressed {
        key,
        modifiers,
        repeat: false,
        text: None,
        code: kudelma_ui_core::Code::Other,
    })
}

/// A state with the tiles' camera at `zoom`, with tile 1's middle in the
/// middle of the view.
fn at_zoom(scene: &Scene, zoom: f32) -> CanvasInput {
    let mut state = CanvasInput::default();
    state.camera.zoom = zoom;
    let middle = scene.module(1).expect("tile 1").bounds().center();
    state.camera.centre(middle, SIZE);
    state
}

/// Which way the far edge was passed, each time it was.
fn changes(events: &[CanvasEvent]) -> Vec<bool> {
    let far = events.iter().filter_map(|event| match event {
        CanvasEvent::Far(far) => Some(*far),
        _ => None,
    });
    far.collect()
}

/// A press or a release of `button`.
fn button(button: PointerButton, down: bool) -> Event {
    Event::Pointer(if down {
        PointerEvent::Pressed(button)
    } else {
        PointerEvent::Released(button)
    })
}

/// Presses `with` at `from`, moves to `to`, and releases.
fn drag(
    model: &CanvasModel<'_>,
    state: &mut CanvasInput,
    with: PointerButton,
    from: Point,
    to: Point,
    now: Instant,
) -> Vec<CanvasEvent> {
    let mut out = send(model, state, &button(with, true), Some(from), now);
    out.extend(send(model, state, &Event::Pointer(PointerEvent::Moved), Some(to), now));
    out.extend(send(model, state, &button(with, false), Some(to), now));
    out
}

/// A zoom in the middle of each step a patch has: working, icon and name,
/// and icon.
fn steps() -> [f32; 3] {
    let zooms = DARK.detail_zooms();
    [zooms.reduced, (zooms.far + zooms.names) / 2.0, zooms.names * 0.8]
}

/// Ten steps out from the default zoom cross both edges, and ten in give the
/// same view to less than 1 px, wherever the pointer is. The change is said
/// once each way, at the same zoom (zoom.md, rules 1 to 3).
#[test]
fn ten_steps_out_and_in_give_the_same_view() {
    let (scene, none) = (scene(), BTreeSet::new());
    let model = CanvasModel::new(&scene, &none);
    for pointer in [Point::ORIGIN, Point::new(640.0, 360.0), Point::new(1279.0, 12.0)] {
        let mut state = at_zoom(&scene, crate::DEFAULT_ZOOM);
        let before = state.camera;
        let (mut out, mut into) = (Vec::new(), Vec::new());
        let mut zooms = Vec::new();
        for _ in 0..10 {
            zooms.push((state.camera.zoom, model.is_far(&state)));
            out.extend(send(&model, &mut state, &wheel(-1.0), Some(pointer), Instant::now()));
        }
        assert!(state.camera.zoom < DARK.detail_zooms().names, "both edges are crossed");
        for &(zoom, far) in zooms.iter().rev() {
            into.extend(send(&model, &mut state, &wheel(1.0), Some(pointer), Instant::now()));
            assert!((state.camera.zoom - zoom).abs() < 1e-4);
            assert_eq!(model.is_far(&state), far, "the same step at {zoom}");
        }
        assert_eq!((changes(&out), changes(&into)), (vec![true], vec![false]));
        for corner in [Point::ORIGIN, Point::new(2000.0, 900.0)] {
            let moved = before.to_screen(corner).distance(state.camera.to_screen(corner));
            assert!(
                moved < 1.0,
                "{corner:?} moved {moved} px with the pointer at {pointer:?}"
            );
        }
        let edits = out.iter().chain(&into).filter(|event| {
            !matches!(event, CanvasEvent::Camera(_) | CanvasEvent::Far(_))
                && !format!("{event:?}").starts_with("Visible")
        });
        assert_eq!(edits.count(), 0, "zoom only zooms: {out:?} {into:?}");
    }
}

/// A step that would pass the farthest or the closest zoom does nothing, so
/// the way back is whole (rule 2).
#[test]
fn a_step_past_the_end_does_nothing() {
    let (scene, none) = (scene(), BTreeSet::new());
    let model = CanvasModel::new(&scene, &none);
    for (start, turn) in [(crate::MIN_ZOOM * 1.05, -1.0), (crate::MAX_ZOOM / 1.05, 1.0)] {
        let mut state = at_zoom(&scene, start);
        let before = state.camera;
        send(
            &model,
            &mut state,
            &wheel(turn),
            Some(Point::new(9.0, 9.0)),
            Instant::now(),
        );
        assert_eq!(state.camera, before);
    }
}

/// F shows the whole patch, F again the exact view from before, and F after
/// a pan fits again (rule 4).
#[test]
fn f_goes_back_to_the_view_before() {
    let (scene, none) = (scene(), BTreeSet::new());
    let model = CanvasModel::new(&scene, &none);
    let mut state = at_zoom(&scene, 1.3);
    let (f, now) = (key(Key::Character('f')), Instant::now());
    let before = state.camera;
    send(&model, &mut state, &f, None, now);
    let whole = state.camera;
    assert_ne!(whole, before);
    send(&model, &mut state, &f, None, now);
    assert_eq!(state.camera, before);
    send(&model, &mut state, &f, None, now);
    send(&model, &mut state, &wheel(-1.0), Some(Point::ORIGIN), now);
    send(&model, &mut state, &f, None, now);
    assert_eq!(state.camera, whole, "the view moved, so F fits again");
}

/// F in a new patch or on a new level fits it, also where its whole view is
/// the one that the last patch had (rule 4).
#[test]
fn f_never_goes_back_to_another_patch() {
    let (scene, none) = (scene(), BTreeSet::new());
    let (f, now) = (key(Key::Character('f')), Instant::now());
    for next in [
        CanvasModel::new(&scene, &none).frame_key(7),
        CanvasModel::new(&scene, &none).level(7, None),
    ] {
        let model = CanvasModel::new(&scene, &none);
        let mut state = CanvasInput::default();
        send(&model, &mut state, &Event::Redraw, None, now);
        send(&model, &mut state, &wheel(3.0), Some(Point::ORIGIN), now);
        send(&model, &mut state, &f, None, now);
        let whole = state.camera;
        send(&next, &mut state, &Event::Redraw, None, now);
        send(&next, &mut state, &f, None, now);
        let fitted = state.camera;
        assert_eq!(fitted, whole, "the whole of the new one");
    }
}

/// Every pointer gesture does the same in all three steps: a drag on a tile
/// moves it, a drag on empty canvas selects, a right-drag pans, and a
/// right-click opens the tile's menu (rule 14).
#[test]
fn gestures_are_the_same_at_every_step() {
    let (scene, none) = (scene(), BTreeSet::new());
    let model = CanvasModel::new(&scene, &none);
    let now = Instant::now();
    for zoom in steps() {
        let mut state = at_zoom(&scene, zoom);
        let tile = scene.module(4).expect("tile 4");
        // Its header, which takes the tile on a working tile too.
        let on = state
            .camera
            .to_screen(Point::new(tile.bounds().center_x(), tile.position.y + 6.0));
        let away = Point::new(on.x + 40.0, on.y + 30.0);
        let out = drag(&model, &mut state, PointerButton::Left, on, away, now);
        assert!(
            out.iter().any(|e| matches!(e, CanvasEvent::Move { .. })),
            "{zoom}: {out:?}"
        );
        assert!(
            !out.iter().any(|e| matches!(e, CanvasEvent::Camera(_))),
            "{zoom}: no pan"
        );

        let empty = Point::new(1270.0, 5.0);
        let out = drag(
            &model,
            &mut state,
            PointerButton::Left,
            empty,
            Point::new(2.0, 715.0),
            now,
        );
        let selected = out
            .iter()
            .any(|e| matches!(e, CanvasEvent::Select(ids) if ids.contains(&1)));
        assert!(selected, "{zoom}: {out:?}");

        let before = state.camera;
        let out = drag(
            &model,
            &mut state,
            PointerButton::Right,
            empty,
            Point::new(1200.0, 45.0),
            now,
        );
        assert!(
            out.iter().any(|e| matches!(e, CanvasEvent::Camera(_))),
            "{zoom}: {out:?}"
        );
        let moved = before
            .to_screen(Point::ORIGIN)
            .distance(state.camera.to_screen(Point::ORIGIN));
        assert!((moved - 80.6).abs() < 1.0, "{zoom}: a right-drag pans by {moved}");
        state.camera = before;

        let mut out = send(&model, &mut state, &button(PointerButton::Right, true), Some(on), now);
        out.extend(send(
            &model,
            &mut state,
            &button(PointerButton::Right, false),
            Some(on),
            now,
        ));
        assert!(
            out.iter().any(|e| matches!(e, CanvasEvent::TileMenu { .. })),
            "{zoom}: {out:?}"
        );
    }
}

/// Far out a press on a jack, or on a knob, takes the tile (rule 15).
#[test]
fn a_far_tile_is_one_target() {
    let (scene, none) = (scene(), BTreeSet::new());
    let model = CanvasModel::new(&scene, &none);
    let tile = scene.module(1).expect("tile 1").bounds();
    let port = PortRef {
        module: 1,
        output: true,
        index: 0,
    };
    let jack = scene.port_position(port).expect("the jack");
    for zoom in &steps()[1..] {
        let mut state = at_zoom(&scene, *zoom);
        for at in [
            Point::new(jack.x - 1.0, jack.y),
            tile.center(),
            Point::new(tile.x + 2.0, tile.y + 2.0),
        ] {
            assert_eq!(model.hit(&state, at), Hit::Module(1), "{zoom} at {at:?}");
            let on = state.camera.to_screen(at);
            let out = drag(&model, &mut state, PointerButton::Left, on, on, Instant::now());
            assert!(out.contains(&CanvasEvent::Select(vec![1])), "{zoom}: {out:?}");
        }
    }
}

/// A right-click on a cable opens its menu at every step; a tile over it
/// takes the press (rule 16).
#[test]
fn a_cable_has_its_menu_at_every_step() {
    let mut tiles: Vec<ModuleView> = scene().modules().to_vec();
    let scene = Scene::new(tiles.clone(), vec![cable(1, 2)]);
    let none = BTreeSet::new();
    let (from, to) = (tiles[0].bounds(), tiles[1].bounds());
    let ends = [(1, true), (2, false)].map(|(module, output)| {
        let port = PortRef {
            module,
            output,
            index: 0,
        };
        scene.port_position(port).expect("a jack")
    });
    let middle = Point::new((ends[0].x + ends[1].x) / 2.0, (ends[0].y + ends[1].y) / 2.0);
    assert!(middle.x > from.x + from.width && middle.x < to.x);
    for zoom in steps() {
        let model = CanvasModel::new(&scene, &none);
        let mut state = at_zoom(&scene, zoom);
        let hit = model.hit(&state, middle);
        assert!(matches!(hit, Hit::Cable(_)), "{zoom}: {hit:?}");
        let on = state.camera.to_screen(middle);
        let out = drag(&model, &mut state, PointerButton::Right, on, on, Instant::now());
        let menu = out.iter().any(|e| matches!(e, CanvasEvent::ProbeMenu { .. }));
        assert!(menu, "{zoom}: {out:?}");
    }
    // Tile 3 over the middle of the cable takes the press.
    tiles[2].position = Point::new(middle.x - tiles[2].width() / 2.0, middle.y - 20.0);
    let covered = Scene::new(tiles, vec![cable(1, 2)]);
    let model = CanvasModel::new(&covered, &none);
    let state = at_zoom(&covered, steps()[1]);
    assert_eq!(model.hit(&state, middle), Hit::Module(3));
    // So it does over a lit cable, which lies behind the tile too.
    let from = BTreeSet::from([1]);
    let lit = CanvasModel::new(&covered, &from);
    for zoom in steps() {
        assert_eq!(lit.hit(&at_zoom(&covered, zoom), middle), Hit::Module(3), "{zoom}");
    }
}

/// Enter goes to the selected module at the default zoom, with its first
/// control focused, and a double-click goes to the tile under it. A module
/// with no control keeps the focus on its tile (rule 17).
#[test]
fn enter_and_a_double_click_go_to_the_module() {
    let scene = scene();
    let now = Instant::now();
    let shown = |state: &CanvasInput, module: u32| {
        assert_eq!(state.camera.zoom, crate::DEFAULT_ZOOM);
        let tile = scene.module(module).expect("the tile").bounds();
        let corner = state.camera.to_screen(tile.position());
        assert!(bounds().contains(corner), "in view: {corner:?}");
    };
    for (module, first) in [(1, Some((1, 0))), (3, None)] {
        let one = BTreeSet::from([module]);
        let model = CanvasModel::new(&scene, &one);
        let mut state = at_zoom(&scene, steps()[2]);
        send(&model, &mut state, &wheel(0.0), Some(Point::ORIGIN), now);
        let out = send(&model, &mut state, &key(Key::Enter), None, now);
        assert_eq!(changes(&out), vec![false], "{out:?}");
        shown(&state, module);
        assert_eq!(state.focus.control(), first);
    }
    let none = BTreeSet::new();
    let model = CanvasModel::new(&scene, &none);
    let mut state = at_zoom(&scene, steps()[1]);
    let on = state
        .camera
        .to_screen(scene.module(1).expect("tile 1").bounds().center());
    let mut out = drag(&model, &mut state, PointerButton::Left, on, on, now);
    out.extend(drag(&model, &mut state, PointerButton::Left, on, on, now));
    assert!(out.contains(&CanvasEvent::SelectByKey(1)), "{out:?}");
    shown(&state, 1);
    assert_eq!(state.focus.control(), None, "a double-click moves no focus");
}

/// Enter stays with the menu, the field, or the matrix that has the keys.
#[test]
fn enter_owned_elsewhere_goes_nowhere() {
    let scene = scene();
    let one = BTreeSet::from([1]);
    let policy = crate::CanvasFocusPolicy {
        text_field_keys: true,
        ..crate::CanvasFocusPolicy::default()
    };
    let model = CanvasModel::new(&scene, &one).focus_policy(policy);
    let mut state = at_zoom(&scene, steps()[1]);
    let before = state.camera;
    send(&model, &mut state, &key(Key::Enter), None, Instant::now());
    assert_eq!(state.camera, before);
}

/// A focused knob gives the keys to its tile on the way out and has them
/// again on the way in, but not where the selection moved (rule 21).
#[test]
fn the_focused_knob_comes_back() {
    let scene = scene();
    let none = BTreeSet::new();
    let edge = DARK.detail_zooms().far;
    let (middle, now) = (Some(Point::new(640.0, 360.0)), Instant::now());
    for (then, back) in [(1, Some((1, 0))), (2, None)] {
        let model = CanvasModel::new(&scene, &none);
        let mut state = at_zoom(&scene, edge * 1.01);
        state.focus.set(1, 0, true);
        let out = send(&model, &mut state, &wheel(-1.0), middle, now);
        assert!(out.contains(&CanvasEvent::SelectByKey(1)), "{out:?}");
        assert_eq!(state.focus.control(), None);
        let selected = BTreeSet::from([then]);
        let model = CanvasModel::new(&scene, &selected).focused_tile(Some(then));
        send(&model, &mut state, &wheel(1.0), middle, now);
        assert_eq!(state.focus.control(), back);
    }
}

/// A held button and a held Keys key are let go on the way out, and a pan
/// goes on (rule 21).
#[test]
fn what_is_held_is_let_go_on_the_way_out() {
    let (scene, none) = (scene(), BTreeSet::new());
    let model = CanvasModel::new(&scene, &none);
    let mut state = at_zoom(&scene, DARK.detail_zooms().far * 1.01);
    state.interaction = Interaction::Holding { module: 1, widget: 0 };
    state.key_holds[0] = Some(KeyHold {
        key: Key::Character('z'),
        module: 1,
        widget: 0,
        piano: Some(3),
    });
    let out = send(&model, &mut state, &wheel(-1.0), Some(Point::ORIGIN), Instant::now());
    for released in [
        CanvasEvent::ButtonReleased { module: 1, widget: 0 },
        CanvasEvent::KeyUp {
            module: 1,
            widget: 0,
            key: 3,
        },
    ] {
        assert!(out.contains(&released), "{released:?}: {out:?}");
    }
    assert!(matches!(state.interaction, Interaction::Idle));
    assert!(state.key_holds.iter().all(Option::is_none));
}

/// An edited panel and a larger view have no far steps, at any zoom
/// (rule 24).
#[test]
fn an_edited_panel_has_no_far_steps() {
    assert_eq!(Steps::panel(0.1, None).zoom, Detail::HeaderAndJacks);
    assert_eq!(Steps::panel(DARK.detail_zooms().reduced, None).zoom, Detail::Reduced);
    let zooms = DARK.detail_zooms();
    assert_eq!(detail(zooms.far), Detail::Reduced);
    assert_eq!(detail(zooms.far.next_down()), Detail::Far);
}

/// The icon and the name stand together in the middle of a tall tile, the
/// name goes under a tile too low for both, and all names leave at one zoom
/// (rules 9 and 10).
#[test]
fn a_far_name_stands_in_or_under_its_tile() {
    let mut low = module(2, 900.0, 0.0);
    low.title = "Depth and Offset".into();
    let mut tall = module(1, 0.0, 0.0);
    tall.panel = PanelView {
        width: 24,
        height: 60,
        ..PanelView::default()
    };
    tall.title = "Voice Allocator".into();
    let scene = Scene::new(vec![tall, low], Vec::new());
    let icon = Some(("M1 1L15 15", ""));
    let tile = |name: &str| FarTile {
        name: name.into(),
        icon,
        ..FarTile::default()
    };
    let far = FarTiles {
        key: 1,
        tiles: [(1, tile("Voice Allocator")), (2, tile("Depth and Offset"))].into(),
    };
    let none = BTreeSet::new();
    let model = CanvasModel::new(&scene, &none).far_tiles(Some(&far));
    let zooms = DARK.detail_zooms();
    let mut camera = at_zoom(&scene, zooms.names).camera;
    let places = model.far_places(camera);
    assert_eq!(places.len(), 2);
    for (place, tile) in places.iter().zip(scene.modules()) {
        let rect = Rect::new(camera.to_screen(tile.position), tile.bounds().size() * camera.zoom);
        let icon = place.icon.expect("an icon");
        assert!(icon.width <= DARK.canvas.far.icon && rect.contains(icon.position()));
        assert_eq!(
            place.under,
            place.name.y >= rect.y + rect.height,
            "{place:?} in {rect:?}"
        );
        assert!(!place.lines.is_empty());
    }
    assert!(!places[0].under, "{:?}", places[0]);
    assert!(places[1].under, "{:?}", places[1]);
    camera.zoom = zooms.names.next_down();
    assert!(model.far_places(camera).iter().all(|place| place.lines.is_empty()));
    camera.zoom = zooms.far;
    assert!(model.far_places(camera).is_empty(), "working tiles");
}

/// Where another tile has the place under a low one, the icon leaves and the
/// name takes the middle of its own tile (rule 9).
#[test]
fn a_far_name_never_goes_on_another_tile() {
    let mut low = module(1, 0.0, 0.0);
    low.title = "Depth and Offset".into();
    // As low as the lowest modules that have a control.
    low.panel = PanelView {
        width: 12,
        height: 4,
        ..PanelView::default()
    };
    let below = low.bounds().height + 40.0;
    assert!((150.0..200.0).contains(&low.bounds().height), "{:?}", low.bounds());
    let scene = Scene::new(vec![low, module(2, 0.0, below)], Vec::new());
    let tile = |name: &str| FarTile {
        name: name.into(),
        icon: Some(("M1 1L15 15", "")),
        ..FarTile::default()
    };
    let far = FarTiles {
        key: 1,
        tiles: [(1, tile("Depth and Offset")), (2, tile("Add"))].into(),
    };
    let none = BTreeSet::new();
    let model = CanvasModel::new(&scene, &none).far_tiles(Some(&far));
    let camera = at_zoom(&scene, DARK.detail_zooms().names).camera;
    let place = &model.far_places(camera)[0];
    assert!(!place.under && place.icon.is_none(), "{place:?}");
    assert_eq!(place.lines.join(" "), "Depth and Offset", "the whole name");
    let middle = camera.to_screen(scene.modules()[0].bounds().center());
    assert!((place.name.center().y - middle.y).abs() < 0.5, "{place:?}");
    let other = scene.modules()[1].bounds();
    let other = Rect::new(camera.to_screen(other.position()), other.size() * camera.zoom);
    assert!(!place.name.intersects(other), "{place:?} on {other:?}");
}

/// A header's name is at least 12 px in the working step while it fits. A
/// name that is too long takes the icon's room first and then gets smaller
/// (rule 8).
#[test]
fn a_header_name_stays_large_enough_to_read() {
    let mut short = module(1, 0.0, 0.0);
    (short.title, short.icon) = ("Mix".into(), Some(DARK.icons.sub_patch));
    let mut long = module(2, 900.0, 0.0);
    (long.title, long.icon) = ("Sample and Hold 118".into(), Some(DARK.icons.sub_patch));
    let scene = Scene::new(vec![short, long], Vec::new());
    let none = BTreeSet::new();
    let model = CanvasModel::new(&scene, &none);
    let least = DARK.canvas.far.name;
    let zooms = DARK.detail_zooms();
    for zoom in [zooms.far, 0.4, zooms.reduced, 1.0] {
        let [short, long] = [0, 1].map(|at| model.header_name(&scene.modules()[at], zoom));
        assert!(short.size >= least, "{zoom}: {short:?}");
        assert_eq!(short.text, "Mix");
        if long.size < least {
            assert!(!long.icon, "the icon leaves first at {zoom}: {long:?}");
        }
        assert!(
            long.size >= (tile_text::TITLE_SIZE * zoom * 2.0).round() / 2.0,
            "{long:?}"
        );
    }
    let whole = model.header_name(&scene.modules()[0], 1.0);
    assert_eq!(
        (whole.size, whole.icon),
        (tile_text::TITLE_SIZE, true),
        "100% is as before"
    );
}

/// "Saw", and "Saw, now Sine" only while another choice is in force
/// (rule 22).
#[test]
fn the_choice_is_said_in_brackets() {
    let mut tile = FarTile {
        choice: Some("Saw"),
        ..FarTile::default()
    };
    assert_eq!(tile.with_choice("Oscillator"), "Oscillator (Saw)");
    tile.live = Some("Saw");
    assert_eq!(tile.with_choice("Oscillator"), "Oscillator (Saw)");
    tile.live = Some("Sine");
    assert_eq!(tile.with_choice("Oscillator"), "Oscillator (Saw, now Sine)");
    assert_eq!(FarTile::default().with_choice("Mixer"), "Mixer");
}

/// A name wraps at its spaces into at most three lines, and no word is cut.
#[test]
fn a_far_name_wraps_at_its_words() {
    assert_eq!(wrap_name("Sample and Hold", 500.0, 12.0), ["Sample and Hold"]);
    assert_eq!(wrap_name("Sample and Hold", 1.0, 12.0), ["Sample", "and", "Hold"]);
    assert_eq!(wrap_name("One Two Three Four", 1.0, 12.0), ["One", "Two", "Three Four"]);
    assert!(wrap_name("", 1.0, 12.0).is_empty());
    let parts = wrap_name("Cross-modulated pair", 1.0, 12.0);
    assert_eq!(parts, ["Cross-", "modulated", "pair"], "a hyphen is a place to break");
    assert_eq!(join_name(&parts), "Cross-modulated pair");
    assert_eq!(wrap_name("Multi-Lane", 500.0, 12.0), ["Multi-Lane"]);
}

/// A name that has more lines than its tile has room for is cut with "…",
/// and never reaches past the tile, where another one may stand (rule 9).
#[test]
fn a_far_name_too_high_for_its_tile_is_cut() {
    let far = &DARK.canvas.far;
    let name = FarName::new("Depth and Offset", 36.0, far.name, far);
    assert_eq!(name.lines.len(), 3);
    for (high, lines) in [(7.0, 1), (12.0, 1), (24.0, 2), (40.0, 3)] {
        let shown = name.clone().shrunk(Size::new(36.0, high), far);
        assert_eq!(shown.lines.len(), lines, "{shown:?} in {high}");
        assert_eq!(shown.lines.last().is_some_and(|line| line.ends_with('…')), lines < 3);
        assert!(shown.wide <= 36.0 && (lines == 1 || shown.high <= high), "{shown:?}");
    }
    assert!(FarName::default().shrunk(Size::new(36.0, 7.0), far).lines.is_empty());
}

/// A name that is cut shows whole over its tile, under the pointer and with
/// the keys on the tile. One that is whole shows nothing more (rule 9).
#[test]
fn a_cut_far_name_shows_whole_on_hover_and_focus() {
    const NAME: &str = "Synchronisation and Interpolation Offset";
    let mut low = module(1, 0.0, 0.0);
    low.title = NAME.into();
    low.panel = PanelView {
        width: 12,
        height: 4,
        ..PanelView::default()
    };
    // Tile 2 has the place under tile 1, so the name stays in its tile.
    let below = low.bounds().height + 40.0;
    let mut next = module(2, 0.0, below);
    next.title = "Add".into();
    let scene = Scene::new(vec![low, next], Vec::new());
    let none = BTreeSet::new();
    let model = CanvasModel::new(&scene, &none);
    let mut state = at_zoom(&scene, DARK.detail_zooms().names);
    let lines = &model.far_places(state.camera)[0].lines;
    assert!(lines.last().is_some_and(|line| line.ends_with('…')), "{lines:?}");
    let shown = |model: &CanvasModel<'_>, state: &CanvasInput, name: &str| {
        let mut recorder = kudelma_ui::paint::testing::Recorder::default();
        model.paint_far(state, bounds(), &mut recorder);
        let texts = recorder.painted.iter().filter_map(|piece| piece.as_text());
        texts.filter(|text| *text == name).count()
    };
    assert_eq!(shown(&model, &state, NAME), 0, "no hover, no focus");
    let focused = CanvasModel::new(&scene, &none).focused_tile(Some(1));
    assert_eq!(shown(&focused, &state, NAME), 1, "with the keys");
    state.hover = Some(Hit::Module(1));
    assert_eq!(shown(&model, &state, NAME), 1, "under the pointer");
    state.hover = Some(Hit::Module(2));
    assert_eq!(shown(&model, &state, "Add"), 1, "a whole name stands once");
}

/// A name under a tile that is just out of view is drawn where it reaches
/// into the view, at a side too (rule 9).
#[test]
fn a_far_name_shows_though_its_tile_is_out_of_view() {
    let mut tile = module(1, 0.0, 0.0);
    tile.title = "Synchronisation".into();
    let scene = Scene::new(vec![tile], Vec::new());
    let none = BTreeSet::new();
    let model = CanvasModel::new(&scene, &none);
    let mut state = at_zoom(&scene, DARK.detail_zooms().names);
    let place = &model.far_places(state.camera)[0];
    let right = state
        .camera
        .to_screen(Point::new(scene.modules()[0].bounds().width, 0.0))
        .x;
    assert!(
        place.under && place.name.x + place.name.width > right + 4.0,
        "{place:?}"
    );
    // The tile ends 2 px left of the view.
    state.camera.origin.x = scene.modules()[0].bounds().width + 2.0 / state.camera.zoom;
    let mut recorder = kudelma_ui::paint::testing::Recorder::default();
    model.paint_far(&state, bounds(), &mut recorder);
    let words: Vec<&str> = recorder.painted.iter().filter_map(|piece| piece.as_text()).collect();
    assert_eq!(words, ["Synchronisation"]);
    // Far past the name, nothing is.
    state.camera.origin.x += 400.0 / state.camera.zoom;
    let mut recorder = kudelma_ui::paint::testing::Recorder::default();
    model.paint_far(&state, bounds(), &mut recorder);
    assert!(recorder.painted.is_empty());
}

/// A measuring run at a zoom that was asked for pans and keeps that zoom,
/// so its numbers are of one level of detail. Without one the zoom swings.
#[test]
fn a_measured_zoom_stays() {
    let scene = Scene::new(vec![module(1, 0.0, 0.0), module(2, 400.0, 0.0)], Vec::new());
    let none = BTreeSet::new();
    let at = |now: Instant| Moment {
        now,
        pointer: None,
        bounds: bounds(),
    };
    for zoom in [Some(0.36), None] {
        let model = CanvasModel::new(&scene, &none)
            .animate(true)
            .opening(Opening::At { zoom, centre: None });
        let mut input = CanvasInput::default();
        let start = Instant::now();
        let _ = input.handle(&model, &Event::Redraw, at(start));
        let base = input.camera;
        let later = start + std::time::Duration::from_secs(2);
        let _ = input.animation_frame(&model, at(later));
        assert_ne!(input.camera.origin, base.origin, "it pans");
        assert_eq!(input.camera.zoom == base.zoom, zoom.is_some());
    }
}
