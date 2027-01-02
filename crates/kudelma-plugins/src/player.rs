//! One native instance of the modular engine. Only prepared graphs and
//! bounded, sample-timed messages cross the audio boundary.
mod exchange;
mod graph;
pub(crate) mod preset;

use crate::{
    FIRST, N,
    api::{Event, ON},
    state::*,
};
pub(crate) use graph::Details;
use graph::Graph;
use kudelma_core::{HostTransport, MidiEvent, TimeSignature};
pub(crate) use preset::Session;
use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed};

const FREE: i32 = -2;
const LOCAL: i32 = -3;

/// Host note IDs disambiguate a late release after a repeated strike.
/// The desktop engine receives ordinary zero-based MIDI channel messages.
pub(crate) struct Engine {
    graph: Box<Graph>,
    owners: [[i32; 128]; 16],
    samples: [f32; 2 * N],
    ramp: Option<TempoRamp>,
    hosted: bool,
}

impl Engine {
    /// Prepare all mutable storage at activation, before any render callbacks.
    pub(crate) fn activate(s: &Shared, rate: f32) -> Option<Self> {
        Some(Self {
            graph: s.start(rate)?,
            owners: [[FREE; 128]; 16],
            samples: [0.; 2 * N],
            ramp: None,
            hosted: false,
        })
    }

    /// Drop physical keyboard indications without changing the saved controls.
    fn release(&mut self, shared: &Shared) {
        self.owners.fill([FREE; 128]);
        for key in &shared.keys {
            key.store(0, Relaxed);
        }
    }

    /// Stop voices and clear effect memories without rebuilding the patch.
    pub(crate) fn reset(&mut self, s: &Shared) {
        self.graph.engine.reset_voices();
        self.release(s);
    }

    /// A patch and its controls always take effect together. An editor load
    /// mid-block must not apply the new values to the previous graph.
    fn sync(&mut self, s: &Shared) {
        if let Some(values) = s.snapshot()
            && self.graph.revision == s.revision.load(Acquire)
        {
            if values[BYPASS] != self.graph.values[BYPASS] {
                self.reset(s);
            }
            self.graph.apply(values);
        }
    }

    /// Adopt the latest complete graph between blocks and empty the editor keys.
    pub(crate) fn begin(&mut self, s: &Shared) {
        if s.session.exchange.receive(&mut self.graph) {
            self.release(s);
        }
        if s.panic.swap(false, AcqRel) {
            self.reset(s);
        }
        self.sync(s);
        s.auditions(0, LOCAL, |event| self.note(s, event));
    }

    /// A live MIDI note with a matching ID, or any note for a wildcard ID.
    pub(crate) fn alive(&self, key: usize, channel: i16, id: i32) -> bool {
        self.owners
            .get(channel as usize)
            .and_then(|row| row.get(key))
            .is_some_and(|&owner| owner != FREE && (id == owner || id == -1 && owner != LOCAL))
    }

    /// Release only the selected host owner. Other channels may hold this pitch.
    fn lift(&mut self, s: &Shared, key: usize, channel: i16, id: i32) {
        if self.alive(key, channel, id) {
            self.graph.midi.send(MidiEvent::note_off(0, channel as u8, key as u8));
            self.owners[channel as usize][key] = FREE;
            if let Some(indicator) = s.keys.get(key.wrapping_sub(FIRST))
                && self.owners.iter().all(|row| row[key] == FREE)
            {
                indicator.store(0, Relaxed);
            }
        }
    }

    /// The adapters split at each event. MIDI frame zero is the first
    /// sample of the new span, even within a long host buffer.
    pub(crate) fn note(&mut self, s: &Shared, e: Event) {
        self.sync(s);
        if self.graph.values[BYPASS] != 0. || !(-1..128).contains(&e.key) || !(-1..16).contains(&e.channel) {
            return;
        }
        if e.kind == ON {
            if e.channel < 0 || e.key < 0 || !e.velocity.is_finite() {
                return;
            }
            let key = e.key as usize;
            let v = (e.velocity * 127.).round().clamp(1., 127.) as u8;
            if self
                .graph
                .midi
                .send(MidiEvent::note_on(0, e.channel as u8, e.key as u8, v))
            {
                self.owners[e.channel as usize][key] = e.id;
                if let Some(indicator) = s.keys.get(key.wrapping_sub(FIRST)) {
                    indicator.store((f32::from(v) / 127.).to_bits(), Relaxed);
                }
            }
        } else {
            let channels = if e.channel < 0 { 0..16 } else { e.channel..e.channel + 1 };
            for ch in channels {
                if e.key >= 0 {
                    self.lift(s, e.key as usize, ch, e.id);
                } else {
                    for key in 0..128 {
                        self.lift(s, key, ch, e.id);
                    }
                }
            }
        }
    }

    /// Preserve channel, pitch-bend resolution and pressure across both hosts.
    pub(crate) fn channel_control(&mut self, s: &Shared, cc: u16, v: f32, channel: u8) {
        if channel >= 16 || !v.is_finite() {
            return;
        }
        self.sync(s);
        if self.graph.values[BYPASS] != 0. {
            return;
        }
        let v = v.clamp(0., 1.);
        let value = (v * 127.).round() as u8;
        let message = match cc {
            0..=127 => {
                if matches!(cc, 120 | 123) {
                    for key in 0..128 {
                        self.lift(s, key, i16::from(channel), -1);
                    }
                }
                MidiEvent::control_change(0, channel, cc as u8, value)
            }
            128 => MidiEvent::pitch_bend(
                0,
                channel,
                ((2. * v - 1.) * if v < 0.5 { 8192. } else { 8191. }).round() as i16,
            ),
            129 => MidiEvent::channel_pressure(0, channel, value),
            130..=257 => MidiEvent::poly_pressure(0, channel, (cc - 130) as u8, value),
            _ => return,
        };
        self.graph.midi.send(message);
    }

    /// A patch may become audible after an arbitrarily long rest.
    pub(crate) fn motion(&self) -> bool {
        true
    }

    /// The same stereo engine and safety stage run at every block size.
    pub(crate) fn render(&mut self, s: &Shared, count: usize) -> &[f32] {
        let _denormals = kudelma_rt::ScopedFlushDenormals::new();
        self.sync(s);
        let count = count.min(N);
        let (left, right) = self.samples.split_at_mut(N);
        let (left, right) = (&mut left[..count], &mut right[..count]);
        if let Some(ramp) = &mut self.ramp {
            for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                ramp.host.tempo = Some(ramp.base + ramp.step * ramp.frame as f64);
                self.graph.engine.set_host_transport(Some(ramp.host));
                self.graph
                    .engine
                    .process(std::slice::from_mut(l), std::slice::from_mut(r));
                ramp.frame += 1;
            }
        } else {
            self.graph.engine.process(left, right);
        }
        if self.graph.revision == s.revision.load(Acquire) {
            s.session.report(self.graph.engine.transport_info(), self.hosted);
        }
        let gain = self.graph.values[LEVEL] as f32;
        if self.graph.values[BYPASS] != 0. {
            left.fill(0.);
            right.fill(0.);
        } else if gain != 1. {
            for v in left.iter_mut().chain(right) {
                *v *= gain;
            }
        }
        &self.samples
    }
}

/// CLAP can send a linear BPM ramp instead of many separate events.
/// Count frames from its start, including across splits at note events.
struct TempoRamp {
    host: HostTransport,
    base: f64,
    step: f64,
    frame: u64,
}

/// A host can supply play state alone. An absent position or tempo comes
/// through as NaN. A missing transport returns to the patch clock.
// SAFETY: this symbol belongs only to the Patch Player bridge.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn kp_transport(
    engine: &mut Engine,
    present: bool,
    playing: bool,
    tempo: f64,
    position: f64,
    numerator: u32,
    denominator: u32,
    increment: f64,
) {
    let meter = TimeSignature::new(numerator, denominator);
    let mut host = HostTransport {
        playing,
        tempo: tempo.is_finite().then_some(tempo),
        position: position.is_finite().then_some(position),
        time_signature: meter.is_valid().then_some(meter),
    };
    engine.hosted = present;
    engine.graph.engine.set_host_transport(present.then_some(host));
    host.position = None;
    engine.ramp =
        (present && tempo.is_finite() && tempo > 0. && increment.is_finite() && increment != 0.).then_some(TempoRamp {
            host,
            base: tempo,
            step: increment,
            frame: 0,
        });
}

#[cfg(test)]
mod tests;
