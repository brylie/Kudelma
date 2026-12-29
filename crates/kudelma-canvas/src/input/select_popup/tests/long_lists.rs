//! Tests of the open choice list's place and of its bar.

use super::*;
use crate::input::tests::{module, widget};
use crate::scene::PanelView;
use kudelma_ui::paint::Quad;
use kudelma_ui::paint::testing::{Painted, Recorder};
use std::collections::BTreeSet;

/// The canvas the lists open on.
const AREA: Rect = Rect::new(Point::ORIGIN, Size::new(800.0, 600.0));

/// A tile with one select of `count` choices.
fn select_of(count: usize) -> Scene {
    let kind = WidgetViewKind::Select {
        words: Default::default(),
        icons: Vec::new(),
        held: &[],
        name: crate::NameSide::Above,
        app: None,
        options: (0..count).map(|i| format!("c{i}")).collect(),
    };
    let mut tile = module(1, 0.0);
    tile.panel = PanelView {
        width: 6,
        height: 2,
        widgets: vec![widget(kind, 0)],
        ..PanelView::default()
    };
    Scene::new(vec![tile], Vec::new())
}

/// An input for a canvas of the size of [`AREA`].
fn input() -> CanvasInput {
    CanvasInput {
        size: AREA.size(),
        ..CanvasInput::default()
    }
}

/// The bar at the right edge of the open list, if the list paints one: the
/// only box as narrow as 3 pixels there.
fn bar(canvas: &CanvasModel<'_>, state: &CanvasInput) -> Option<Rect> {
    let list = canvas.select_popup_bounds(state, AREA).expect("the list is open");
    let mut recorder = Recorder::default();
    state.paint(canvas, AREA, &mut recorder);
    let found: Vec<Rect> = recorder
        .painted
        .iter()
        .filter_map(|painted| match painted {
            Painted::Quad(Quad { rect, .. }) => Some(*rect),
            _ => None,
        })
        .filter(|rect| rect.width == 3.0 && rect.x == list.x + list.width - 5.0)
        .collect();
    assert!(found.len() <= 1, "{found:?}");
    found.first().copied()
}

/// The bar of a list longer than it can show is as long as the share of the
/// choices in view, stands at the top on the first choice, and at the bottom
/// on the last one. A list that shows every choice has no bar.
#[test]
fn a_long_lists_bar_shows_how_much_is_out_of_view() {
    let scene = select_of(30);
    let selected = BTreeSet::new();
    let canvas = CanvasModel::new(&scene, &selected);
    let mut state = input();
    canvas.open_select(&mut state, 1, 0);
    let list = canvas.select_popup_bounds(&state, AREA).unwrap();
    let rows = list.height / SELECT_ROW_PX;
    let room = list.height - 4.0;

    let top = bar(&canvas, &state).expect("a bar");
    assert!((top.height - room * rows / 30.0).abs() < 0.01, "{top:?}");
    assert!((top.y - (list.y + 2.0)).abs() < 0.01, "at the top: {top:?}");

    let mut popup = *state.focus.popup().unwrap();
    popup.scroll = 30 - rows as usize;
    state.focus.open_popup(1, 0, popup);
    let end = bar(&canvas, &state).expect("a bar");
    assert_eq!(end.height, top.height, "scrolling keeps its length");
    let bottom = list.y + list.height - 2.0;
    assert!((end.y + end.height - bottom).abs() < 0.01, "at the bottom: {end:?}");

    let scene = select_of(5);
    let canvas = CanvasModel::new(&scene, &selected);
    let mut state = input();
    canvas.open_select(&mut state, 1, 0);
    assert_eq!(bar(&canvas, &state), None, "every choice shows");
}

/// A list too long to show whole stays inside the canvas, at its full width,
/// with its box panned off any of the four edges.
#[test]
fn a_long_list_stays_in_the_canvas_off_every_edge() {
    let scene = select_of(30);
    let selected = BTreeSet::new();
    let canvas = CanvasModel::new(&scene, &selected);
    for pan in [
        Vector::new(-5000.0, 0.0),
        Vector::new(5000.0, 0.0),
        Vector::new(0.0, -5000.0),
        Vector::new(0.0, 5000.0),
    ] {
        let mut state = input();
        state.camera.pan(pan);
        canvas.open_select(&mut state, 1, 0);
        let list = canvas.select_popup_bounds(&state, AREA).unwrap();
        assert!(list.width >= SELECT_WIDTH_PX, "{pan:?}: {list:?}");
        assert!(list.x >= 0.0 && list.x + list.width <= AREA.width, "{pan:?}: {list:?}");
        assert!(
            list.y >= 0.0 && list.y + list.height <= AREA.height,
            "{pan:?}: {list:?}"
        );
    }
}
