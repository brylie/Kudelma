//! Tests for a crossing grid under the keys (panel-widgets.md, Crossing
//! grid, Keyboard).

use super::*;
use crate::input::crossing_input::tests::{GRID_WIDGET, TILE, edits, scene, state, values};
use loom_ui_core::Code;
use std::collections::BTreeSet;

/// Presses `key` with `modifiers` and returns what the canvas reported.
fn tap(canvas: &CanvasModel<'_>, state: &mut CanvasInput, key: Key, modifiers: Modifiers) -> Vec<CanvasEvent> {
    let bounds = Rect::new(Point::ORIGIN, Size::new(800.0, 600.0));
    let mut out = Reaction::default();
    let event = Event::Key(KeyEvent::Pressed {
        key,
        code: Code::Other,
        modifiers,
        repeat: false,
        text: None,
    });
    canvas.handle(state, Some(&event), None, bounds, Instant::now(), &mut out);
    out.events
}

/// The cell the keyboard is on, as (row, column, grab).
fn on(state: &CanvasInput) -> Option<(usize, usize, bool)> {
    state.focus.grid_cell().map(|cell| (cell.lane, cell.step, cell.grab))
}

/// No modifier keys.
const NONE: Modifiers = Modifiers::NONE;

/// Enter goes inside on the first cell; the arrows move and stop at the
/// ends; Escape leaves the inside.
#[test]
fn enter_goes_inside_and_the_arrows_stop_at_the_ends() {
    let (scene, values, selected) = (scene(), values(), BTreeSet::from([TILE]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let mut state = state();
    state.focus.set(TILE, GRID_WIDGET, true);
    tap(&canvas, &mut state, Key::Right, NONE);
    assert_eq!(on(&state), None, "an arrow outside moves nothing");
    tap(&canvas, &mut state, Key::Enter, NONE);
    assert_eq!(on(&state), Some((0, 0, false)));
    tap(&canvas, &mut state, Key::Left, NONE);
    assert_eq!(on(&state), Some((0, 0, false)), "stops at the start");
    tap(&canvas, &mut state, Key::Right, NONE);
    tap(&canvas, &mut state, Key::Right, NONE);
    assert_eq!(on(&state), Some((0, 1, false)), "stops at the end");
    tap(&canvas, &mut state, Key::Home, NONE);
    assert_eq!(on(&state), Some((0, 0, false)));
    tap(&canvas, &mut state, Key::Right, Modifiers::platform_shortcut());
    assert_eq!(on(&state), Some((0, 1, false)), "the compact End");
    tap(&canvas, &mut state, Key::Escape, NONE);
    assert_eq!(on(&state), None);
}

/// Space flips the focused cell's mute; Delete resets the cell and never
/// deletes the module.
#[test]
fn space_mutes_and_delete_resets() {
    let (scene, values, selected) = (scene(), values(), BTreeSet::from([TILE]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let mut state = state();
    state.focus.set(TILE, GRID_WIDGET, true);
    tap(&canvas, &mut state, Key::Enter, NONE);
    let events = edits(tap(&canvas, &mut state, Key::Space, NONE));
    assert!(
        matches!(
            events.as_slice(),
            [CanvasEvent::SetControl {
                position: 1.0,
                part: ControlPart::Mute(0),
                ..
            }]
        ),
        "{events:?}"
    );
    let events = tap(&canvas, &mut state, Key::Delete, NONE);
    assert!(
        !events.iter().any(|event| matches!(event, CanvasEvent::Delete(_))),
        "{events:?}"
    );
    let reset = CanvasEvent::ResetControl {
        module: TILE,
        widget: GRID_WIDGET,
        part: ControlPart::Level(0),
    };
    assert_eq!(edits(events), [reset]);
}

/// Enter grabs the level: the arrows step it as a knob's do, 1% a press,
/// and Enter lets go, after which the arrows move the cursor again.
#[test]
fn enter_grabs_the_level_and_the_arrows_step_it() {
    let (scene, values, selected) = (scene(), values(), BTreeSet::from([TILE]));
    let canvas = CanvasModel::new(&scene, &selected).values(&values);
    let mut state = state();
    state.focus.set(TILE, GRID_WIDGET, true);
    tap(&canvas, &mut state, Key::Enter, NONE);
    tap(&canvas, &mut state, Key::Enter, NONE);
    assert_eq!(on(&state), Some((0, 0, true)));
    let events = edits(tap(&canvas, &mut state, Key::Up, NONE));
    let [
        CanvasEvent::SetControl {
            position,
            part: ControlPart::Level(0),
            ..
        },
    ] = events.as_slice()
    else {
        panic!("{events:?}");
    };
    assert!((position - 0.51).abs() < 1e-5, "{position}");
    assert_eq!(on(&state), Some((0, 0, true)), "a grab holds the cursor");
    tap(&canvas, &mut state, Key::Enter, NONE);
    assert_eq!(on(&state), Some((0, 0, false)));
    tap(&canvas, &mut state, Key::Right, NONE);
    assert_eq!(on(&state), Some((0, 1, false)));
}
