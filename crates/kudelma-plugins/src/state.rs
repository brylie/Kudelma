//! The main thread and audio thread share only lock-free scalar values.
//! The audio thread owns every mutable string, hammer and delay.
use crate::keyboard::{FIRST, VOICES};
use std::sync::atomic::{
    AtomicBool, AtomicU32, AtomicU64,
    Ordering::{AcqRel, Acquire, Relaxed, Release},
};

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
pub(crate) type Params = [f64; COUNT];
pub(crate) const DEFAULT: Params = [0., 0., 0.5, 0.5, 0.5, 0.5, 0.5, 0., 0., 0.6, 0.];
const HEADER: [u8; 8] = *b"KDPI\x01\x00\x0b\x00";
pub(crate) const BYTES: usize = HEADER.len() + 8 * COUNT;
pub(crate) type Chunk = [u8; BYTES];

/// Persistent sound controls, plus a separate channel for an attached view.
pub(crate) struct Shared {
    values: [AtomicU64; COUNT],
    revision: AtomicU64,
    pub(crate) keys: [AtomicU32; VOICES],
    pub(crate) pedals: [AtomicU32; 3],
    pub(crate) pending: [AtomicU32; VOICES],
    pub(crate) changed: AtomicBool,
    pub(crate) panic: AtomicBool,
}

impl Shared {
    /// Start with the Warm concert grand, pedals up.
    pub(crate) fn new() -> Self {
        Self {
            values: DEFAULT.map(|v| AtomicU64::new(v.to_bits())),
            revision: AtomicU64::new(0),
            keys: std::array::from_fn(|_| AtomicU32::new(0)),
            pedals: std::array::from_fn(|_| AtomicU32::new(0)),
            pending: std::array::from_fn(|_| AtomicU32::new(0)),
            changed: AtomicBool::new(false),
            panic: AtomicBool::new(false),
        }
    }

    /// Keep stepped choices exact, even with an imprecise host.
    pub(crate) fn set(&self, id: usize, value: f64) -> bool {
        if !value.is_finite() || id >= COUNT {
            return false;
        }
        let value = value.clamp(0., 1.);
        let value = if stepped(id) { value.round() } else { value };
        self.values[id].store(value.to_bits(), Release);
        true
    }

    /// Obtain one host-normalised value.
    pub(crate) fn get(&self, id: usize) -> f64 {
        self.values.get(id).map_or(0., |v| f64::from_bits(v.load(Acquire)))
    }

    /// If a preset is being replaced, keep the previous controls for this span.
    /// Never wait for the state reader on the main thread.
    pub(crate) fn snapshot(&self) -> Option<Params> {
        let before = self.revision.load(Acquire);
        if before & 1 != 0 {
            return None;
        }
        let values = std::array::from_fn(|i| self.get(i));
        std::sync::atomic::fence(Acquire);
        (before == self.revision.load(Acquire)).then_some(values)
    }

    /// Save a fixed, endian-independent state. MIDI and ringing strings are transient.
    pub(crate) fn save(&self, bytes: &mut Chunk) -> bool {
        let Some(values) = self.snapshot() else {
            return false;
        };
        bytes[..HEADER.len()].copy_from_slice(&HEADER);
        for (dst, value) in bytes[HEADER.len()..].as_chunks_mut::<8>().0.iter_mut().zip(values) {
            dst.copy_from_slice(&value.to_le_bytes());
        }
        true
    }

    /// Reject a malformed preset in full before publishing any parameter.
    pub(crate) fn load(&self, bytes: &Chunk) -> bool {
        if !bytes.starts_with(&HEADER) {
            return false;
        }
        let mut values = DEFAULT;
        for (id, src) in bytes[HEADER.len()..].as_chunks::<8>().0.iter().enumerate() {
            let v = f64::from_le_bytes(*src);
            if !(0.0..=1.0).contains(&v) || (stepped(id) && v != v.round()) {
                return false;
            }
            values[id] = v;
        }
        let rev = self.revision.load(Acquire);
        if rev & 1 != 0
            || self
                .revision
                .compare_exchange(rev, rev.wrapping_add(1), AcqRel, Relaxed)
                .is_err()
        {
            return false;
        }
        for (dst, value) in self.values.iter().zip(values) {
            dst.store(value.to_bits(), Release);
        }
        self.revision.store(rev.wrapping_add(2), Release);
        true
    }

    /// Send the last mouse position on each key to the next render block.
    /// A release cannot get dropped, even if the host suspends processing.
    pub(crate) fn audition(&self, key: usize, velocity: f32) {
        if let Some(slot) = self.pending.get(key.wrapping_sub(FIRST))
            && velocity.is_finite()
        {
            if velocity > 0. {
                slot.store(velocity.min(1.).to_bits(), Release);
            } else {
                // Add a release flag to any as yet unplayed tap. If the
                // audio thread took the strike already, only the flag remains.
                slot.fetch_or((-0.0_f32).to_bits(), Release);
            }
            self.changed.store(true, Release);
        }
    }

    /// Cancel pending taps too, including a press during host suspension.
    pub(crate) fn silence(&self) {
        for slot in &self.pending {
            slot.store(0, Release);
        }
        self.panic.store(true, Release)
    }

    /// The editor reads velocity and pedal travel without borrowing the engine.
    pub(crate) fn held(&self, key: usize) -> f32 {
        self.keys
            .get(key.wrapping_sub(FIRST))
            .map_or(0., |v| f32::from_bits(v.load(Acquire)))
    }

    /// Effective travel includes both saved and live pedal positions.
    pub(crate) fn pedal(&self, index: usize) -> f32 {
        self.pedals.get(index).map_or(0., |v| f32::from_bits(v.load(Acquire)))
    }
}

/// Model, voicing and bypass are the only switches in the saved state.
pub(crate) fn stepped(id: usize) -> bool {
    crate::parameter::choices(id).is_some()
}
