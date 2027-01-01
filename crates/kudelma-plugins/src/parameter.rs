//! Text and editing rules for host parameters, independent of the host locale.
use crate::state::{BYPASS, COUNT, DAMPER, DEFAULT, MODEL, SOFT, VOICING};
use std::ffi::CStr;
use std::io::Write;

/// Stable host names in saved parameter order. The desktop editor also uses them.
pub(crate) const NAMES: [&CStr; COUNT] = [
    c"Piano",
    c"Voicing",
    c"Lid",
    c"Hammer",
    c"Resonance",
    c"Room",
    c"Action",
    c"Sustain",
    c"Soft pedal",
    c"Level",
    c"Bypass",
];

/// The two labels are the complete set of values for a switch.
pub(crate) fn choices(id: usize) -> Option<[&'static str; 2]> {
    match id {
        MODEL => Some(["Concert Grand", "Upright"]),
        VOICING => Some(["Warm", "Deep"]),
        BYPASS => Some(["Off", "On"]),
        _ => None,
    }
}

/// Write one host-facing value, with a final zero even when truncated.
pub(crate) fn format(id: usize, value: f64, out: &mut [u8]) -> bool {
    if id >= COUNT || !value.is_finite() {
        return false;
    }
    let Some((last, mut out)) = out.split_last_mut() else {
        return false;
    };
    let result = if let Some(labels) = choices(id) {
        out.write_all(labels[usize::from(value >= 0.5)].as_bytes())
    } else {
        let v = (value.clamp(0., 1.) * 10_000_000.).round() as u32;
        let (whole, mut part) = (v / 100_000, v % 100_000);
        if part == 0 {
            write!(out, "{whole}%")
        } else {
            let mut width = 5;
            while part.is_multiple_of(10) {
                part /= 10;
                width -= 1;
            }
            write!(out, "{whole}.{part:0width$}%")
        }
    };
    *out.first_mut().unwrap_or(last) = 0;
    result.is_ok()
}

/// Accept a complete label or decimal percentage. Keep the existing rounding order.
pub(crate) fn parse(id: usize, text: &str) -> Option<f64> {
    if id >= COUNT {
        return None;
    }
    if let Some([a, b]) = choices(id) {
        return match text {
            s if s == a || s == "0" => Some(0.),
            s if s == b || s == "1" => Some(1.),
            _ => None,
        };
    }
    let text = text.strip_suffix('%').unwrap_or(text);
    let (a, b) = text.split_once('.').unwrap_or((text, ""));
    let digit = |c: char| c.to_digit(10).map(f64::from);
    let whole = a.chars().try_fold(0., |v, c| Some(v * 10. + digit(c)?))?;
    let mut place = 1.;
    let v = b.chars().try_fold(whole, |v, c| {
        place *= 0.1;
        Some(digit(c)?.mul_add(place, v))
    })?;
    (v <= 100. && !(a.is_empty() && b.is_empty())).then_some(v / 100.)
}

/// Order matches Key in the native window adapters. Raw codes are checked
/// before use so an unknown key cannot change a control.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Key {
    Next,
    Previous,
    Less,
    More,
    Minimum,
    Maximum,
    Press,
}

impl Key {
    /// Decode the small, format-independent set of editor commands.
    pub(crate) fn decode(code: u32) -> Option<Self> {
        use Key::*;
        [Next, Previous, Less, More, Minimum, Maximum, Press]
            .get(code as usize)
            .copied()
    }

    /// Keep a full pedal switch distinct from a double-click reset.
    pub(crate) fn value(self, id: usize, current: f64, fine: bool) -> f64 {
        let step = if fine { 0.002 } else { 0.02 };
        match self {
            Self::Less => current - step,
            Self::More => current + step,
            Self::Minimum => 0.,
            Self::Maximum => 1.,
            Self::Press if matches!(id, DAMPER | SOFT) => f64::from(current == 0.),
            Self::Press => DEFAULT.get(id).copied().unwrap_or(current),
            _ => current,
        }
        .clamp(0., 1.)
    }
}

/// Adjust a dial from the previous pointer position so Shift never causes a jump.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_drag(current: f64, right: f64, up: f64, fine: bool) -> f64 {
    let travel = if fine { 1120. } else { 145. };
    (current + (up + right * 0.45) / travel).clamp(0., 1.)
}

/// AppKit sliders follow the same steps as the two other native editors.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_key_value(code: u32, id: u32, current: f64, fine: bool) -> f64 {
    Key::decode(code).map_or(current, |key| key.value(id as usize, current, fine))
}
