//! The app's switch: a track with its knob at the end it is turned to
//! (visual-system.md, Switches).

use crate::style;
use loom_ui::access::{Access, Action, Role, Value};
use loom_ui::{Align, Element, Length};

/// A switch named `name` to a screen reader, showing `shown` beside it: a
/// track with its knob at the end it is turned to. The stats bar's developer
/// switches, the inspector's Off and On, and a modulation card's on use it
/// (visual-system.md, Switches). With `shown` empty it is the track alone,
/// where the row around it already says what it turns on.
pub(crate) fn switch(look: style::SwitchLook, name: &str, shown: &str, on: bool) -> Element {
    let inset = style::SPACE_TIGHT;
    let knob = style::SWITCH - inset - inset;
    let track = Element::row([Element::space(Length::Fixed(knob), Length::Fixed(knob))
        .background(look.knob)
        .radius(knob / 2.0)])
    .width(Length::Fixed(style::SWITCH * 2.0))
    .height(Length::Fixed(style::SWITCH))
    .padding(inset)
    .align_x(if on { Align::End } else { Align::Start })
    .align_y(Align::Center)
    .background(if on { look.on } else { look.off })
    .radius(style::SWITCH / 2.0);
    let mut parts = vec![track];
    if !shown.is_empty() {
        parts.push(Element::text(shown, style::BODY_TEXT));
    }
    Element::row(parts)
        .spacing(style::SPACE_GAP)
        .align_y(Align::Center)
        .focusable()
        .access(
            Access::new(Role::Switch, name)
                .value(Value::On(on))
                .action(Action::Click),
        )
}
