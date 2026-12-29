//! Tests of an open choice list whose control changes what it leaves out
//! (panel-widgets.md, Select list).

use super::*;

/// A list that leaves out other choices than when it opened closes before a key
/// acts on it, so a pick is never lost and never lands on another row. The next
/// Enter opens the new rows.
#[test]
fn a_list_closes_when_its_choices_change() {
    let mut tile = module(1, 0.0);
    tile.panel = PanelView {
        widgets: vec![widget(
            WidgetViewKind::Select {
                held: &[],
                icons: Vec::new(),
                words: Default::default(),
                name: crate::NameSide::Above,
                app: None,
                options: ["A", "B", "C"].map(String::from).to_vec(),
            },
            0,
        )],
        ..PanelView::default()
    };
    let scene = Scene::new(vec![tile], Vec::new());
    let selected = BTreeSet::from([1]);
    let leaving_out = |left_out: u16| {
        let mut values = PanelValues::new();
        values.set(
            1,
            0,
            WidgetValue {
                left_out,
                ..WidgetValue::default()
            },
        );
        values
    };
    let (none, without_b) = (leaving_out(0), leaving_out(0b010));
    let mut state = CanvasInput::default();
    state.focus.set(1, 0, true);
    let mut key = |values: &PanelValues, key: Key| {
        let canvas = CanvasModel::new(&scene, &selected).values(values);
        let events = host_event(&canvas, &mut state, &key_event(key, true));
        let picked = events.iter().find_map(|event| match event {
            CanvasEvent::SetControl { position, .. } => Some(*position),
            _ => None,
        });
        (picked, state.focus.popup().is_some())
    };
    assert_eq!(key(&none, Key::Enter), (None, true));
    assert_eq!(key(&none, Key::End), (None, true));
    // The third row is gone. The old list closes, and Enter opens the new one.
    assert_eq!(key(&without_b, Key::Enter), (None, true));
    assert_eq!(key(&without_b, Key::End), (None, true));
    assert_eq!(key(&without_b, Key::Enter), (Some(2.0), false));
}
