//! The probes follow the displays on screen, and the levels they read go to the
//! meters.

use crate::{App, lights, scene, surface, wave_capture};
use kudelma_core::{ModuleId, OutputRef, ProbeId};
use std::collections::BTreeSet;

impl App {
    /// Every tile that can own a display: the modules, then the sub-patches.
    pub(crate) fn display_tiles(&self) -> Vec<u32> {
        let modules = self.session.controller.graph().nodes().map(|(id, _)| id.0);
        let instances = surface::instances(&self.session.hierarchy);
        modules.chain(instances.into_iter().map(|id| id.0)).collect()
    }

    /// The tiles that own the displays on screen: each tile a view
    /// reports, with a slot's current part for the slot (`part_tile`). It is
    /// worked out where it is used, because a swap changes a slot's part and
    /// the canvas, whose tiles stay the same, reports nothing.
    pub(crate) fn visible_owners(&self) -> Vec<u32> {
        let hierarchy = &self.session.hierarchy;
        let tiles = self.session.seen.displays();
        tiles.iter().map(|&tile| surface::part_tile(hierarchy, tile)).collect()
    }

    /// Puts each metering fader's level, after its gain, in its slot
    /// (module-faces.md, Levels). A strip that is not heard shows a dark
    /// slot, and one with no cable shows none.
    pub(crate) fn fill_slot_meters(&mut self) {
        let tiles = self.visible_owners();
        // A tile with a solo on says which, so a reader knows why the
        // others went quiet.
        for &tile in &tiles {
            let Some(node) = self.session.controller.graph().node(kudelma_core::ModuleId(tile)) else {
                continue;
            };
            if let Some(soloed) = kudelma_modules::mix::strip_map(node.descriptor).map(|map| map.soloed(&node.params)) {
                let line = scene::soloed_line(&soloed);
                self.session.values.set_spoken(tile, line);
            }
        }
        let mut strips = Vec::new();
        for slot in scene::slot_sources(&self.session.controller, &tiles) {
            strips.push((slot.widget, slot.source.is_none()));
            let level = slot
                .source
                .and_then(|output| self.session.engine.live.probe(output))
                .and_then(|probe| self.session.meter_levels.get(&probe))
                .copied()
                .unwrap_or_default();
            // A stereo source shows its louder side.
            let (rms, peak) = level.right.map_or((level.rms, level.peak), |(rms, peak)| {
                (level.rms.max(rms), level.peak.max(peak))
            });
            let Some(spec) = slot.level else {
                continue;
            };
            let (rms, _, db) = scene::slot_place(rms, slot.gain, spec);
            let (peak, over, _) = scene::slot_place(peak, slot.gain, spec);
            let meter = kudelma_canvas::SlotMeter {
                rms,
                peak,
                db,
                over,
                patched: slot.source.is_some(),
                heard: slot.heard,
            };
            let (tile, widget) = slot.widget;
            if let Some(value) = self.session.values.get(tile, widget)
                && value.slot_meter != Some(meter)
            {
                let next = kudelma_canvas::WidgetValue {
                    slot_meter: Some(meter),
                    ..value.clone()
                };
                self.session.values.set_live(tile, widget, next);
            }
        }
        // An unpatched strip keeps its controls, quietly: every control in
        // its column is under the veil (module-faces.md, The Levels face).
        for ((tile, widget), quiet) in strips {
            for index in scene::strip_column(&self.session.controller, tile, widget) {
                if let Some(value) = self.session.values.get(tile, index)
                    && value.quiet != quiet
                {
                    let next = kudelma_canvas::WidgetValue { quiet, ..value.clone() };
                    self.session.values.set(tile, index, next);
                }
            }
        }
    }

    /// The outputs of the meters and level histories on screen: each needs a
    /// meter probe.
    pub(crate) fn metered_outputs(&self) -> BTreeSet<OutputRef> {
        scene::meter_targets(
            &self.session.controller,
            &self.session.hierarchy,
            &self.visible_owners(),
        )
        .into_iter()
        .filter_map(|(_, target)| target.output())
        .chain(
            scene::history_outputs(&self.session.controller, &self.visible_owners())
                .into_iter()
                .map(|history| history.output),
        )
        .chain(scene::line_outputs(&self.session.controller, &self.visible_owners()))
        .chain(
            scene::slot_sources(&self.session.controller, &self.visible_owners())
                .into_iter()
                .filter_map(|slot| slot.source),
        )
        .chain(self.crossing_sources())
        .collect()
    }

    /// Brings the meter and scope probes in line with the graph and the
    /// displays on screen, and tells the telemetry thread what to read.
    /// Call it before a commit.
    pub(crate) fn sync_live(&mut self) {
        self.follow_moved_displays();
        self.darken_new_triggers();
        let wanted = self.metered_outputs();
        self.session.engine.live.sync(&mut self.session.controller, &wanted);
        self.sync_voice_watch();
        let others = self.wanted_other_probes();
        self.session
            .engine
            .live
            .sync_others(&mut self.session.controller, &others);
        let scopes = self.scoped_outputs();
        self.session
            .engine
            .live
            .sync_scopes(&mut self.session.controller, &scopes);
        let waves = wave_capture::wave_sources(&self.session.controller, &self.visible_owners());
        self.keep_wave_captures(&waves);
        let pairs: Vec<_> = scene::xy_outputs(&self.session.controller, &self.visible_owners())
            .into_iter()
            .map(|scope| scope.source)
            .chain(waves.iter().map(|wave| wave.source))
            .collect();
        self.session
            .engine
            .live
            .sync_pairs(&mut self.session.controller, &pairs);
        self.publish_watch();
    }

    /// Keeps what the displays hold with the displays. A clip light, a light,
    /// a trace, and a trigger move with their widget, and go with their module.
    fn follow_moved_displays(&mut self) {
        let graph = self.session.controller.graph();
        // A surface's widgets move as items come and go, so a clip light
        // follows its meter before the ones that are gone are forgotten, each
        // reading its light, and each trace its scope.
        let displays = surface::surface_displays(graph, &self.session.hierarchy);
        if let Some(moved) = self.session.clip_holds.follow(displays) {
            self.session.traces.follow(&moved);
            let moved = |(tile, widget, read): lights::Light| {
                let (tile, widget) = moved((tile, widget))?;
                Some((tile, widget, read))
            };
            self.session.lights = std::mem::take(&mut self.session.lights)
                .into_iter()
                .filter_map(|(light, value)| Some((moved(light)?, value)))
                .collect();
            self.session.shown_triggers = std::mem::take(&mut self.session.shown_triggers)
                .into_iter()
                .filter_map(moved)
                .collect();
        }
        self.session
            .clip_holds
            .retain(|module| graph.node(ModuleId(module)).is_some());
        let hierarchy = &self.session.hierarchy;
        self.session
            .values
            .retain(|tile| hierarchy.is_live(graph, ModuleId(tile)));
    }

    /// The probes on screen that read no output.
    fn wanted_other_probes(&self) -> BTreeSet<kudelma_core::ProbeTarget> {
        // What no output carries: an audio output module's level, while its
        // meter is on screen, and the transport's phases.
        let mut others: BTreeSet<_> = scene::meter_targets(
            &self.session.controller,
            &self.session.hierarchy,
            &self.visible_owners(),
        )
        .into_iter()
        .map(|(_, target)| target)
        .filter(|target| target.output().is_none())
        .collect();
        if scene::rings_read_the_bar(&self.session.controller, &self.visible_owners()) {
            others.insert(kudelma_core::ProbeTarget::BarPhase);
        }
        // The beat phase steps the rings the transport drives, only while
        // motion is reduced (module-faces.md, Reduced motion).
        if self.motion_reduced() && self.a_driven_ring_is_shown() {
            others.insert(kudelma_core::ProbeTarget::BeatPhase);
        }
        others
    }

    /// The outputs of the scopes, spectra, and time traces on screen: each
    /// needs a scope probe.
    fn scoped_outputs(&self) -> BTreeSet<OutputRef> {
        scene::scope_outputs(
            &self.session.controller,
            &self.session.hierarchy,
            &self.visible_owners(),
        )
        .into_iter()
        .map(|scope| scope.output)
        .chain(
            scene::spectrum_outputs(&self.session.controller, &self.visible_owners())
                .into_iter()
                .map(|spectrum| spectrum.output),
        )
        .chain(self.time_trace_outputs())
        .collect()
    }

    /// Watches the voice values of each module whose contour face is on
    /// screen, and stops watching the rest, so the engine's cost follows
    /// what is shown (telemetry.md, Voice values, rule 2). Like a probe, a
    /// change lands at the next commit.
    fn sync_voice_watch(&mut self) {
        let graph = self.session.controller.graph();
        let wanted: BTreeSet<ModuleId> = self
            .visible_owners()
            .into_iter()
            .map(ModuleId)
            .filter(|&id| {
                graph.node(id).is_some_and(|node| {
                    let d = node.descriptor;
                    d.panel
                        .widgets
                        .iter()
                        .filter_map(|w| w.face_spec())
                        .any(|face| crate::faces::contour::voice_reads(face, d).is_some())
                })
            })
            .collect();
        let watched: BTreeSet<ModuleId> = self.session.controller.watched_voices().collect();
        for &id in watched.difference(&wanted) {
            let _ = self.session.controller.watch_voices(id, false);
        }
        for &id in wanted.difference(&watched) {
            let _ = self.session.controller.watch_voices(id, true);
        }
    }

    /// Adds probes for meters that came on screen and removes those that
    /// left. Only probes change, so the scene is not rebuilt.
    pub(crate) fn sync_probes(&mut self) {
        self.sync_live();
        // Probe IDs are never reused, so a level of a removed probe is dead.
        let live: std::collections::HashSet<ProbeId> = self.session.engine.live.probes().collect();
        self.session.meter_levels.retain(|probe, _| live.contains(probe));
        self.commit_maintenance();
    }
}
