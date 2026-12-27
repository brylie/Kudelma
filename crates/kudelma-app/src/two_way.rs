//! The app's two-way box: a choice of two equal names, outside the canvas
//! (panel-widgets.md, Two-way box).

use crate::style;
use kudelma_style::DARK;
use kudelma_ui::access::{Access, Action, Role};
use kudelma_ui::{Align, Element, Length, Looks, Padding, StateLook};
use kudelma_ui_core::Color;

/// A two-way box named `name` to a screen reader, `width` wide, that shows the
/// chosen one of `options`. It is a button: a click changes to the other. It
/// looks as a list does, with two pips in place of the list's mark.
pub(crate) fn two_way(name: &str, options: [&str; 2], second: bool, width: f32) -> Element {
    let like = style::select();
    let controls = &DARK.canvas.controls;
    let pip = |chosen: bool| {
        let size = Length::Fixed(controls.two_way_pip);
        let pip = Element::space(size, size).radius(controls.two_way_pip * 0.5);
        if chosen {
            pip.background(like.mark)
        } else {
            pip.border(controls.two_way_pip_ring, like.mark)
        }
    };
    let (now, other) = if second {
        (options[1], options[0])
    } else {
        (options[0], options[1])
    };
    let pips = Element::row([pip(!second), pip(second)]).spacing(controls.two_way_pip_gap);
    let state = |fill: Color| StateLook {
        background: Some(fill),
        text: Some(like.colour),
        quiet: None,
        relief: like.relief,
        shadow: None,
    };
    let hovered = state(like.hovered.unwrap_or(like.background));
    Element::row([
        Element::text(now, like.text).colour(like.colour),
        Element::space(Length::FILL, Length::Shrink),
        pips,
    ])
    .align_y(Align::Center)
    .padding(Padding::symmetric(like.padding_y, like.padding_x))
    .width(Length::Fixed(width))
    // It rests sunk, so no state moves its words down.
    .relief(like.relief)
    .looks(Looks {
        normal: state(like.background),
        hovered,
        pressed: hovered,
        off: state(like.background),
    })
    .radius(like.radius)
    .hover_text(format!("{now}. Click for {other}."))
    .focusable()
    .access(
        Access::new(Role::Button, format!("{name}: {now}"))
            .description(format!("Press for {other}."))
            .action(Action::Click),
    )
}
