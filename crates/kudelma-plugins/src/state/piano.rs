//! The original, fixed-size Kudelma Pianos preset.
use super::{Params, Shared};

pub(crate) const MODEL: usize = 0;
pub(crate) const VOICING: usize = 1;
pub(crate) const LID: usize = 2;
pub(crate) const HAMMER: usize = 3;
pub(crate) const RESONANCE: usize = 4;
pub(crate) const ROOM: usize = 5;
pub(crate) const ACTION: usize = 6;
pub(crate) const DAMPER: usize = 7;
pub(crate) const SOFT: usize = 8;
pub(crate) const LEVEL: usize = 9;
pub(crate) const BYPASS: usize = 10;
pub(crate) const COUNT: usize = 11;
pub(crate) const DEFAULT: Params = [0., 0., 0.5, 0.5, 0.5, 0.5, 0.5, 0., 0., 0.6, 0.];

/// Stable host names in saved parameter order.
pub(crate) const NAMES: [&std::ffi::CStr; COUNT] = [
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

const HEADER: [u8; 8] = *b"KDPI\x01\x00\x0b\x00";
pub(crate) const BYTES: usize = HEADER.len() + 8 * COUNT;
pub(crate) type Chunk = [u8; BYTES];

impl Shared {
    /// Transfer the whole piano state before applying it.
    pub(crate) fn transfer(&self, load: bool, mut io: impl FnMut(&mut [u8]) -> bool) -> bool {
        let mut bytes = [0; BYTES];
        (load || self.save(&mut bytes)) && io(&mut bytes) && (!load || self.load(&bytes))
    }

    /// Save a fixed, endian-independent state. MIDI and ringing strings are transient.
    pub(crate) fn save(&self, bytes: &mut Chunk) -> bool {
        bytes[..HEADER.len()].copy_from_slice(&HEADER);
        self.write_controls(&mut bytes[HEADER.len()..])
    }

    /// Reject a malformed preset in full before publishing any parameter.
    pub(crate) fn load(&self, bytes: &Chunk) -> bool {
        if !bytes.starts_with(&HEADER) {
            return false;
        }
        Self::read_controls(&bytes[HEADER.len()..]).is_some_and(|values| self.replace(&values, |_| {}))
    }
}
