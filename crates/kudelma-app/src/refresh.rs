//! Rebuilding what the canvas shows after a change: the scene, and each control's,
//! light's, and meter's value.

use crate::faces::FaceReadings;
use crate::{App, layout, lights, scene};
use kudelma_core::ModuleId;

impl App {
    /// Follows a change of the resolved motion, from the system or from
    /// Preferences, or the first update with a system already set to
    /// reduce: it reaches the faces, the beat phase's probe, and both
    /// watcher threads at once. Each update calls it first, and a choice in
    /// Preferences calls it at once, so the beat probe needs no other
    /// message to arrive.
    pub(crate) fn follow_motion(&mut self) {
        let reduced = self.motion_reduced();
        if self.motion_seen != Some(reduced) {
            self.motion_seen = Some(reduced);
            // Reduced motion draws snapshots through the traces, so the
            // faces' newest pictures go.
            if reduced {
                self.session.face_traces = kudelma_canvas::ScopeTraces::new();
            }
            // The beat phase's probe exists only while motion is reduced and
            // a ring the transport drives is shown: sync it only when that
            // changes, so a commit comes only with a new probe.
            let wanted = reduced && self.a_driven_ring_is_shown();
            let has = self
                .session
                .engine
                .live
                .other_probe(kudelma_core::ProbeTarget::BeatPhase)
                .is_some();
            if wanted != has {
                self.sync_probes();
            }
            self.refresh_values();
        }
    }

    /// Rebuilds the scene after the graph changed.
    pub(crate) fn refresh(&mut self) {
        self.refresh_scene();
        self.refresh_patch_map();
    }

    /// Rebuilds the scene and live values without rebuilding the navigation structure.
    pub(crate) fn refresh_scene(&mut self) {
        // A module added straight to the controller is a top-level module
        // the hierarchy must know (ADR-0039, invariant 1).
        self.session.hierarchy.adopt(self.session.controller.graph());
        self.session.hierarchy.refresh_surfaces(self.session.controller.graph());
        layout::auto_layout_levels(
            &self.session.controller,
            &self.session.hierarchy,
            &self.session.sizes,
            &mut self.session.positions,
        );
        self.session.scene = scene::build_with_clock(
            &self.session.controller,
            &self.session.hierarchy,
            &self.session.level,
            &self.session.positions,
            &self.session.sizes,
            self.rig.midi.following_clock.as_deref(),
        );
        self.session.mode_key = scene::mode_key(&self.session.controller);
        self.refresh_far();
        self.refresh_pane();
        self.release_lost_holds();
        self.refresh_values();
        self.refresh_learn();
        self.refresh_picking();
        self.session.matrix.reconcile(self.session.controller.graph());
    }

    /// Rebuilds the control, light, and meter values. Only changed values
    /// change what the canvas uploads.
    pub(crate) fn refresh_values(&mut self) {
        self.swap_icons();
        self.follow_mode_change();
        let shown = self.shown_levels();
        let dragging = self.session.gestures.depth_target();
        // The faces' ranges show only while motion is reduced; full motion
        // forgets them, so turning it on again starts a fresh second.
        let reduced = self.motion_reduced();
        if !reduced {
            self.session.face_ranges.clear();
            self.session.band_rings.clear();
            self.session.note_steps.clear();
            self.session.ring_steps = crate::faces::phase_ring::RingSteps::default();
        }
        self.drop_stale_count_resets();
        let readings = self.stepped_readings(reduced);
        // A refresh may be the first call past a boundary, and it draws
        // every dot, so it takes the step for all of them.
        let mut source =
            self.session
                .held_positions
                .source(&self.session.controller, reduced, self.generation, self.clock.now());
        scene::update_panel_values_dragging(
            &mut self.session.values,
            &self.session.controller,
            &self.session.hierarchy,
            &shown,
            &scene::text_values(&self.session.lights),
            &self.session.clip_holds,
            dragging,
            reduced.then_some(&self.session.face_ranges),
            &readings,
            &mut source,
        );
        scene::set_ghosts(
            &mut self.session.values,
            &self.session.controller,
            &self.session.hierarchy,
            self.session.learn.ghosts().shown(),
        );
        self.fill_widgets();
        // A scope's window or trigger may have changed.
        self.publish_watch();
    }

    /// Rebuilds the scene when a mode changed, since that shows or hides
    /// controls.
    fn follow_mode_change(&mut self) {
        // A mode change shows or hides controls, which changes the panel
        // (ADR-0030). Rare: a mode click, never a knob turn.
        let mode_key = scene::mode_key(&self.session.controller);
        if mode_key != self.session.mode_key {
            self.session.scene = scene::build_with_clock(
                &self.session.controller,
                &self.session.hierarchy,
                &self.session.level,
                &self.session.positions,
                &self.session.sizes,
                self.rig.midi.following_clock.as_deref(),
            );
            self.session.mode_key = mode_key;
            // The other end of a cable names the port as its tile does.
            self.refresh_patch_map();
            self.refresh_pane();
            self.refresh_picking();
        }
    }

    /// The level each light and meter on screen shows.
    fn shown_levels(&self) -> scene::ShownValues {
        let mut shown: scene::ShownValues = self
            .session
            .lights
            .iter()
            // A step grid's readings are its lanes' playing steps, and a
            // curve's its live position, which the overlay draws
            // (`data_widgets::fill_playing`, `fill_positions`). A light is
            // keyed by its owner, so the owner's panel says what it is.
            .filter(|((module, widget, read), _)| {
                let grid = self
                    .session
                    .controller
                    .graph()
                    .node(ModuleId(*module))
                    .and_then(|node| node.descriptor.panel.widgets.get(*widget))
                    .is_some_and(|w| !w.reads_display());
                *read == 0 && *widget != lights::TEXTS && !grid
            })
            .map(|(&(module, widget, _), &level)| ((module, widget), (level, 0.0, None)))
            .collect();
        let tiles = self.display_tiles();
        for (widget, target) in scene::meter_targets(&self.session.controller, &self.session.hierarchy, &tiles) {
            let level = self
                .session
                .engine
                .live
                .meter_probe(target)
                .and_then(|probe| self.session.meter_levels.get(&probe))
                .copied()
                .unwrap_or_default();
            shown.insert(widget, (level.rms, level.peak, level.right));
        }
        shown
    }

    /// What the faces read now. The time-stepped ones take their step: at each
    /// change with full motion, and at most every 250 ms with `reduced`.
    fn stepped_readings(&mut self, reduced: bool) -> FaceReadings {
        let mut readings = self.face_readings();
        readings.fired_runners = self.note_runner_fires(&readings.reads, reduced, self.clock.now());
        readings.slices = self.step_slices(self.clock.now());
        readings.stems = self.step_stems(self.clock.now());
        readings.lanes = self.step_lanes(self.clock.now());
        readings.phrases = self.step_phrases(self.clock.now());
        // The taps faces take an edit of the tempo at once and a ramp at
        // most every 100 ms, or 250 ms with motion reduced.
        let every = if reduced {
            crate::motion::STEP
        } else {
            crate::faces::FaceTempo::EVERY
        };
        let tempos = (
            scene::edited_tempo(&self.session.controller),
            scene::tempo_now(&self.session.controller),
        );
        readings.tempo = Some(self.session.face_tempo.step(tempos, self.clock.now(), every));
        readings.ramped_from = self.session.face_tempo.ramped_from();
        // With reduced motion a number line's dots step every 250 ms: the
        // samples are taken at the boundaries and held between. The counts
        // stay current, so a reset shows at once.
        if reduced {
            let now = self.clock.now();
            let boundary = self.session.line_step.open(now, crate::motion::STEP);
            // The rings step from the readings as they are now.
            readings.held_rings = self.step_rings(&readings, boundary, now);
            readings.held_notes = self.step_notes();
            if boundary {
                self.session.line_lasts = readings.lasts.clone();
            }
            readings.lasts = self.session.line_lasts.clone();
        }
        readings
    }

    /// Fills in what the values take from other parts: the slots' meters, the
    /// lists, the data widgets with their playing steps, and measured texts.
    fn fill_widgets(&mut self) {
        self.fill_slot_meters();
        self.fill_crossing_meters();
        self.fill_keys();
        self.fill_letters();
        self.show_edited_lengths();
        self.fill_scene_lists();
        self.session.data_widgets.refresh(
            &self.session.controller,
            &self.session.hierarchy,
            self.session.grid.newest_any(),
            &self.session.lights,
        );
        self.refresh_sounding();
        self.refresh_live_curves();
        self.follow_larger_list();
        self.session.data_widgets.fill_pickers(
            &mut self.session.values,
            &self.session.controller,
            &self.session.hierarchy,
        );
        crate::data_widgets::fill_playing(
            &mut self.session.values,
            &self.session.controller,
            &self.session.hierarchy,
            &self.session.lights,
        );
        crate::data_widgets::fill_positions(
            &mut self.session.values,
            &self.session.controller,
            &self.session.hierarchy,
            &self.session.lights,
        );
        self.fill_chord_lists();
        self.refresh_measured_texts();
    }
}
