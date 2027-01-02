//! The audio thread takes controls and editor notes from atomics. Each
//! instrument supplies its own parameter list, engine and state envelope.
use crate::{
    FIRST, VOICES,
    api::{Event, OFF, ON},
};
use std::sync::atomic::{
    AtomicBool, AtomicU32, AtomicU64,
    Ordering::{AcqRel, Acquire, Relaxed, Release},
};

#[cfg(not(feature = "patch-player"))]
mod piano;
#[cfg(feature = "patch-player")]
pub(crate) use crate::player::preset::*;
#[cfg(not(feature = "patch-player"))]
pub(crate) use piano::*;

pub(crate) type Params = [f64; COUNT];

/// Persistent sound controls, plus a separate channel for an attached view.
pub(crate) struct Shared {
    #[cfg(feature = "patch-player")]
    pub(crate) session: crate::player::Session,
    values: [AtomicU64; COUNT],
    pub(crate) revision: AtomicU64,
    pub(crate) keys: [AtomicU32; VOICES],
    pub(crate) pedals: [AtomicU32; 3],
    pub(crate) pending: [AtomicU32; VOICES],
    pub(crate) changed: AtomicBool,
    pub(crate) panic: AtomicBool,
}

impl Shared {
    /// Start with the product defaults and no pending input.
    pub(crate) fn new() -> Self {
        Self {
            #[cfg(feature = "patch-player")]
            session: crate::player::Session::new(),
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

    /// Publish the supplied controls and the associated graph at one revision.
    /// Browsing only supplies the macro prefix. Concurrent automation of
    /// the trailing output controls keeps its own atomic writes.
    /// No host or stream callback runs while the revision is odd.
    pub(crate) fn replace(&self, values: &[f64], publish: impl FnOnce(u64)) -> bool {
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
        publish(rev.wrapping_add(2));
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

    /// Deliver both halves of a quick tap, even if the host only starts
    /// processing after release. Each instrument chooses its own local ID.
    pub(crate) fn auditions(&self, channel: i16, id: i32, mut note: impl FnMut(Event)) {
        if !self.changed.swap(false, AcqRel) {
            return;
        }
        for (index, msg) in self.pending.iter().enumerate() {
            let bits = msg.swap(0, Acquire);
            if bits == 0 {
                continue;
            }
            let v = f32::from_bits(bits);
            let tap = Event {
                kind: ON,
                key: (index + FIRST) as i16,
                channel,
                id,
                velocity: v.abs(),
            };
            if tap.velocity > 0. {
                note(tap);
            }
            if v.is_sign_negative() {
                note(Event { kind: OFF, ..tap });
            }
        }
    }

    /// The fixed control section of both formats uses little-endian doubles.
    pub(crate) fn write_controls(&self, bytes: &mut [u8]) -> bool {
        let Some(values) = self.snapshot() else { return false };
        if bytes.len() != COUNT * 8 {
            return false;
        }
        for (dst, value) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(values) {
            dst.copy_from_slice(&value.to_le_bytes());
        }
        true
    }

    /// Decode the whole set before publishing any changes. A stepped
    /// parameter in a project must be exactly at a valid position.
    pub(crate) fn read_controls(bytes: &[u8]) -> Option<Params> {
        if bytes.len() != COUNT * 8 {
            return None;
        }
        let mut values = DEFAULT;
        for (id, src) in bytes.as_chunks::<8>().0.iter().enumerate() {
            let v = f64::from_le_bytes(*src);
            if !(0.0..=1.0).contains(&v) || (stepped(id) && v != v.round()) {
                return None;
            }
            values[id] = v;
        }
        Some(values)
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

/// A switch takes only the endpoints of its normalised range.
pub(crate) fn stepped(id: usize) -> bool {
    choices(id).is_some()
}
