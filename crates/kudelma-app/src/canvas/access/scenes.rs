//! What a screen reader meets on a Scene list (panel-widgets.md, Scene list): a
//! group that says which scene is there, and in it a button for each line,
//! with a combo box for its curve, and one for each letter, "+", and Store.

use super::select::list_access;
use super::{add as add_node, inside, typed_access};
use crate::a11y::tree::{Detail, Piece, curve_list_id, piece_id, tile_id};
use crate::snapshot::Rect as WorldRect;
use kudelma_canvas::{CanvasList, CanvasTyped, SceneListValue, ScenePart, scene_letter, unnamed_scene};
use kudelma_ui::CustomNodes;
use kudelma_ui::access::{Access, Action, Role, States, Value};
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
/// scene with no name of its own says only its letter. On a surface: "Quiet
/// verse, 1 of 2".
fn words(list: &SceneListValue) -> String {
    let (there, count) = (list.still.there, list.still.names.len());
    let letter = scene_letter(there).to_string();
    let name = list
        .still
        .names
        .get(there)
        .filter(|name| **name != unnamed_scene(there));
    let name = name.map_or_else(String::new, |name| format!("{name}, "));
    if list.still.on_surface {
        // The names stand alone there, with no letters and no lines.
        let name = list.still.names.get(there).map_or("", String::as_str);
        let changed = if list.changed { ", changed" } else { "" };
        return format!("{name}{changed}, {} of {count}", there + 1);
    }
    let changed = if list.changed { ", changed" } else { "" };
    let controls = match list.still.lines.len() {
        1 => "1 control".to_string(),
        n => format!("{n} controls"),
    };
    format!("{name}{letter} of {count}{changed}, {controls}")
}

/// The name of the combo box of a line's curve: "Filter Cutoff curve".
fn curve_name(list: &SceneListValue, line: usize) -> String {
    let name = list.still.lines.get(line).map_or("", |line| line.name.as_str());
    format!("{name} curve")
}

/// Adds the open list of the curve of `line`: a list box in the tile, and its
/// choices.
fn add_curve_list(
    nodes: &mut CustomNodes,
    (id, detail, list): (&UiId, &Detail, &SceneListValue),
    (line, open, tile): (usize, &CanvasList, u32),
) {
    let curves = &list.still.curves;
    let access = Access::new(Role::ListBox, curve_name(list, line)).size_of_set(open.rows.len());
    add_node(nodes, &curve_list_id(id, &detail.kind, line), access, open.bounds).held_in(inside(&tile_id(tile)));
    for (at, &choice) in open.rows.iter().enumerate() {
        let Some(name) = curves.names.get(choice) else {
            continue;
        };
        let access = Access::new(Role::ListBoxOption, name.clone())
            .states(States {
                selected: at == open.highlight,
                ..States::default()
            })
            .position_in_set(at)
            .action(Action::Click);
        let access = match curves.notes.get(choice) {
            Some(&note) => access.description(note),
            None => access,
        };
        let id = piece_id(id, &detail.kind, Piece::CurveOption { line, choice });
        add_node(nodes, &id, access, open.row_bounds(at));
    }
}

/// The node of one part.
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
        ScenePart::Pick => Access::new(Role::Button, "Pick controls".to_string()).value(Value::On(list.still.picking)),
        ScenePart::Store => Access::new(Role::Button, "Store".to_string()),
        ScenePart::Line(line) => {
            let name = list.still.lines.get(line).map_or("", |line| line.name.as_str());
            let now = list.live.get(line).map_or("", |live| live.text.as_str());
            let now = if now.is_empty() { "missing" } else { now };
            Access::new(Role::Button, format!("{name}, {now}"))
        }
        ScenePart::Curve(line) => {
            let words = list.still.curves.words(list.curve(line).unwrap_or_default());
            return Access::new(Role::ComboBox, curve_name(list, line)).value(Value::Text(words));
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
/// whole list, so a reader finds every control. `open` is the open list of a
/// line's curve, and the tile.
pub(super) fn add(
    nodes: &mut CustomNodes,
    (id, detail, rect): (&UiId, &Detail, Option<WorldRect>),
    (control, menu, typed): (bool, bool, Option<&CanvasTyped>),
    open: Option<(&CanvasList, u32)>,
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
        let own = match part {
            ScenePart::Curve(line) => Some((line, open.filter(|(open, _)| open.line == Some(line)))),
            _ => None,
        };
        let access = match own {
            Some((line, open)) => {
                let ids = open.map(|(open, _)| {
                    let choice = open.option();
                    let option = piece_id(id, &detail.kind, Piece::CurveOption { line, choice });
                    (curve_list_id(id, &detail.kind, line), option)
                });
                list_access(access, ids)
            }
            None => access,
        };
        let built = add_node(nodes, &node, access, place);
        if control {
            built.focusable();
        }
        if let Some((line, Some((open, tile)))) = own {
            add_curve_list(nodes, (id, detail, list), (line, open, tile));
        }
    }
    true
}
