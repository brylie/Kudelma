//! Tests for the pointer and the keys on the letters of phrases
//! (panel-widgets.md, Letters).

use super::*;
use crate::input::crossing_input::tests::{scene as crossing_scene, state};
use crate::input::curve_input::tests::{drag, press, release};
use crate::scene::ModuleView;
use std::collections::BTreeSet;

/// The tile's ID, and the letters' place in its panel.
const AT: (u32, usize) = (1, 0);

/// A tile with the letters of `count` phrases alone.
fn scene(count: usize) -> Scene {
    let mut tile: ModuleView = crossing_scene().modules()[0].clone();
    tile.panel.width = 27;
    tile.panel.height = 2;
    tile.panel.widgets[0].kind = WidgetViewKind::Letters(LettersView { count, most: 8 });
    Scene::new(vec![tile], Vec::new())
}

/// The middle of `part`.
fn centre(canvas: &CanvasModel<'_>, part: LetterPart) -> Point {
    let (view, rect) = canvas.letters_of(AT.0, AT.1).expect("the letters");
    view.place(rect, part, canvas.style).center()
}

/// The presses in `events`.
fn pressed(events: Vec<CanvasEvent>) -> Vec<LetterPart> {
    let part = |event| match event {
        CanvasEvent::LetterPressed { part, .. } => Some(part),
        _ => None,
    };
    events.into_iter().filter_map(part).collect()
}

/// A click presses its button at the release, and the keys are then on it. Where
/// "+" would be after the eighth letter, there is no button.
#[test]
fn a_click_presses_at_the_release() {
    for (count, part, sent) in [
        (2, LetterPart::Phrase(1), true),
        (2, LetterPart::Next, true),
        (2, LetterPart::Add, true),
        (8, LetterPart::Add, false),
    ] {
        let (scene, selected) = (scene(count), BTreeSet::from([AT.0]));
        let canvas = CanvasModel::new(&scene, &selected);
        let (mut state, now) = (state(), Instant::now());
        let at = centre(&canvas, part);
        assert_eq!(pressed(press(&canvas, &mut state, at, now)), []);
        let events = pressed(release(&canvas, &mut state, at, now));
        assert_eq!(
            events,
            if sent { vec![part] } else { Vec::new() },
            "{part:?} of {count}"
        );
    }
}

/// A drag from a letter presses nothing.
#[test]
fn a_drag_from_a_letter_does_nothing() {
    let (scene, selected) = (scene(2), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected);
    let (mut state, now) = (state(), Instant::now());
    let at = centre(&canvas, LetterPart::Phrase(1));
    press(&canvas, &mut state, at, now);
    let far = at + Vector::new(90.0, 40.0);
    let mut events = drag(&canvas, &mut state, far, now);
    events.extend(release(&canvas, &mut state, far, now));
    assert_eq!(pressed(events), []);
}

/// Left and Right move the keys and press nothing. Space and Enter press.
#[test]
fn the_arrows_move_and_space_presses() {
    let (scene, selected) = (scene(2), BTreeSet::from([AT.0]));
    let canvas = CanvasModel::new(&scene, &selected);
    let mut state = state();
    state.focus.set(AT.0, AT.1, true);
    let mut key = |key: Key| {
        let event = Event::Key(KeyEvent::Pressed {
            key,
            code: kudelma_ui_core::Code::Other,
            modifiers: Modifiers::NONE,
            repeat: false,
            text: None,
        });
        let mut out = Reaction::default();
        let bounds = Rect::new(Point::ORIGIN, Size::new(800.0, 600.0));
        canvas.handle(&mut state, Some(&event), None, bounds, Instant::now(), &mut out);
        pressed(out.events)
    };
    assert_eq!(key(Key::Home), []);
    for part in [
        LetterPart::Previous,
        LetterPart::Next,
        LetterPart::Phrase(0),
        LetterPart::Phrase(1),
    ] {
        assert_eq!(key(Key::Space), [part]);
        assert_eq!(key(Key::Enter), [part]);
        assert_eq!(key(Key::Right), []);
    }
    assert_eq!(key(Key::Space), [LetterPart::Add]);
}
