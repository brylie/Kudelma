//! A Scene's item in Edit mode, and its expose by drag (`docs/design/scene.md`,
//! On the front panel).

use super::*;
use kudelma_modules::ui::SCENE;

/// [`patch`] with a Scene, and its item on the front panel when `exposed`.
fn with_scene(exposed: bool) -> String {
    let text = patch(!exposed).replacen(
        r#"PatchModule(id: 4, "#,
        &format!(
            r#"PatchModule(id: 8, kind: "{}", position: Some((-500.0, 400.0))),
        PatchModule(id: 4, "#,
            SCENE.kind()
        ),
        1,
    );
    if !exposed {
        return text;
    }
    let (head, _) = text
        .split_once("    exposed: [\n        Exposed(name: \"Cutoff\"")
        .expect("the list");
    format!("{head}    exposed: [Exposed(name: \"Scenes\", module: 8, control: \"scenes\")],\n)")
}

/// The items on the front panel, and the widgets of its designed panel.
fn on_front(ui: &Ui) -> (usize, usize) {
    let patch = ui.app().current_patch();
    let widgets = patch.panel.as_ref().map_or(0, |panel| panel.widgets.len());
    (patch.exposed.len(), widgets)
}

/// The scenes dragged with the shortcut key onto the pane are one item, in one
/// step.
#[test]
fn the_scenes_dragged_onto_the_pane_are_one_item() {
    let mut ui = open(&with_scene(false));
    ui.centre_on(8);
    let list = (ui.app().session.scene.module(8).expect("the Scene"))
        .widget_bounds(0)
        .expect("the list");
    // On the lines, where no letter takes the press.
    let from = on_canvas(&mut ui, Point::new(list.x + 20.0, list.y + 20.0));
    let before = steps(&ui);
    let to = in_pane(&mut ui, (1.0, 1.0));
    key_drag(&mut ui, from, to);
    assert_eq!((on_front(&ui).0, steps(&ui)), (1, before + 1));
    assert!(status(&ui).starts_with("Scenes added to the panel"), "{}", status(&ui));
}

/// In Edit mode the four widgets are one item: it is picked, moved, renamed,
/// and taken off whole, each in one step, and the file has one widget.
#[test]
fn the_scenes_are_one_item_in_edit_mode() {
    let mut ui = open(&with_scene(true));
    turn_on(&mut ui);
    assert_eq!(said(&ui), ["Scenes, scenes"]);
    pick(&mut ui, "Scenes, scenes");
    let places = |ui: &Ui| {
        let tile = ui.app().session.pane.tile().expect("the panel");
        let widgets = tile.panel.widgets.iter();
        widgets.map(|widget| (widget.x, widget.y)).collect::<Vec<_>>()
    };
    let (was, before) = (places(&ui), steps(&ui));
    assert_eq!(was.len(), 4);
    step(&mut ui, Key::Down, Modifiers::NONE);
    let moved: Vec<_> = was.iter().map(|&(x, y)| (x, y + 1)).collect();
    assert_eq!((places(&ui), steps(&ui)), (moved, before + 1));
    assert_eq!(on_front(&ui), (1, 1));
    ui.app_mut().rename_widget("Scenes", "Set").expect("a free name");
    let _ = ui.redraw();
    assert_eq!(said(&ui), ["Set, scenes"]);
    tap(&mut ui, Key::Delete, Modifiers::NONE);
    assert_eq!(status(&ui), "Removed from the panel: 1 control.");
    assert_eq!((on_front(&ui).0, steps(&ui)), (0, before + 3));
    ui.send(crate::Message::Undo);
    assert_eq!(places(&ui).len(), 4);
}
