//! A drag on a face: on its handle it moves the handle's parameters, and
//! away from the handle it moves the tile (module-faces.md, How a handle
//! moves, A face as a focus stop).

use super::*;
use kudelma_modules::eq::EQ;

/// The example patch at 100%, the Full step, with an EQ and the pointer over its
/// face, and the EQ's tile.
fn eq_at_full() -> (Ui, u32) {
    let mut ui = Ui::open("subtractive.ron");
    let eq = with_eq(&mut ui);
    zoom_to_full(&mut ui, eq);
    (ui, eq)
}

/// The middle band's place among EQ's handles.
const MID: usize = 2;

/// Puts the pointer over the face of tile `id` and the zoom at 100%.
fn zoom_to_full(ui: &mut Ui, id: u32) {
    ui.centre_on(id);
    let _ = ui.redraw();
    let snapshot = ui.app().ui_snapshot();
    let tile = snapshot.tiles.iter().find(|t| t.id == id).expect("the tile");
    let face = tile.widgets.iter().find(|w| !w.handles.is_empty()).expect("the face");
    let bounds = face.bounds.expect("the face's bounds");
    let centre = on_screen(
        ui,
        kudelma_ui_core::Point::new(bounds.x + bounds.width / 2.0, bounds.y + bounds.height / 2.0),
    );
    ui.move_to(centre);
    ui.step(&[crate::ui_test::key_press(
        Key::Character('0'),
        Modifiers::platform_shortcut(),
        Some("0"),
        false,
    )]);
    // The shortcut key comes up, as it does on a keyboard: a drag with it
    // held would expose the handle's parameters (panels.md, Expose by drag).
    ui.hold(Modifiers::NONE);
    assert_eq!(ui.canvas().camera.zoom, 1.0, "at 100%");
}

/// The middle band's handle on EQ tile `id`, as its target's centre, and the
/// tile's place.
fn mid_handle(ui: &mut Ui, id: u32) -> (kudelma_ui_core::Point, (f32, f32)) {
    let snapshot = ui.app().ui_snapshot();
    let tile = snapshot.tiles.iter().find(|t| t.id == id).expect("the tile");
    let face = tile.widgets.iter().find(|w| !w.handles.is_empty()).expect("the face");
    let target = face.handles[MID];
    let centre = kudelma_ui_core::Point::new(target.x + target.width / 2.0, target.y + target.height / 2.0);
    let place = ui.app().session.positions[&id];
    (on_screen(ui, centre), place)
}

/// A drag on EQ's handle moves its twins, the frequency and the gain, by
/// their mappings, and not the tile (module-faces.md, How a handle moves;
/// headless `Ui` test on EQ).
#[test]
fn a_drag_on_a_handle_moves_its_twins_and_not_the_tile() {
    let (mut ui, eq) = eq_at_full();
    let param = |ui: &Ui, name: &str| {
        let node = ui.app().session.controller.graph().node(ModuleId(eq)).unwrap();
        node.params[node.descriptor.param_index(name).unwrap()]
    };
    let (freq, gain) = (param(&ui, "mid_freq"), param(&ui, "mid_gain"));
    let (handle, place) = mid_handle(&mut ui, eq);
    ui.drag(handle, kudelma_ui_core::Point::new(handle.x + 40.0, handle.y - 30.0), 8);
    assert!(param(&ui, "mid_freq") > freq, "right raises the frequency");
    assert!(param(&ui, "mid_gain") > gain, "up raises the gain");
    assert_eq!(ui.app().session.positions[&eq], place, "the tile stays");
}

/// While EQ's handle is held, the frequency and the gain both show their
/// values, the gain in place of its knob's name, which comes back when the
/// handle is let go. The frequency's knob has a symbol for a name. At rest
/// the handle's hover text is titled with both and gives both values
/// (module-faces.md, A handle is a hit target).
#[test]
fn a_held_handle_shows_both_its_values() {
    let (mut ui, eq) = eq_at_full();
    let (handle, _) = mid_handle(&mut ui, eq);
    let twins = |ui: &Ui| {
        let session = &ui.app().session;
        let panel = &session.scene.module(eq).unwrap().panel;
        assert_eq!(panel.widgets.len(), EQ.panel.widgets.len());
        ["mid_freq", "mid_gain"].map(|param| {
            let index = EQ.panel.widgets.iter().position(|w| w.is_twin_of(param));
            let value = session.values.get(eq, index.expect("the knob")).unwrap();
            value.text.clone()
        })
    };
    let count = |ui: &mut Ui, text: &str| {
        let texts = ui.view_text(crate::canvas::View::Canvas, &[]).expect("the canvas");
        texts
            .iter()
            .filter(|painted| matches!(painted, kudelma_ui::paint::testing::Painted::Text { text: t, .. } if t == text))
            .count()
    };
    let _ = ui.move_to(handle);
    let _ = ui.redraw();
    let _ = ui.wake_after(kudelma_canvas::HOVER_DELAY + std::time::Duration::from_millis(10));
    let [freq, gain] = twins(&ui);
    assert_eq!(count(&mut ui, "Mid freq and Mid gain"), 1, "the hover text's title");
    let both = format!("Mid freq {freq}, Mid gain {gain}");
    assert_eq!(count(&mut ui, &both), 1, "the hover text's values: {both}");
    let names = count(&mut ui, "Gain");

    let _ = ui.press();
    let _ = ui.move_to(kudelma_ui_core::Point::new(handle.x + 20.0, handle.y - 15.0));
    let _ = ui.redraw();
    assert_eq!(count(&mut ui, "Gain"), names - 1, "the knob's name gives way");
    for value in twins(&ui) {
        assert!(count(&mut ui, &value) >= 1, "{value} shows");
    }
    let _ = ui.release();
    let _ = ui.move_to(kudelma_ui_core::Point::new(handle.x + 200.0, handle.y - 200.0));
    let _ = ui.redraw();
    assert_eq!(count(&mut ui, "Gain"), names, "let go");
}

/// A drag on EQ's face away from its handle moves the tile and no
/// parameter (module-faces.md, A face as a focus stop).
#[test]
fn a_drag_on_a_face_away_from_a_handle_moves_the_tile() {
    let (mut ui, eq) = eq_at_full();
    let before = ui
        .app()
        .session
        .controller
        .graph()
        .node(ModuleId(eq))
        .unwrap()
        .params
        .clone();
    let snapshot = ui.app().ui_snapshot();
    let tile = snapshot.tiles.iter().find(|t| t.id == eq).unwrap();
    let face = tile.widgets.iter().find(|w| !w.handles.is_empty()).unwrap();
    let bounds = face.bounds.expect("the face's bounds");
    // The face's left edge, inside, at its middle: far from the handle.
    let world = kudelma_ui_core::Point::new(bounds.x + 12.0, bounds.y + bounds.height / 2.0);
    let (handle, place) = mid_handle(&mut ui, eq);
    let from = on_screen(&mut ui, world);
    assert!((from.x - handle.x).abs() > 40.0, "away from the handle");
    ui.drag(from, kudelma_ui_core::Point::new(from.x + 60.0, from.y + 20.0), 8);
    assert_ne!(ui.app().session.positions[&eq], place, "the tile moved");
    let after = &ui.app().session.controller.graph().node(ModuleId(eq)).unwrap().params;
    assert_eq!(&before, after, "no parameter moved");
}
