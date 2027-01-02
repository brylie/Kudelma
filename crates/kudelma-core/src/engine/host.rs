//! The host hands the engine the musical time of the next frame.
//! The patch keeps its local settings while the host is in charge.
use super::{Engine, TransportRequest};
use crate::TimeSignature;

/// The transport at a host buffer or a timed change inside one.
/// Missing tempo and meter follow the patch. Without a position the
/// existing anchor continues, including across tempo changes.
#[derive(Clone, Copy, Debug, Default)]
pub struct HostTransport {
    /// Whether musical time advances. Notes still play when stopped.
    pub playing: bool,
    /// Quarter notes per minute.
    pub tempo: Option<f64>,
    /// Quarter notes from the start of the song. A count-in can be negative.
    pub position: Option<f64>,
    /// Meter at the start of this span.
    pub time_signature: Option<TimeSignature>,
}

impl Engine {
    /// Musical time at the next frame, including any host position or
    /// tempo change. Reading it never consumes a jump or reset.
    pub fn transport_info(&self) -> crate::TransportInfo {
        self.transport.info(self.frame)
    }

    /// Follow musical time from the next rendered frame. Pass `None` on
    /// return to the patch clock. A selected MIDI clock owns the transport
    /// until it is deselected. Call only on the audio thread.
    pub fn set_host_transport(&mut self, host: Option<HostTransport>) {
        if self.midi_clock.input.is_some() {
            return;
        }
        let Some(mut host) = host else {
            if self.host_transport.take().is_some() {
                self.restore_run_gate = self.schedule.transport.run_cable;
                self.transport.apply(
                    self.frame,
                    TransportRequest {
                        tempo: Some(self.local_transport.tempo),
                        time_signature: Some(self.local_transport.time_signature),
                        running: Some(self.local_transport.running),
                        ..TransportRequest::default()
                    },
                );
            }
            return;
        };
        host.tempo = host.tempo.filter(|v| v.is_finite() && *v > 0.);
        host.time_signature = host.time_signature.filter(|v| v.is_valid());
        self.transport.apply(
            self.frame,
            TransportRequest {
                tempo: host.tempo.or(Some(self.local_transport.tempo)),
                time_signature: host.time_signature.or(Some(self.local_transport.time_signature)),
                running: Some(host.playing),
                reset: false,
                local_running: None,
            },
        );
        if let Some(beat) = host.position.filter(|v| v.is_finite()) {
            // A rounded fixed-point host position is not a seek. Keep the
            // same anchor when the host and engine agree to half a sample.
            let now = self.transport.info(self.frame);
            let tolerance = 0.5 * now.tempo() / (60. * f64::from(self.config.sample_rate));
            if (beat - now.position()).abs() > tolerance {
                self.transport.locate(self.frame, beat, true);
            }
        }
        self.host_transport = Some(host);
    }

    /// Discard events queued before a host reset and clear sounding voices,
    /// delay memories and held keys. Keeps the graph, controls and clock.
    /// The host calls this between renders on the audio thread.
    pub fn reset_voices(&mut self) {
        self.apply_pending();
        // An ordinary render gives pending releases priority. They can fill
        // the entire scratch buffer, leaving pre-reset strikes queued. Drain
        // only the ingress snapshot, even if a device keeps sending.
        for _ in 0..self.midi_in.slots() {
            if self.midi_in.pop().is_err() {
                break;
            }
            self.midi_position = crate::midi::releases::next_position(self.midi_position);
        }
        // Every input can have one deferred release per channel and note.
        // Consume them through the snapshot so the same key can play again.
        self.midi_releases.drain(
            &mut self.release_cursor,
            self.midi_position,
            usize::from(crate::MAX_MIDI_INPUTS) * 16 * 128,
            |_| {},
        );
        self.midi.clear();
        self.mapped_controls.clear();
        self.panic_reset();
    }
}

impl Engine {
    /// Change a prepared control before rendering the next frame. The host
    /// keeps its own control values. There is no graph edit or command queue.
    pub fn set_host_control(&mut self, control: &crate::HostControl, value: f32) -> bool {
        if !value.is_finite()
            || !std::sync::Arc::ptr_eq(&control.owner, &self.stats)
            || self.stats.schedule_swaps.load(std::sync::atomic::Ordering::Relaxed) != control.schedule
        {
            return false;
        }
        let value = control.spec.clamp(value);
        super::set_base(
            &mut self.slots,
            &mut self.schedule.fills,
            &self.schedule.copies,
            control.slot,
            control.index,
            value,
        );
        // Zero is reserved for changes with no pending controller edit.
        self.edit_applied(
            control.slot,
            control.index,
            value,
            control.edit.map(|cc| (cc, 0)),
            control.scene.map(|cell| (cell, 0)),
        );
        true
    }
}
