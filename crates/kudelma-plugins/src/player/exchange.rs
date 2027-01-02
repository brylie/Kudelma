//! Bounded ownership transfer for complete, already prepared graphs.
//! Only the control thread publishes and reclaims. There is one audio reader.
use super::graph::Graph;
use std::ptr::null_mut;
use std::sync::atomic::{
    AtomicPtr,
    Ordering::{AcqRel, Acquire, Release},
};

/// Every non-null slot owns one Box. Publication is latest-wins. Two
/// return slots cover an audio swap overlapping a second publication.
#[derive(Default)]
pub(super) struct Exchange {
    next: AtomicPtr<Graph>,
    returned: [AtomicPtr<Graph>; 2],
}

/// Take ownership before inspecting a graph. No borrowed pointer survives
/// the exchange, so a concurrent publisher cannot free a graph in use.
fn take(place: &AtomicPtr<Graph>) -> Option<Box<Graph>> {
    let raw = place.swap(null_mut(), AcqRel);
    if raw.is_null() {
        return None;
    }
    // SAFETY: exactly one swap takes each Box::into_raw pointer below.
    Some(unsafe { Box::from_raw(raw) })
}

impl Exchange {
    /// Control thread only. A host may load several states before processing.
    pub(super) fn publish(&self, next: Box<Graph>) {
        let old = self.next.swap(Box::into_raw(next), AcqRel);
        if !old.is_null() {
            // SAFETY: this publisher took exclusive ownership of an unplayed box.
            unsafe { drop(Box::from_raw(old)) };
        }
        self.collect();
    }

    /// The editor can reclaim old patches between paints.
    pub(super) fn collect(&self) {
        for slot in &self.returned {
            drop(take(slot));
        }
    }

    /// Only the owner of the audio graph writes a returned slot. A control
    /// thread can empty it in parallel, but can never occupy it.
    pub(super) fn receive(&self, current: &mut Box<Graph>) -> bool {
        if self.next.load(Acquire).is_null() {
            return false;
        }
        let Some(slot) = self.returned.iter().find(|p| p.load(Acquire).is_null()) else {
            return false;
        };
        let Some(next) = take(&self.next) else { return false };
        slot.store(Box::into_raw(std::mem::replace(current, next)), Release);
        true
    }

    /// The host cannot start an activation until the previous one has stopped.
    pub(super) fn clear(&self) {
        drop(take(&self.next));
        self.collect();
    }
}

impl Drop for Exchange {
    /// At instance destruction the audio thread has already returned.
    fn drop(&mut self) {
        self.clear();
    }
}
