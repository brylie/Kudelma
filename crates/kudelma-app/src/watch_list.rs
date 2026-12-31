//! What the telemetry thread reads for the displays on screen: each probe, with how
//! its display is set and how large it is drawn (telemetry.md).

use crate::{App, canvas, monitor, scene, surface, wave_capture};
use kudelma_core::ProbeId;
use std::collections::{BTreeSet, HashMap};

impl App {
    /// Tells the telemetry thread which meters and scopes are drawn, how
    /// each scope triggers, and the size it is drawn at. Runs after probes
    /// or scope parameters change, after a camera change, a new window
    /// scale, and a scene change such as a tile resize (through
    /// `refresh_values`). An equal list wakes nothing.
    pub(crate) fn publish_watch(&mut self) {
        let meters = self
            .metered_outputs()
            .into_iter()
            .filter_map(|output| self.session.engine.live.probe(output))
            .chain(self.session.engine.live.other_probes())
            .collect();
        let rate = self.session.engine.monitor.sample_rate();
        let scopes = self.scope_wants(rate);
        let histories = self.history_wants();
        let spectra = self.spectrum_wants();
        let xy = self.xy_wants(rate);
        let waves = wave_capture::wave_sources(&self.session.controller, &self.visible_owners())
            .into_iter()
            .filter_map(|wave| self.session.engine.live.xy_probe(wave.source))
            .collect();
        let activity = self.session.engine.live.activity_probes().collect();
        self.session
            .carrying
            .retain(|output| self.session.engine.live.probe(*output).is_some());
        let lasts = scene::line_outputs(&self.session.controller, &self.visible_owners())
            .into_iter()
            .filter_map(|output| self.session.engine.live.probe(output))
            .chain(self.session.engine.live.other_probes())
            .collect();
        let list = monitor::WatchList {
            meters,
            lasts,
            activity,
            scopes,
            histories,
            spectra,
            xy,
            waves,
            time_traces: self.time_trace_wants(),
            images: self.image_wants(),
            peak_resets: self.peak_resets(),
            full_traces: self.session.seen.full_traces(),
            reduced_motion: self.motion_reduced(),
        };
        // An equal list changes nothing, so the thread is not woken.
        self.session.engine.monitor.watch(list);
        // A display that left the screen, or lost its probe, keeps no trace.
        let shown = self.shown_traces();
        let hierarchy = &self.session.hierarchy;
        self.session
            .traces
            .retain(|tile, widget| shown.contains(&(surface::part_tile(hierarchy, tile), widget)));
    }

    /// Each scope's window and trigger, by its probe. `rate` is the engine's.
    fn scope_wants(&self, rate: f32) -> HashMap<ProbeId, monitor::ScopeWant> {
        let mut scopes = HashMap::<ProbeId, monitor::ScopeWant>::new();
        for scope in scene::scope_outputs(
            &self.session.controller,
            &self.session.hierarchy,
            &self.visible_owners(),
        ) {
            let Some(probe) = self.session.engine.live.scope_probe(scope.output) else {
                continue;
            };
            let drawn = self.scope_drawn_size(scope.widget);
            scopes
                .entry(probe)
                // Two scopes on one probe share a want: each side the
                // larger, so neither lags by more than half a pixel.
                .and_modify(|want| want.drawn = want.drawn.zip(drawn).map(|(a, b)| a.max(b)))
                .or_insert(monitor::ScopeWant {
                    window: (scope.window * rate).round().max(1.0) as usize,
                    trigger: scope.trigger,
                    slope: scope.slope,
                    drawn,
                });
        }
        scopes
    }

    /// Each level history's window, by its probe.
    fn history_wants(&self) -> HashMap<ProbeId, monitor::TraceWant<f32>> {
        self.trace_wants(
            scene::history_outputs(&self.session.controller, &self.visible_owners())
                .into_iter()
                .filter_map(|history| {
                    Some((
                        self.session.engine.live.probe(history.output)?,
                        history.widget,
                        history.window,
                    ))
                }),
        )
    }

    /// Each spectrum's settings, by its probe.
    fn spectrum_wants(&self) -> HashMap<ProbeId, monitor::TraceWant<monitor::SpectrumWant>> {
        self.trace_wants(
            scene::spectrum_outputs(&self.session.controller, &self.visible_owners())
                .into_iter()
                .filter_map(|spectrum| {
                    let settings = monitor::SpectrumWant {
                        tilt: spectrum.tilt,
                        hold: spectrum.hold,
                    };
                    Some((
                        self.session.engine.live.scope_probe(spectrum.output)?,
                        spectrum.widget,
                        settings,
                    ))
                }),
        )
    }

    /// Each X/Y scope's settings, by its probe. `rate` is the engine's.
    fn xy_wants(&self, rate: f32) -> HashMap<ProbeId, monitor::TraceWant<monitor::XyWant>> {
        self.trace_wants(
            scene::xy_outputs(&self.session.controller, &self.visible_owners())
                .into_iter()
                .filter_map(|scope| {
                    let settings = monitor::XyWant {
                        frames: (scope.time * rate).round().max(1.0) as usize,
                        range: scope.range,
                        centre: scope.centre,
                        dots: scope.dots,
                        rotate: scope.rotate,
                        path: scope.path,
                        arms: scope.arms,
                        points: scope.points,
                    };
                    Some((self.session.engine.live.xy_probe(scope.source)?, scope.widget, settings))
                }),
        )
    }

    /// The displays on screen that have a probe, so that keep their trace.
    fn shown_traces(&self) -> BTreeSet<(u32, usize)> {
        scene::scope_outputs(
            &self.session.controller,
            &self.session.hierarchy,
            &self.visible_owners(),
        )
        .into_iter()
        .filter(|scope| self.session.engine.live.scope_probe(scope.output).is_some())
        .map(|scope| scope.widget)
        .chain(
            scene::history_outputs(&self.session.controller, &self.visible_owners())
                .into_iter()
                .filter(|history| self.session.engine.live.probe(history.output).is_some())
                .map(|history| history.widget),
        )
        .chain(
            scene::spectrum_outputs(&self.session.controller, &self.visible_owners())
                .into_iter()
                .filter(|spectrum| self.session.engine.live.scope_probe(spectrum.output).is_some())
                .map(|spectrum| spectrum.widget),
        )
        .chain(
            scene::xy_outputs(&self.session.controller, &self.visible_owners())
                .into_iter()
                .filter(|scope| self.session.engine.live.xy_probe(scope.source).is_some())
                .map(|scope| scope.widget),
        )
        .chain(self.time_trace_widgets())
        .collect()
    }

    /// A scope widget's size as drawn, in physical pixels: its bounds on the
    /// tile, times the camera's zoom, times the window's scale
    /// (`docs/design/panels.md`, Drawing the scope trace, The drawn size).
    /// `None` before the canvas has reported a camera for this level, or for
    /// a widget not drawn.
    fn scope_drawn_size(&self, (module, widget): (u32, usize)) -> Option<monitor::DrawnSize> {
        let (tile, zoom) = self.drawn_tile(module)?;
        let bounds = tile.widget_bounds(widget)?;
        let scale = zoom * self.window_scale;
        Some(monitor::DrawnSize::new(bounds.width * scale, bounds.height * scale))
    }

    /// The tile that draws the displays `module` owns, with the zoom its
    /// view draws it at. `None` before the canvas has reported a camera for
    /// this level, or for a tile that no view shows.
    pub(crate) fn drawn_tile(&self, module: u32) -> Option<(&kudelma_canvas::ModuleView, f32)> {
        let tile = surface::drawn_tile(&self.session.hierarchy, module);
        let canvas = self.session.cameras.get(&self.session.level)?.zoom;
        let zoom = match self.view_of_tile(tile) {
            canvas::View::Canvas => canvas,
            canvas::View::Pane => self.pane_zoom(),
            canvas::View::Larger => self.session.larger.zoom,
        };
        Some((self.shown_tile(tile)?, zoom))
    }

    /// Builds wants for displays whose wake rule uses the data area inside
    /// the frame. A shared probe uses the largest size on each axis.
    fn trace_wants<T>(
        &self,
        displays: impl Iterator<Item = (ProbeId, (u32, usize), T)>,
    ) -> HashMap<ProbeId, monitor::TraceWant<T>> {
        let mut wants = HashMap::<_, monitor::TraceWant<T>>::new();
        for (probe, (module, index), settings) in displays {
            let drawn = self.trace_area_size((module, index));
            let drawn = wants.get(&probe).map_or(drawn, |previous| {
                previous.drawn.zip(drawn).map(|(previous, drawn)| previous.max(drawn))
            });
            wants.insert(probe, monitor::TraceWant { settings, drawn });
        }
        wants
    }
}
