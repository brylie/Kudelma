//! Tests of choosing the controls of a Scene in the inspector and on the menu
//! of a control (`docs/design/scene.md`, Choosing the controls).

use super::{Held, SceneRows, add_id, remove_id};
use crate::Message;
use crate::crossings::tests::steps;
use crate::inspector::Inspector;
use crate::scene_lists::tests::with_scene;
use crate::ui_test::Ui;
use kudelma_core::{ModuleId, SavedValue, param};
use kudelma_modules::{math::CONSTANT, transport::TRANSPORT, ui::SCENE};
use kudelma_ui_core::{Key, Modifiers};

/// Selects `module` alone.
fn select(ui: &mut Ui, module: u32) {
    ui.send(Message::Inspector(crate::inspector::Message::SelectModule(module)));
    let _ = ui.redraw();
}

/// The Scene part of the inspector of what is selected.
fn rows(ui: &Ui) -> Vec<SceneRows> {
    match ui.app().inspector_model() {
        Inspector::Module(rows) => rows.scenes,
        Inspector::SubPatch(rows) => rows.scenes,
        other => panic!("a module or a sub-patch: {other:?}"),
    }
}

/// How many controls the Scene holds.
fn held(ui: &Ui, scene: u32) -> usize {
    let graph = ui.app().session.controller.graph();
    graph.scenes(ModuleId(scene)).map_or(0, |list| list.controls.len())
}

/// A module's inspector has a list of its controls to add from. A control that
/// is added has its present value in every scene, and its line's × takes it
/// out. Each is one step.
#[test]
fn the_inspector_adds_a_control_and_removes_it() {
    let (mut ui, scene, _) = with_scene();
    let other = ui.app_mut().session.controller.add_module(&CONSTANT).unwrap();
    ui.app_mut()
        .session
        .controller
        .set(other, param!(CONSTANT, "value"), 0.3)
        .unwrap();
    ui.app_mut().commit();
    select(&mut ui, other.0);
    let free = rows(&ui)[0].free.clone();
    assert!(!free.is_empty() && rows(&ui)[0].held.is_empty());
    let before = steps(&ui);
    let index = param!(CONSTANT, "value").index();
    let at = free.iter().position(|held| held.index == index).expect("the value");
    let message = ui
        .app()
        .inspector_chose(&add_id(other.0, scene), at)
        .expect("the list adds");
    ui.send(message);
    assert_eq!((held(&ui, scene), steps(&ui)), (2, before + 1));
    let graph = ui.app().session.controller.graph();
    let values = graph.scenes(ModuleId(scene)).unwrap().controls[1].values.clone();
    assert_eq!(values, vec![SavedValue::from(0.3); 2]);
    let _ = ui.redraw();
    let _ = ui.click_at(&remove_id(other.0, scene, &free[at]));
    assert_eq!((held(&ui, scene), steps(&ui)), (1, before + 2));
    ui.send(Message::Undo);
    assert_eq!(held(&ui, scene), 2);
}

/// The inspector of a Scene lists what it holds, and each × removes one.
#[test]
fn a_scene_lists_its_controls() {
    let (mut ui, scene, target) = with_scene();
    select(&mut ui, scene);
    let own = rows(&ui);
    assert!(own[0].own && own[0].free.is_empty());
    let index = param!(CONSTANT, "value").index();
    let line = Held {
        label: own[0].held[0].label.clone(),
        module: target,
        index,
    };
    assert_eq!(own[0].held, vec![line.clone()]);
    assert!(line.label.starts_with("Constant"), "{}", line.label);
    let _ = ui.click_at(&remove_id(scene, scene, &line));
    assert_eq!(held(&ui, scene), 0);
}

/// The menu of a control says Add, then Remove. The controls of the Transport
/// and of a Scene have no such item.
#[test]
fn the_menu_of_a_control_adds_it_and_removes_it() {
    let (mut ui, scene, target) = with_scene();
    let knob = 0;
    let labels = |ui: &Ui, module, widget| -> Vec<String> {
        let items = ui.app().scene_control_items(module, widget);
        items.into_iter().map(|item| item.label).collect()
    };
    assert_eq!(labels(&ui, target, knob), ["Remove from Scene"]);
    let item = ui.app().scene_control_items(target, knob).remove(0);
    ui.send(item.message.expect("it can be picked"));
    assert_eq!(held(&ui, scene), 0);
    assert_eq!(labels(&ui, target, knob), ["Add to Scene"]);
    let graph = ui.app().session.controller.graph();
    let transport = graph.nodes().find(|(_, node)| node.descriptor.role.is_transport());
    let transport = transport.expect("the patch has a Transport").0;
    for (module, widgets) in [(transport.0, TRANSPORT.panel.widgets), (scene, SCENE.panel.widgets)] {
        for widget in 0..widgets.len() {
            assert!(labels(&ui, module, widget).is_empty(), "{module} {widget}");
        }
    }
}

/// With two Scenes on the level, each has an item with its own name.
#[test]
fn two_scenes_have_an_item_each() {
    let (mut ui, _, target) = with_scene();
    ui.app_mut().session.controller.add_module(&SCENE).unwrap();
    ui.app_mut().commit();
    let _ = ui.redraw();
    let items = ui.app().scene_control_items(target, 0);
    let labels: Vec<_> = items.iter().map(|item| item.label.as_str()).collect();
    assert_eq!(labels.len(), 2);
    assert!(labels[0].starts_with("Remove from Scene") && labels[1].starts_with("Add to Scene"));
    assert_ne!(
        labels[0].trim_start_matches("Remove from "),
        labels[1].trim_start_matches("Add to ")
    );
}

/// A list of 64 controls takes no more, and the status line says so.
#[test]
fn a_full_scene_says_so() {
    let (mut ui, scene, _) = with_scene();
    let c = &mut ui.app_mut().session.controller;
    let more: Vec<_> = (0..64).map(|_| c.add_module(&CONSTANT).unwrap().0).collect();
    ui.app_mut().commit();
    let index = param!(CONSTANT, "value").index();
    let add = |ui: &mut Ui, controls: &[u32]| {
        let controls = controls.iter().map(|&module| (module, index)).collect();
        ui.app_mut().set_scene_controls(scene, controls, true);
    };
    add(&mut ui, &more[..63]);
    assert_eq!(held(&ui, scene), 64);
    add(&mut ui, &more[63..]);
    assert_eq!(held(&ui, scene), 64);
    assert!(ui.app().alerts.status().contains(super::FULL));
}

/// After the last × of a Scene the focus goes back to the canvas, and never to
/// the empty group.
#[test]
fn the_focus_never_goes_to_an_empty_group() {
    let (mut ui, scene, _) = with_scene();
    select(&mut ui, scene);
    let line = rows(&ui)[0].held[0].clone();
    let remove = remove_id(scene, scene, &line);
    ui.a11y_action(&remove, accesskit::Action::Focus);
    assert_eq!(ui.app().focus, Some(remove));
    ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(held(&ui, scene), 0);
    assert_eq!(ui.app().focus, Some(crate::canvas::canvas_id()));
}
