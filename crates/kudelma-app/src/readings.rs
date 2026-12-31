//! News no player asked for: the timers' checks, and readings from the engine, the
//! audio device, and MIDI.

use crate::{App, Message, alerts, audio_watch, live};
use kudelma_core::ProbeId;
use std::time::Instant;

impl App {
    /// Shows a reading, or does what a timer is due for.
    pub(crate) fn reading_message(&mut self, message: Message) {
        match message {
            Message::LiveFrame => {
                self.update_live_values(self.clock.now());
                if !self.rig.input.feedback_warned() && self.rig.input.port().is_some() {
                    self.sync_audio_input();
                }
            }
            Message::Autosave => self.autosave(Instant::now()),
            Message::Tick => {
                self.session.controller.collect_garbage();
                self.update_dropouts(Instant::now());
                // A swap's crossfade is finished once every fade reports
                // done (sub-patches.md, How a swap crossfades).
                self.finish_due_fades();
            }
            Message::ReadingDone => {
                let now = self.clock.now();
                self.alerts.expire_reading(now);
            }
            Message::AudioPoll => self.poll_audio(),
            Message::MidiPoll => self.poll_midi(),
            Message::InputAudio(event) => {
                self.alerts
                    .set_input_drift(event.show.then_some((event.underruns, event.overruns)));
                if event.failed || event.ready {
                    self.sync_audio_input();
                }
            }
            Message::Audio(event) => self.audio_event(event),
            Message::Meters(levels) => self.meters_arrived(levels),
            Message::Telemetry(update) => self.take_telemetry(update),
            Message::Lights(readings) => self.lights_arrived(readings),
            Message::ChoiceWords => self.say_live_choices(),
            Message::MidiGhosts => {
                if self.refresh_ghosts() {
                    self.refresh_values();
                }
            }
            Message::Midi => {
                self.midi_arrived();
                self.sync_audio_input();
            }
            other => debug_assert!(false, "not a reading: {other:?}"),
        }
    }

    /// What the audio watcher saw: new counts to show, or a stall.
    fn audio_event(&mut self, event: audio_watch::Event) {
        match event {
            audio_watch::Event::Stats {
                dropouts,
                at,
                peak,
                max,
                silenced,
                clipped,
            } => {
                self.session.engine.stream.set_load(peak, max);
                self.alerts.note_dropouts(dropouts, at);
                self.alerts.set_output_warnings(silenced, clipped);
            }
            audio_watch::Event::Stalled { callbacks, advanced } => {
                // Time the stall from when the watcher last saw a callback,
                // as a poll on this thread would have.
                self.session.engine.stream.watcher_saw(callbacks, advanced);
                self.poll_audio();
            }
        }
    }

    /// New levels for meter probes.
    pub(crate) fn meters_arrived(&mut self, levels: Vec<(ProbeId, live::Level)>) {
        // A reading may arrive after its probe was removed.
        let live: std::collections::HashSet<ProbeId> = self.session.engine.live.probes().collect();
        self.session
            .meter_levels
            .extend(levels.into_iter().filter(|(probe, _)| live.contains(probe)));
        self.refresh_values();
    }

    /// Takes the latest dropout count for the stats bar warning. Runs on
    /// every tick and, in Measure mode, on every frame.
    pub(crate) fn update_dropouts(&mut self, now: Instant) {
        if let Some(stats) = self.session.engine.stream.stats() {
            let s = stats.snapshot();
            self.alerts.note_dropouts(s.overruns + s.stream_errors, now);
        }
        // A recording that stopped early (a full disk) is reported once.
        if let Some(error) = self
            .rig
            .output
            .recorder
            .as_ref()
            .and_then(kudelma_host_desktop::Recorder::error)
            && self.alerts.recording_stopped()
        {
            self.alerts
                .error(alerts::Cause::Other, format!("The recording stopped: {error}"));
            eprintln!("kudelma-app: {}", self.alerts.status());
        }
    }
}
