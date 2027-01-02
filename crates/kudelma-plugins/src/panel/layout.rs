//! Both the renderer and pointer hit testing use these logical coordinates.
use crate::{FIRST, VOICES, state::*};

pub(super) const WIDTH: i32 = 832;
pub(super) const HEIGHT: i32 = 462;
pub(super) const HERO: i32 = 158;
pub(super) const EDGE: i32 = 16;
pub(super) const KEY_TOP: i32 = 296;
pub(super) const KEY_HEIGHT: i32 = 134;
pub(super) const PEDAL_START: i32 = 613;
pub(super) const TRAVEL: i32 = 193;

/// A half-open rectangle in the editor's unscaled coordinate system.
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Describe a control or key from its top left corner and size.
pub(super) const fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

impl Rect {
    /// Edges shared by two controls belong to only one.
    pub(super) fn contains(self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }
}

/// A button chooses one setting or performs an action. A slider owns one gesture.
#[derive(Clone, Copy)]
pub(super) enum Control {
    #[cfg(feature = "patch-player")]
    Library,
    #[cfg(feature = "patch-player")]
    Open,
    #[cfg(not(feature = "patch-player"))]
    Select(usize, bool, &'static str),
    Reset,
    Silence,
    Bypass,
    Slider(usize),
}

use Control::*;

/// The table order also defines Tab navigation and the Reset targets.
#[cfg(not(feature = "patch-player"))]
pub(super) const CONTROLS: [(Rect, Control); 15] = [
    (rect(26, 109, 78, 31), Select(MODEL, false, "Grand")),
    (rect(106, 109, 78, 31), Select(MODEL, true, "Upright")),
    (rect(203, 109, 67, 31), Select(VOICING, false, "Warm")),
    (rect(272, 109, 67, 31), Select(VOICING, true, "Deep")),
    (rect(619, 17, 58, 28), Reset),
    (rect(681, 17, 64, 28), Silence),
    (rect(749, 17, 65, 28), Bypass),
    (rect(12, 167, 95, 112), Slider(LID)),
    (rect(107, 167, 95, 112), Slider(HAMMER)),
    (rect(202, 167, 95, 112), Slider(RESONANCE)),
    (rect(297, 167, 95, 112), Slider(ROOM)),
    (rect(392, 167, 95, 112), Slider(ACTION)),
    (rect(487, 167, 95, 112), Slider(LEVEL)),
    (rect(604, 169, 211, 49), Slider(DAMPER)),
    (rect(604, 226, 211, 49), Slider(SOFT)),
];

/// Eight stable slots followed by the instrument's own output level.
#[cfg(feature = "patch-player")]
pub(super) const CONTROLS: [(Rect, Control); 5 + MACROS + 1] = {
    let mut list = [(rect(0, 0, 0, 0), Reset); 5 + MACROS + 1];
    list[0] = (rect(432, 17, 83, 30), Library);
    list[1] = (rect(521, 17, 85, 30), Open);
    list[2] = (rect(619, 17, 58, 30), Reset);
    list[3] = (rect(681, 17, 64, 30), Silence);
    list[4] = (rect(749, 17, 65, 30), Bypass);
    let mut i = 0;
    while i <= LEVEL {
        list[5 + i] = (rect(11 + 90 * i as i32, 167, 90, 112), Slider(i));
        i += 1;
    }
    list
};

/// Only Pianos has two horizontal pedal sliders.
pub(super) fn horizontal(id: usize) -> bool {
    #[cfg(not(feature = "patch-player"))]
    {
        matches!(id, DAMPER | SOFT)
    }
    #[cfg(feature = "patch-player")]
    {
        let _ = id;
        false
    }
}

/// Black keys sit above the neighbouring white keys in both drawing and input.
pub(super) const fn black(note: usize) -> bool {
    matches!(note % 12, 1 | 3 | 6 | 8 | 10)
}

/// Round the 52 white key edges separately to keep the far end in bounds.
const fn left(i: i32) -> i32 {
    EDGE + (i * (WIDTH - 2 * EDGE) + 26) / 52
}

/// Stagger the pairs and trios of black keys around the white key divisions.
pub(super) const KEYS: [Rect; VOICES] = {
    let mut keys = [rect(0, 0, 0, 0); VOICES];
    let (mut i, mut white) = (0, 0);
    while i < VOICES {
        let n = (FIRST + i) % 12;
        let x = left(white);
        keys[i] = if black(n) {
            let bias = match n {
                1 | 6 => -1,
                3 | 10 => 1,
                _ => 0,
            };
            rect(x - 5 + bias, KEY_TOP, 10, 82)
        } else {
            white += 1;
            rect(x, KEY_TOP, left(white) - x, KEY_HEIGHT)
        };
        i += 1;
    }
    keys
};
