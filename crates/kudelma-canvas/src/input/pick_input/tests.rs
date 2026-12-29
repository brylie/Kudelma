//! Tests of Pick mode on the canvas (`docs/design/scene.md`, Picking on the
//! canvas).

use super::super::tests::{module, widget};
use super::*;
use crate::input::curve_input::tests::{press, release, state};
use std::collections::BTreeSet;

/// A tile with a knob that can be picked, a knob that cannot, and nothing else.
fn scene() -> Scene {
    let mut tile = module(1, 0.0);
    let knob = || WidgetViewKind::Knob { steps: 0 };
    (tile.panel.width, tile.panel.height) = (6, 3);
    tile.panel.widgets = vec![widget(knob(), 0), widget(knob(), 3)];
    Scene::new(vec![tile], Vec::new())
}

/// The mode, with the first knob in the Scene or not.
fn view(picked: bool) -> PickView {
    PickView {
        controls: BTreeMap::from([((1, 0), picked)]),
    }
}

/// The middle of a control.
fn middle(scene: &Scene, index: usize) -> Point {
    let tile = scene.module(1).expect("the tile");
    tile.widget_bounds(index).expect("a control").center()
}

/// What one key asks for, and whether the canvas used it.
fn key(canvas: &CanvasModel<'_>, state: &mut CanvasInput, key: Key) -> (Vec<CanvasEvent>, bool) {
    let press = Event::Key(KeyEvent::Pressed {
        key,
        code: kudelma_ui_core::Code::Other,
        modifiers: Modifiers::default(),
        repeat: false,
        text: None,
    });
    let mut out = Reaction::default();
    let bounds = Rect::new(Point::ORIGIN, Size::new(800.0, 600.0));
    canvas.handle(state, Some(&press), None, bounds, Instant::now(), &mut out);
    (out.events, out.taken)
}

/// True for an event that changes the patch's sound.
fn changes(event: &CanvasEvent) -> bool {
    matches!(
        event,
        CanvasEvent::SetControl { .. } | CanvasEvent::SetValue { .. } | CanvasEvent::ResetControl { .. }
    )
}

/// A press on a control asks to pick it, also on one that cannot be picked, so
/// that the app can say so. Neither changes a value.
#[test]
fn a_press_picks_and_changes_no_value() {
    let (scene, selected, pick) = (scene(), BTreeSet::from([1]), view(false));
    let canvas = CanvasModel::new(&scene, &selected).pick(Some(&pick));
    for index in [0, 1] {
        let events = press(&canvas, &mut state(), middle(&scene, index), Instant::now());
        let asked = CanvasEvent::Pick {
            module: 1,
            widget: Some(index),
        };
        assert!(events.contains(&asked), "{events:?}");
        assert!(!events.iter().any(changes), "{events:?}");
    }
}

/// With the keys: Enter and Space pick, no key changes a value, and Escape goes
/// to the app at once while the control keeps the keys.
#[test]
fn the_keys_pick_and_change_no_value() {
    let (scene, selected, pick) = (scene(), BTreeSet::from([1]), view(true));
    let canvas = CanvasModel::new(&scene, &selected).pick(Some(&pick));
    let mut state = state();
    state.focus.set(1, 0, true);
    for with in [Key::Enter, Key::Space] {
        let (events, _) = key(&canvas, &mut state, with);
        let asked = CanvasEvent::Pick {
            module: 1,
            widget: Some(0),
        };
        assert!(events.contains(&asked), "{events:?}");
    }
    for with in [Key::Up, Key::Home, Key::PageDown, Key::Delete, Key::Backspace] {
        let (events, taken) = key(&canvas, &mut state, with);
        assert!(taken && events.is_empty(), "{with:?}: {events:?}");
    }
    let (_, taken) = key(&canvas, &mut state, Key::Escape);
    assert!(!taken, "the app ends the mode");
    assert_eq!(state.focus.control(), Some((1, 0)));
}

/// A press on the tile's name picks on release, and a second press never opens
/// a sub-patch. A tile with nothing to pick has no such press.
#[test]
fn the_name_of_a_tile_picks_on_release() {
    let (scene, selected) = (scene(), BTreeSet::from([1]));
    let bounds = scene.module(1).expect("the tile").bounds();
    let name = Point::new(bounds.center_x(), bounds.y + HEADER / 2.0);
    let all = CanvasEvent::Pick {
        module: 1,
        widget: None,
    };
    let empty = PickView::default();
    for (pick, picks) in [(&view(false), true), (&empty, false)] {
        let canvas = CanvasModel::new(&scene, &selected).pick(Some(pick));
        let (mut state, now) = (state(), Instant::now());
        for _ in 0..2 {
            let down = press(&canvas, &mut state, name, now);
            assert!(!down.contains(&all), "{down:?}");
            let up = release(&canvas, &mut state, name, now);
            assert_eq!(up.contains(&all), picks, "{up:?}");
            let opened = [down, up].concat().contains(&CanvasEvent::OpenTile(1));
            assert!(!(picks && opened));
        }
    }
}

/// A picked control has a whole green ring and a disc with a tick. One that is
/// not has dashes and no green, and one that cannot be picked has no mark.
#[test]
fn a_picked_control_has_a_tick() {
    let (scene, none) = (scene(), BTreeSet::new());
    let everywhere = Rect::new(Point::new(-1000.0, -1000.0), Size::new(4000.0, 4000.0));
    let marks = |pick: &PickView| {
        let canvas = CanvasModel::new(&scene, &none).pick(Some(pick));
        let mut overlay = Overlay::default();
        canvas.pick_marks(&state(), everywhere, &mut overlay);
        overlay.shapes
    };
    // As a shape holds a colour, for its fill and its border alike.
    let light = kudelma_style::DARK.roles.light_on;
    let green = Shape::new(everywhere, 0.0, light, light, 1.0);
    let picked = marks(&view(true));
    assert_eq!(picked.len(), 4, "a ring, a disc, and the two arms of a tick");
    assert_eq!(picked[0].border(), green.border());
    assert_eq!(picked[1].fill(), green.fill());
    let free = marks(&view(false));
    assert!(free.len() > 4, "dashes");
    assert!(free.iter().all(|dash| dash.fill() != green.fill()));
    assert!(marks(&PickView::default()).is_empty());
}
