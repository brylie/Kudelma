//! The button role tables (visual-system.md, Role tokens).

use super::hex;
use crate::{ButtonRole, ButtonState, Buttons};
use loom_ui_core::Color;

/// The share a raised grey button is lighter at its top and darker at its
/// foot, as a module's button is (`canvas.controls.cap_shade`): #646B79 to
/// #484D58 round `surfaces.cap`.
const GREY_SHADE: f32 = 0.16;

/// The share a raised coloured button is shaded: less than a grey one, so
/// its dark label keeps its contrast at the foot.
const COLOUR_SHADE: f32 = 0.06;

/// The opacity of a raised button's light top edge
/// (`canvas.controls.cap_light`).
const TOP_LIGHT: f32 = 0.22;

/// How far a pressed button's inner shade reaches
/// (`canvas.controls.well_shade`).
const SINK: f32 = 3.0;

/// A raised state: it waits to be pressed.
const fn raised(fill: Color, text: Color, shade: f32) -> ButtonState {
    ButtonState {
        fill,
        text,
        shade,
        light: TOP_LIGHT,
        sink: 0.0,
    }
}

/// A sunk state: held, or a mode that is on.
const fn sunk(fill: Color, text: Color) -> ButtonState {
    ButtonState {
        fill,
        text,
        shade: 0.0,
        light: 0.0,
        sink: SINK,
    }
}

/// A flat state with a fill: turned off, or a plain button's feedback.
const fn filled(fill: Color, text: Color) -> ButtonState {
    ButtonState {
        fill,
        text,
        shade: 0.0,
        light: 0.0,
        sink: 0.0,
    }
}

/// A state with no fill.
const fn bare(text: Color) -> ButtonState {
    filled(Color::TRANSPARENT, text)
}

/// The dark theme's buttons: raised to press and sunk while held, as a
/// module's buttons are (visual-system.md, Button roles, ADR-0093).
pub(crate) const BUTTONS: Buttons = Buttons {
    primary: ButtonRole {
        normal: raised(super::ACCENT, hex(0x14241A), COLOUR_SHADE),
        hovered: raised(hex(0x95D5AF), hex(0x14241A), COLOUR_SHADE),
        pressed: sunk(hex(0x539D70), hex(0x14241A)),
        off: filled(hex(0x435149), hex(0xC4D2C9)),
    },
    // Lit and pressed in: the primary's pine green, sunk in every state, so a
    // mode that is on reads as held down, not as the view's main action.
    lit: ButtonRole {
        normal: sunk(super::ACCENT, hex(0x14241A)),
        hovered: sunk(hex(0x84C99F), hex(0x14241A)),
        pressed: sunk(hex(0x539D70), hex(0x14241A)),
        off: filled(hex(0x435149), hex(0xC4D2C9)),
    },
    secondary: ButtonRole {
        normal: raised(hex(0x565C69), hex(0xECEEF2), GREY_SHADE),
        hovered: raised(hex(0x606674), hex(0xFFFFFF), GREY_SHADE),
        pressed: sunk(hex(0x3A3F49), hex(0xECEEF2)),
        off: filled(hex(0x33363E), hex(0xA8B0BF)),
    },
    danger: ButtonRole {
        normal: raised(hex(0xED8787), hex(0x0E0E10), COLOUR_SHADE),
        hovered: raised(hex(0xF5A3A3), hex(0x0E0E10), COLOUR_SHADE),
        pressed: sunk(hex(0xD96464), hex(0x0E0E10)),
        off: filled(hex(0x5A3434), hex(0xC9ABAB)),
    },
    plain: ButtonRole {
        normal: bare(hex(0xE6E8EE)),
        hovered: filled(hex(0x40444F), hex(0xE6E8EE)),
        pressed: filled(hex(0x50556A), hex(0xE6E8EE)),
        off: bare(hex(0x8E929C)),
    },
};
