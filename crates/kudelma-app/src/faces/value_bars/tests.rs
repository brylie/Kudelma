//! Tests for the value bars: the scale, the words, and the bars from a
//! running patch (module-faces.md, The value bars).

use super::*;
use crate::lights::readouts::Wake;
use kudelma_core::{input, output, param};
use kudelma_modules::logic::VALUE_STACK;
use kudelma_modules::math::CONSTANT;

/// `values` as first read.
fn first(values: &[f32]) -> Shown {
    Shown::first(StoredValues::of(values))
}

/// The scale starts at the smallest 1, 2, 5 step that holds every value,
/// grows at once, and goes down one step only where every value is within
/// 80% of the step below. Values read again as they were change nothing.
#[test]
fn the_scale_grows_at_once_and_shrinks_late() {
    for (values, step) in [
        (&[0.004][..], 0.01),
        (&[0.1, 0.18], 0.2),
        (&[0.5], 0.5),
        (&[-0.7, 0.1], 1.0),
        (&[30.0], 50.0),
        (&[], 0.01),
    ] {
        assert_eq!(top(first(values).step), step, "{values:?}");
    }
    let mut shown = first(&[0.1]);
    let mut take = |values: &[f32]| {
        shown.step(StoredValues::of(values));
        top(shown.step)
    };
    assert_eq!(take(&[0.1, 0.9]), 1.0, "at once");
    assert_eq!(take(&[0.1, 0.45]), 1.0, "past 80% of 0.5");
    assert_eq!(take(&[0.1, 0.4]), 0.5);
    assert_eq!(take(&[0.1]), 0.2, "one step at a time");
    assert_eq!(take(&[0.1]), 0.2, "nothing came or went");
    assert_eq!(take(&[0.07]), 0.1);
}

/// The base line goes to the middle once a value is below 0, and stays there
/// until the store is empty.
#[test]
fn the_base_line_stays_in_the_middle_until_empty() {
    let mut shown = first(&[0.5]);
    assert!(!shown.middle);
    for (values, middle) in [(&[0.5, -0.1][..], true), (&[0.5], true), (&[], false), (&[0.5], false)] {
        shown.step(StoredValues::of(values));
        assert_eq!(shown.middle, middle, "{values:?}");
    }
}

/// Every stored value keeps its bar when Size is under their count, and the
/// handle then stands at Size's own place in the longer row.
#[test]
fn more_values_than_size_keep_their_bars() {
    let shown = first(&[0.1, 0.2, 0.3, 0.4]);
    let live = live(&shown, 2, false);
    assert_eq!((live.places, live.bars.len()), (4, 4));
    let (_, face) = VALUE_STACK.face().unwrap();
    let mut params: Vec<f32> = VALUE_STACK.params.iter().map(|param| param.default).collect();
    params[param!(VALUE_STACK, "size").index()] = 2.0;
    let value = value(&VALUE_STACK, face, &draw(), &params, live.places);
    assert_eq!(value.handles[0].x, 0.5);
}

/// What Value Queue's face draws.
fn draw() -> ValueBarsDraw {
    match VALUE_STACK.face().expect("a face").1.draws {
        FaceDraw::ValueBars(draw) => draw,
        _ => panic!("value bars"),
    }
}

/// The words say how many there are, which leaves next, and that the store
/// is full or empty. The next value has three decimals on a fine scale.
#[test]
fn the_words_say_how_full_it_is_and_what_is_next() {
    let words = |values: &[f32], size: usize, newest: bool| {
        let shown = first(values);
        (live(&shown, size, newest).words, live_words(&shown, size, newest))
    };
    let some = [0.42, 0.9, -0.3];
    assert_eq!(
        words(&some, 8, false),
        (
            vec!["3 of 8, next 0.42".to_string()],
            "3 of 8 stored. Next 0.42.".to_string()
        )
    );
    let (shown, said) = words(&some, 3, true);
    assert_eq!(shown, ["3 of 3, full, next \u{2212}0.30", "3 of 3, next \u{2212}0.30"]);
    assert_eq!(said, "3 of 3 stored, full. Next minus 0.30.");
    assert_eq!(words(&[], 8, false).0, ["Empty, 8 places"]);
    assert_eq!(words(&[], 1, false).1, "Empty, 1 place.");
    assert_eq!(words(&[0.0083, 0.1], 8, false).0, ["2 of 8, next 0.008"]);
    assert_eq!(live(&first(&some), 8, false).scale, "\u{b1}1");
    assert_eq!(live(&first(&[0.15]), 8, false).scale, "top 0.2");
}

/// An empty store has no scale: a number there would look like a stored
/// value.
#[test]
fn an_empty_store_shows_no_scale() {
    assert_eq!(live(&first(&[]), 8, false).scale, "");
    assert_eq!(live(&first(&[0.0]), 8, false).scale, "top 0.01");
}

/// S reads up to 8 values, oldest first, and says how many more there are.
#[test]
fn the_whole_line_reads_eight_values() {
    assert_eq!(values_words(&first(&[])), None);
    assert_eq!(
        values_words(&first(&[1.0, -0.5])).unwrap(),
        "Oldest first: 1.00, minus 0.50."
    );
    let many = values_words(&first(&[1.0; 11])).unwrap();
    assert!(many.ends_with(", and 3 more."), "{many}");
}

/// A Value Queue with a Constant at `value` in In and one in Push, and
/// nothing in Out: the app, the store, and the two Constants.
fn patched(value: f32) -> (crate::App, ModuleId, [ModuleId; 2]) {
    let mut app = crate::tests::app();
    let c = &mut app.session.controller;
    let id = c.add_module(&VALUE_STACK).unwrap();
    let sources = [input!(VALUE_STACK, "in"), input!(VALUE_STACK, "push")].map(|port| {
        let source = c.add_module(&CONSTANT).unwrap();
        c.connect_ports(source, output!(CONSTANT, "out"), id, port).unwrap();
        source
    });
    c.set(sources[0], param!(CONSTANT, "value"), value).unwrap();
    c.set(sources[1], param!(CONSTANT, "value"), 0.0).unwrap();
    app.commit();
    app.process(9_600);
    (app, id, sources)
}

/// Pushes once: the Constant in Push goes up and down again.
fn push(app: &mut crate::App, source: ModuleId) {
    for level in [1.0, 0.0] {
        let c = &mut app.session.controller;
        c.set(source, param!(CONSTANT, "value"), level).unwrap();
        app.process(9_600);
    }
}

/// A push with no cable on Out reaches the bars, and changes no still
/// picture, so no tile is built again.
#[test]
fn a_push_shows_and_builds_no_picture() {
    let (mut app, id, [_, trigger]) = patched(0.5);
    app.take_stored(&[(id.0, Wake::New)]);
    app.refresh_values();
    let generation = app.session.values.generation();
    let words = |app: &crate::App| app.session.values.value_bars_live(id.0, 0).unwrap().words.clone();
    assert_eq!(words(&app), ["Empty, 8 places"]);
    push(&mut app, trigger);
    app.take_stored(&[(id.0, Wake::Moved)]);
    app.refresh_values();
    assert_eq!(words(&app), ["1 of 8, next 0.50"]);
    assert_eq!(app.session.values.generation(), generation, "no picture is built");
    let line = app.face_line(id.0, 0).expect("a spoken line");
    assert_eq!(
        line,
        "Value Queue, Queue order. 1 of 8 stored. Next 0.50. Oldest first: 0.50."
    );
}

/// A schedule swap keeps the bars: an edit elsewhere loses no value.
#[test]
fn a_swap_keeps_the_bars() {
    let (mut app, id, [_, trigger]) = patched(0.5);
    push(&mut app, trigger);
    app.session.controller.add_module(&CONSTANT).unwrap();
    app.commit();
    app.process(9_600);
    assert_eq!(read_now(&app.session.controller, id).values(), [0.5]);
}

/// An arrow on the face moves Size as the same arrow on its number does.
/// The keys alone reach it.
#[test]
fn an_arrow_on_the_face_moves_size_as_on_its_number() {
    use kudelma_ui_core::{Key, Modifiers};
    let (face, _) = VALUE_STACK.face().unwrap();
    let widgets = &VALUE_STACK.panel.widgets;
    let number = widgets.iter().rposition(|widget| widget.binds("size")).unwrap();
    assert_ne!(face, number);
    let moved = |widget: usize, key: Key| {
        let mut ui = crate::ui_test::Ui::open("../../examples/dev/number-lines.ron");
        let id = ui.app_mut().session.controller.add_module(&VALUE_STACK).unwrap();
        ui.app_mut().commit();
        ui.app_mut().refresh_values();
        ui.app_mut().session.selection = [id.0].into_iter().collect();
        ui.app_mut().a11y.request_control(Some((id.0, widget)));
        let _ = ui.redraw();
        ui.tap(key, Modifiers::NONE);
        let node = ui.app().session.controller.graph().node(id).unwrap();
        node.params[param!(VALUE_STACK, "size").index()]
    };
    for (key, size) in [(Key::Right, 9.0), (Key::Left, 7.0)] {
        assert_eq!((moved(face, key), moved(number, key)), (size, size));
    }
}
