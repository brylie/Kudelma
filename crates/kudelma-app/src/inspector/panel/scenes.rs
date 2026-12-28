//! The **Scene** part of the inspector as it is drawn (`docs/design/scene.md`,
//! Choosing the controls). `inspector/scenes.rs` has what it shows and does.

use super::rows::{Looks, body, section};
use crate::inspector::scenes::{SceneRows, line_key};
use crate::style;
use kudelma_ui::access::{Access, Role};
use kudelma_ui::{Align, Element, Length, Select};
use kudelma_ui_core::Key;

/// What the list of a Scene with no controls says.
const EMPTY: &str = "No controls yet. Select another module, and add one of its controls here, or from the menu of a control on the canvas.";

/// The parts for all the Scenes, under one heading. `None` with none.
pub(super) fn view(rows: &[SceneRows], looks: Looks) -> Option<Element> {
    let heading = if rows.first()?.own { "Controls" } else { "Scenes" };
    let parts = rows.iter().map(|row| part(row, looks).key(row.scene));
    let column = Element::column(parts).spacing(style::SPACE_ROW).width(Length::FILL);
    Some(
        Element::column([section(heading, looks), column.key("scenes")])
            .spacing(style::SPACE_GAP)
            .width(Length::FILL),
    )
}

/// One Scene: the list to add a control from, then a line for each control.
fn part(row: &SceneRows, looks: Looks) -> Element {
    let mut parts = Vec::new();
    if !row.own {
        parts.push(Element::text(row.name.clone(), style::BODY_TEXT).colour(looks.quiet));
    }
    if !row.free.is_empty() {
        let options = row.free.iter().map(|held| held.label.clone()).collect();
        let name = format!("Add to {}", row.name);
        parts.push(
            Element::select(Select::new(name, options, None, looks.select).prompt("Add a control", looks.quiet))
                .key("add")
                .takes_first([Key::Escape])
                .width(Length::FILL),
        );
    }
    for held in &row.held {
        let line = Element::row([
            Element::text(held.label.clone(), style::BODY_TEXT)
                .cut_middle()
                .colour(looks.text)
                .width(Length::FILL),
            crate::sidebar::remove_button("remove", format!("Remove {} from Scene", held.label)),
        ]);
        parts.push(
            line.spacing(style::SPACE_GAP)
                .align_y(Align::Center)
                .width(Length::FILL)
                .key(line_key(held)),
        );
    }
    if row.own && row.held.is_empty() {
        parts.push(body(EMPTY, looks.quiet).key("empty").access(Access::label(EMPTY)));
    }
    let name = if row.own {
        "Controls".to_string()
    } else {
        row.name.clone()
    };
    Element::column(parts)
        .spacing(style::SPACE_GAP)
        .width(Length::FILL)
        .access(Access::new(Role::Group, name))
}
