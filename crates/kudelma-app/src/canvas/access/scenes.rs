//! What a screen reader meets on a Scene list (panel-widgets.md, Scene list): a
//! group that says which scene is there, and in it a button for each line,
//! each letter, "+", and Store.

use super::{add as add_node, inside, typed_access};
use crate::a11y::tree::{Detail, Piece, piece_id};
use crate::snapshot::Rect as WorldRect;
use kudelma_canvas::{CanvasTyped, SceneListValue, ScenePart, scene_letter, unnamed_scene};
use kudelma_ui::CustomNodes;
use kudelma_ui::access::{Access, Action, Role, States};
use kudelma_ui_core::{Point, Rect, Size, UiId};

/// The whole list: "Scene", described as "Quiet verse, A of 2, 5 controls".
pub(super) fn group(detail: &Detail) -> Access {
    let access = Access::new(Role::Group, detail.name.clone());
    match &detail.scenes {
        Some(list) => access.description(words(list)),
        None => access,
    }
}

/// The scene that is there, its letter, and how many controls there are. A
/// scene with no name of its own says only its letter.
fn words(list: &SceneListValue) -> String {
    let (there, count) = (list.still.there, list.still.names.len());
    let letter = scene_letter(there).to_string();
    let name = list
        .still
        .names
        .get(there)
        .filter(|name| **name != unnamed_scene(there));
    let name = name.map_or_else(String::new, |name| format!("{name}, "));
    let changed = if list.changed { ", changed" } else { "" };
    let controls = match list.still.lines.len() {
        1 => "1 control".to_string(),
        n => format!("{n} controls"),
    };
    format!("{name}{letter} of {count}{changed}, {controls}")
}

/// The button of one part.
fn button(list: &SceneListValue, part: ScenePart) -> Access {
    let access = match part {
        ScenePart::Letter(scene) => {
            let name = list.still.names.get(scene).cloned().unwrap_or_default();
            let state = if list.still.coming == Some(scene) {
                Some("coming")
            } else if list.still.there != scene {
                None
            } else if list.changed {
                Some("there, changed")
            } else {
                Some("there")
            };
            let access = Access::new(Role::Button, name);
            match state {
                Some(state) => access.description(state.to_string()),
                None => access,
            }
        }
        ScenePart::Add => Access::new(Role::Button, "Add a scene".to_string()),
        ScenePart::Store => Access::new(Role::Button, "Store".to_string()),
        ScenePart::Line(line) => {
            let name = list.still.lines.get(line).map_or("", |line| line.name.as_str());
            let now = list.live.get(line).map_or("", |live| live.text.as_str());
            let now = if now.is_empty() { "missing" } else { now };
            Access::new(Role::Button, format!("{name}, {now}"))
        }
    };
    if list.enabled(part) {
        access.action(Action::Click)
    } else {
        access.states(States {
            disabled: true,
            ..States::default()
        })
    }
}

/// Adds the nodes of a Scene list, when `detail` is one, and returns true. A
/// line that is scrolled out of view has its node too, in the place of the
/// whole list, so a reader finds every control.
pub(super) fn add(
    nodes: &mut CustomNodes,
    (id, detail, rect): (&UiId, &Detail, Option<WorldRect>),
    (control, menu, typed): (bool, bool, Option<&CanvasTyped>),
    window: &dyn Fn(WorldRect) -> Rect,
) -> bool {
    let Some(list) = &detail.scenes else {
        return false;
    };
    let whole = rect.map_or(Rect::new(Point::ORIGIN, Size::ZERO), |rect| {
        Rect::new(Point::new(rect.x, rect.y), Size::new(rect.width, rect.height))
    });
    for piece in crate::scene_lists::pieces(list) {
        let Piece::Cell { lane, step } = piece else { continue };
        let Some(part) = list.part((lane, step)) else { continue };
        let at = kudelma_canvas::scene_part_rect(whole, list, part, crate::canvas::canvas_style()).unwrap_or(whole);
        let place = window(WorldRect {
            x: at.x,
            y: at.y,
            width: at.width,
            height: at.height,
        });
        let node = piece_id(id, &detail.kind, piece);
        if let Some(typed) = typed.filter(|typed| typed.cell == Some((lane, step))) {
            add_node(
                nodes,
                &node.clone().with("field"),
                typed_access("Name of the scene", typed),
                typed.bounds,
            )
            .text_field(typed.text.clone(), typed.anchor, typed.caret)
            .stands_in_for(inside(&node));
            continue;
        }
        let access = button(list, part);
        let access = if menu && matches!(part, ScenePart::Letter(_)) {
            access.action(Action::ShowContextMenu)
        } else {
            access
        };
        let built = add_node(nodes, &node, access, place);
        if control {
            built.focusable();
        }
    }
    true
}
