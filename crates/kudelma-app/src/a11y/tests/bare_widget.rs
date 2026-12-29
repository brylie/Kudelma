//! What a screen reader meets on a widget the app says little or nothing of.

use super::*;

/// A widget the app says nothing of is a plain label with its text. One
/// with a kind but no parameter is a slider over the control's travel,
/// from 0 to 1, and still takes a value and a step.
#[test]
fn a_widget_without_a_detail_or_a_parameter() {
    let (mut app, module, knob) = app_with_filter();
    let snapshot = app.ui_snapshot();
    let count = snapshot.tiles.iter().find(|t| t.id == module).unwrap().widgets.len();
    let named = |ids: &mut WidgetIds| {
        ids.add_tile(
            module,
            &tile_id(module),
            (0..count).map(|i| (WidgetKey::Param, (i == knob).then(|| "cutoff".to_string()))),
        );
    };
    let mut bare = WidgetIds::default();
    named(&mut bare);
    let id = bare.get(module, knob).unwrap().clone();
    let update = canvas_update(&mut app, &snapshot, &bare);
    let target = node_of(&mut app, &id);
    let found = node(&update, target);
    // A label is read by its text, which says its caption and what it
    // shows, as a readout's does (section 7, rule 17).
    assert_eq!(found.role(), Role::Label);
    assert!(
        found.value().is_some_and(|text| text.contains(':')),
        "{:?}",
        found.value()
    );
    assert_eq!(found.label(), None);
    let up = request(Action::Increment, target, None);
    assert!(bare_events_with(&app, &snapshot, &bare, &up).is_empty());

    let mut travel = WidgetIds::default();
    named(&mut travel);
    let kind = kudelma_canvas::WidgetViewKind::Knob { steps: 0 };
    travel.set_detail(
        module,
        knob,
        tree::Detail {
            kind: kind.clone(),
            name: "Cutoff".into(),
            main: None,
            second: None,
            values: [None, None],
            reading: None,
            limit: None,
            resets_clip: false,
            grid: None,
            curve: None,
            about: None,
            keys: None,
            letters: None,
            crossings: None,
            scenes: None,
        },
    );
    assert_eq!(tree::piece_id(&id, &kind, tree::Piece::Whole), id);
    let update = canvas_update(&mut app, &snapshot, &travel);
    let found = node(&update, target);
    assert_eq!(found.role(), Role::Slider);
    assert_eq!(found.min_numeric_value(), Some(0.0));
    assert_eq!(found.max_numeric_value(), Some(1.0));
    let set = request(Action::SetValue, target, Some(ActionData::NumericValue(3.0)));
    assert_eq!(
        bare_events_with(&app, &snapshot, &travel, &set),
        vec![CanvasEvent::SetControl {
            module,
            widget: knob,
            position: 1.0,
            part: ControlPart::Main,
        }]
    );
}
