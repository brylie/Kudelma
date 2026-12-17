//! The Multi-Lane Sequencer's lane controls through the whole app: its
//! Steps numbers' keys (panel-widgets.md, Number, Keys) and its Rate lists, which show in every mode (p2-modules.md, Rate).

use super::*;
use loom_core::param;
use loom_modules::seq;

/// A sequencer added to a patch, selected and centred.
fn sequencer(ui: &mut Ui) -> ModuleId {
    let id = ui
        .app_mut()
        .session
        .controller
        .add_module(&seq::LANES)
        .expect("a built-in module");
    ui.app_mut().commit();
    let _ = ui
        .app_mut()
        .send(Message::Inspector(crate::inspector::Message::SelectModule(id.0)));
    ui.centre_on(id.0);
    id
}

/// Row 1's length.
fn steps1(ui: &Ui, id: ModuleId) -> f32 {
    let node = ui.app().session.controller.graph().node(id).unwrap();
    node.params[param!(seq::LANES, "steps1").index()]
}

/// With the number focused, Page Up adds 4, End goes to the most, and the
/// shortcut key with Left goes to the least.
#[test]
fn the_spin_button_keys_reach_the_app() {
    let mut ui = Ui::open("sine.ron");
    let id = sequencer(&mut ui);
    // A click on the text, between the buttons, focuses it.
    let text = ui.control(id.0, "steps1");
    ui.move_to(text);
    ui.press();
    ui.release();
    assert_eq!(steps1(&ui, id), 16.0, "a click on the text changes nothing");
    ui.tap(Key::PageUp, Modifiers::NONE);
    assert_eq!(steps1(&ui, id), 20.0);
    ui.tap(Key::End, Modifiers::NONE);
    assert_eq!(steps1(&ui, id), 64.0);
    ui.tap(Key::Left, Modifiers::platform_shortcut());
    assert_eq!(steps1(&ui, id), 1.0);
}

/// The four Rate lists show in every mode, since a phase cable uses the
/// rate even in Select mode: in Select mode they stay on the tile, the
/// inspector gives no "Not used" reason, and a rate set there is kept for
/// Clock mode (p2-modules.md, Rate).
#[test]
fn the_rate_lists_show_in_select_mode() {
    let mut ui = Ui::open("sine.ron");
    let id = sequencer(&mut ui);
    let read = param!(seq::LANES, "read").index();
    let rates = [
        param!(seq::LANES, "rate1"),
        param!(seq::LANES, "rate2"),
        param!(seq::LANES, "rate3"),
        param!(seq::LANES, "rate4"),
    ]
    .map(|key| key.index());
    let widgets = seq::LANES.panel.widgets;
    let hidden = |ui: &Ui, index: usize| {
        let name = seq::LANES.params[index].name;
        let widget = widgets.iter().position(|w| w.binds(name)).expect("a Rate list");
        ui.app().session.scene.module(id.0).expect("the tile").panel.widgets[widget].hidden
    };
    let unused = |ui: &Ui, index| crate::inspector::unused_text(ui.app().session.controller.graph(), id, index);
    ui.app_mut().session.controller.set_param(id, read, 2.0).unwrap();
    ui.app_mut().commit();
    let _ = ui.redraw();
    for &rate in &rates {
        assert!(!hidden(&ui, rate), "shown in Select mode");
        assert_eq!(unused(&ui, rate), None, "no reason while a cable could use it");
    }
    // A rate set in Select mode is kept for Clock mode.
    ui.app_mut().session.controller.set_param(id, rates[0], 4.0).unwrap();
    ui.app_mut().session.controller.set_param(id, read, 1.0).unwrap();
    ui.app_mut().commit();
    let _ = ui.redraw();
    let node = ui.app().session.controller.graph().node(id).unwrap();
    assert_eq!(node.params[rates[0]], 4.0);
}
