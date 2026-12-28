//! Tests for the pointer and the keys on a Scene list (panel-widgets.md,
//! Scene list).

use super::*;
use crate::WidgetValue;
use crate::input::crossing_input::tests::{scene as crossing_scene, state};
use crate::input::curve_input::tests::press;
use crate::scene_list::{SceneLine, SceneListStill, SceneLive, SceneMark, SceneTrack};
use std::collections::BTreeSet;
use std::sync::Arc;

/// The tile's ID, and the list's place in its panel.
const AT: (u32, usize) = (1, 0);

/// A tile with a Scene list alone.
fn scene() -> Scene {
    let mut tile = crossing_scene().modules()[0].clone();
    let (width, height) = crate::SCENE_LIST_SIZE;
    (tile.panel.width, tile.panel.height) = (width, height);
    tile.panel.widgets[0].kind = WidgetViewKind::Scenes;
    Scene::new(vec![tile], Vec::new())
}

/// Two scenes with A there, and `lines` controls.
fn value(lines: usize) -> SceneListValue {
    let line = |n: usize| SceneLine {
        name: format!("Filter Control {n}"),
        control: format!("Control {n}"),
        tile: Some(7),
        track: SceneTrack::Travel {
            from: None,
            to: SceneMark { scene: 0, at: 0.5 },
        },
    };
    SceneListValue {
        still: Arc::new(SceneListStill {
            lines: (0..lines).map(line).collect(),
            names: vec!["Quiet verse".into(), "Loud chorus".into()],
            there: 0,
            coming: None,
        }),
        live: vec![SceneLive::default(); lines],
        name: "Quiet verse".into(),
        ..SceneListValue::default()
    }
}

/// Panel values with `list` in them.
fn values(list: SceneListValue) -> PanelValues {
    let mut values = PanelValues::default();
    let scenes = Some(list);
    values.set(
        AT.0,
        AT.1,
        WidgetValue {
            scenes,
            ..WidgetValue::default()
        },
    );
    values
}

/// What the events ask of the list, in order.
fn asked(events: Vec<CanvasEvent>) -> Vec<SceneAction> {
    events
        .into_iter()
        .filter_map(|event| match event {
            CanvasEvent::Scenes { action, .. } => Some(action),
            _ => None,
        })
        .collect()
}

/// The centre of `part`.
fn centre(canvas: &CanvasModel<'_>, part: ScenePart) -> Point {
    let (value, rect) = canvas.scene_list_of(AT.0, AT.1).expect("the list");
    part_rect(rect, value, part, canvas.style)
        .expect("a part that shows")
        .center()
}

/// One event on the canvas, and what it asked for.
fn send(canvas: &CanvasModel<'_>, state: &mut CanvasInput, event: &Event, at: Option<Point>) -> Vec<SceneAction> {
    let mut out = Reaction::default();
    let bounds = Rect::new(Point::ORIGIN, Size::new(800.0, 600.0));
    canvas.handle(state, Some(event), at, bounds, Instant::now(), &mut out);
    asked(out.events)
}

/// One key.
fn key(canvas: &CanvasModel<'_>, state: &mut CanvasInput, key: Key) -> Vec<SceneAction> {
    let press = Event::Key(KeyEvent::Pressed {
        key,
        code: kudelma_ui_core::Code::Other,
        modifiers: Modifiers::default(),
        repeat: false,
        text: None,
    });
    send(canvas, state, &press, None)
}

/// The part that the keys are on.
fn focused(canvas: &CanvasModel<'_>, state: &CanvasInput) -> Option<ScenePart> {
    let (value, _) = canvas.scene_list_of(AT.0, AT.1)?;
    let cell = state.focus.grid_cell()?;
    part_of(value, (cell.lane, cell.step))
}

/// A press acts at once on the part under it, and only there.
#[test]
fn a_press_asks_for_the_part_under_it() {
    let (scene, values, selected) = (scene(), values(value(2)), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    for part in [
        ScenePart::Letter(1),
        ScenePart::Add,
        ScenePart::Store,
        ScenePart::Line(1),
    ] {
        let mut state = state();
        let at = centre(&canvas, part);
        assert_eq!(
            asked(press(&canvas, &mut state, at, Instant::now())),
            [SceneAction::Press(part)]
        );
        assert_eq!(focused(&canvas, &state), Some(part));
    }
    // Between two letters there is nothing to press.
    let gap = centre(&canvas, ScenePart::Letter(0)).x + canvas.style.canvas.scene_list.letter[0] / 2.0 + 4.0;
    let at = Point::new(gap, centre(&canvas, ScenePart::Letter(0)).y);
    assert!(asked(press(&canvas, &mut state(), at, Instant::now())).is_empty());
}

/// "+" and Store wait for the scene that comes, and the letters do not.
#[test]
fn add_and_store_do_nothing_during_a_change() {
    let mut list = value(1);
    Arc::make_mut(&mut list.still).coming = Some(1);
    let (scene, values, selected) = (scene(), values(list), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let mut state = state();
    for part in [ScenePart::Add, ScenePart::Store] {
        let at = centre(&canvas, part);
        assert!(asked(press(&canvas, &mut state, at, Instant::now())).is_empty());
    }
    let at = centre(&canvas, ScenePart::Letter(0));
    assert_eq!(asked(press(&canvas, &mut state, at, Instant::now())).len(), 1);
}

/// Left and Right move and start nothing. Enter and Space press.
#[test]
fn the_arrows_move_over_the_row_and_start_nothing() {
    let (scene, values, selected) = (scene(), values(value(2)), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let mut state = state();
    state.focus.set(AT.0, AT.1, true);
    for part in [ScenePart::Letter(1), ScenePart::Add, ScenePart::Store, ScenePart::Store] {
        assert!(key(&canvas, &mut state, Key::Right).is_empty());
        assert_eq!(focused(&canvas, &state), Some(part));
    }
    key(&canvas, &mut state, Key::Home);
    key(&canvas, &mut state, Key::Right);
    let chorus = [SceneAction::Press(ScenePart::Letter(1))];
    assert_eq!(key(&canvas, &mut state, Key::Enter), chorus);
    assert_eq!(key(&canvas, &mut state, Key::Space), chorus);
}

/// The first Enter after Tab presses the letter of the scene that is there.
#[test]
fn tab_lands_on_the_scene_that_is_there() {
    let mut list = value(0);
    Arc::make_mut(&mut list.still).there = 1;
    let (scene, values, selected) = (scene(), values(list), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let mut state = state();
    state.focus.set(AT.0, AT.1, true);
    assert_eq!(
        key(&canvas, &mut state, Key::Enter),
        [SceneAction::Press(ScenePart::Letter(1))]
    );
    // With no controls, Up has nowhere to go.
    key(&canvas, &mut state, Key::Up);
    assert_eq!(focused(&canvas, &state), None);
}

/// Up goes to the lowest line that shows, and Left comes back to the letter
/// that the keys left. A line out of sight is scrolled to.
#[test]
fn the_keys_go_to_the_lines_and_back() {
    let (scene, values, selected) = (scene(), values(value(7)), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let mut state = state();
    state.focus.set(AT.0, AT.1, true);
    key(&canvas, &mut state, Key::Right);
    assert!(key(&canvas, &mut state, Key::Up).is_empty());
    assert_eq!(focused(&canvas, &state), Some(ScenePart::Line(4)));
    assert_eq!(key(&canvas, &mut state, Key::Down), [SceneAction::Scroll(1)]);
    assert_eq!(key(&canvas, &mut state, Key::End), [SceneAction::Scroll(2)]);
    assert_eq!(focused(&canvas, &state), Some(ScenePart::Line(6)));
    key(&canvas, &mut state, Key::Left);
    assert_eq!(focused(&canvas, &state), Some(ScenePart::Letter(1)));
    key(&canvas, &mut state, Key::Up);
    key(&canvas, &mut state, Key::End);
    key(&canvas, &mut state, Key::Down);
    assert_eq!(
        focused(&canvas, &state),
        Some(ScenePart::Letter(1)),
        "past the last line"
    );
}

/// Delete inside the list does not delete the tile.
#[test]
fn delete_inside_the_list_keeps_the_tile() {
    let (scene, values, selected) = (scene(), values(value(1)), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let mut state = state();
    state.focus.set(AT.0, AT.1, true);
    key(&canvas, &mut state, Key::Right);
    let press = Event::Key(KeyEvent::Pressed {
        key: Key::Delete,
        code: kudelma_ui_core::Code::Other,
        modifiers: Modifiers::default(),
        repeat: false,
        text: None,
    });
    let mut out = Reaction::default();
    let bounds = Rect::new(Point::ORIGIN, Size::new(800.0, 600.0));
    canvas.handle(&mut state, Some(&press), None, bounds, Instant::now(), &mut out);
    assert!(!out.events.iter().any(|event| matches!(event, CanvasEvent::Delete(_))));
}

/// The menu that a key asks for is the one of the letter in focus.
#[test]
fn the_menu_key_opens_the_menu_of_the_letter() {
    let (scene, values, selected) = (scene(), values(value(1)), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let mut state = state();
    state.focus.set(AT.0, AT.1, true);
    assert_eq!(canvas.menu_cell(&state, AT).map(|(cell, _)| cell), Some((0, 0)));
    key(&canvas, &mut state, Key::Right);
    assert_eq!(canvas.menu_cell(&state, AT).map(|(cell, _)| cell), Some((0, 1)));
    key(&canvas, &mut state, Key::Right);
    assert!(canvas.menu_cell(&state, AT).is_none(), "\"+\" has no menu");
}

/// The hover text has the words whole, and a line's name and value.
#[test]
fn the_hover_text_is_whole() {
    let mut list = value(1);
    list.when = ": starts at the next bar".into();
    let values = values(list);
    let (scene, selected) = (scene(), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let title = |cell| canvas.scene_hover(AT.0, AT.1, cell).expect("a text").0.into_owned();
    assert_eq!(title((WORDS, 0)), "Quiet verse: starts at the next bar");
    assert_eq!(title((LINES, 0)), "Filter Control 0");
    assert_eq!(title((ROW, 1)), "Loud chorus");
}

/// The ring round the part that the keys are on has the focus colour, on a
/// letter and on a line.
#[test]
fn the_ring_has_the_focus_colour() {
    let (scene, values, selected) = (scene(), values(value(3)), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    for part in [ScenePart::Letter(1), ScenePart::Line(0)] {
        let mut state = state();
        state.focus.set(AT.0, AT.1, true);
        canvas.put_scene_keys(&mut state, AT, part);
        let ring = canvas.scene_list_focus(&state, AT, 1.0).expect("a ring");
        assert_eq!(
            ring.border(),
            kudelma_ui::paint::packed(canvas.style.roles.focus),
            "{part:?}"
        );
    }
}

/// The wheel takes the keys off a line only when that line scrolls away, and
/// only in the list that has them.
#[test]
fn the_wheel_keeps_a_line_that_still_shows() {
    // A second tile with a list, to the right of the first.
    let first = scene().modules()[0].clone();
    let mut second = first.clone();
    second.id = AT.0 + 1;
    second.position.x += 2000.0;
    let scene = Scene::new(vec![first, second], Vec::new());
    let mut values = values(value(7));
    values.set(
        AT.0 + 1,
        AT.1,
        WidgetValue {
            scenes: Some(value(7)),
            ..WidgetValue::default()
        },
    );
    let down = Event::Pointer(PointerEvent::Scrolled(ScrollDelta::Lines { x: 0.0, y: -1.0 }));
    for (line, other, kept) in [(3, false, true), (0, false, false), (0, true, true)] {
        // Only the selected tile can have the keys.
        let module = if other { AT.0 + 1 } else { AT.0 };
        let selected = BTreeSet::from([module]);
        let canvas = CanvasModel::new(&scene, &selected).values(&values);
        let over = centre(&canvas, ScenePart::Line(1));
        let mut state = state();
        state.modifiers.shift = true;
        state.focus.set(module, AT.1, true);
        state.focus.set_grid_cell(Some(GridFocus {
            lane: LINES,
            step: line,
            grab: false,
        }));
        assert_eq!(send(&canvas, &mut state, &down, Some(over)), [SceneAction::Scroll(1)]);
        assert_eq!(state.focus.grid_cell().is_some(), kept, "line {line}, other {other}");
    }
}
