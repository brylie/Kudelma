//! Whether the transport runs: the Transport module's Run toggle, Space, and a
//! cable or MIDI clock that decides instead (clock.md).

use crate::App;
use kudelma_core::{Controller, InputRef, ModuleId, display, param};
use kudelma_modules::transport;

/// The Transport's tempo parameter.
pub(crate) const TRANSPORT_TEMPO: kudelma_core::ParamKey = param!(transport::TRANSPORT, "tempo");

/// The Transport's run parameter.
pub(crate) const TRANSPORT_RUN: kudelma_core::ParamKey = param!(transport::TRANSPORT, "run");

/// The Transport parameters that MIDI clock owns while the patch follows
/// it: the tempo, run, and reset (clock.md).
pub(crate) const MIDI_CLOCK_OWNS: [kudelma_core::ParamKey; 3] =
    [TRANSPORT_TEMPO, TRANSPORT_RUN, param!(transport::TRANSPORT, "reset")];

/// The Transport module and the index of its `run` parameter, if the patch
/// has one.
pub(crate) fn transport_run(controller: &Controller) -> Option<(ModuleId, usize)> {
    let id = controller.transport_module()?;
    let index = controller.param(id, TRANSPORT_RUN).ok()?;
    Some((id, index))
}

/// True when a cable drives the Transport's `run` input.
pub(crate) fn run_is_driven(controller: &Controller) -> bool {
    controller.transport_module().is_some_and(|module| {
        controller
            .graph()
            .cables()
            .any(|(_, to)| to == InputRef { module, port: 0 })
    })
}

/// Whether the engine's transport runs, as the Transport module last said
/// (its `running` display value). `None` without a Transport.
pub(crate) fn transport_running(controller: &Controller) -> Option<bool> {
    let id = controller.transport_module()?;
    let index = controller
        .display_slot(id, display!(transport::TRANSPORT, "running"))
        .ok()?;
    Some(controller.display(id, index)? >= 0.5)
}

impl App {
    /// Space: flips the Transport's Run toggle, as a click on it does
    /// (clock.md, Controls live on the Transport module). While a cable
    /// drives `run`, the input decides, so Space changes nothing. Without a
    /// Transport, it starts or stops the engine's transport directly.
    pub(crate) fn toggle_run(&mut self) {
        if self.rig.midi.following_clock.is_some() {
            return;
        }
        let Some((transport, index)) = transport_run(&self.session.controller) else {
            let running = !self.session.controller.transport().running;
            if let Err(e) = self.session.controller.set_running(running) {
                self.alerts.warn(e.to_string());
            }
            return;
        };
        if run_is_driven(&self.session.controller) {
            self.alerts
                .warn("Run follows the cable on the Transport's run input".to_string());
            return;
        }
        let on = self
            .session
            .controller
            .graph()
            .node(transport)
            .is_some_and(|n| n.params[index] >= 0.5);
        self.set_param(transport.0, index, if on { 0.0 } else { 1.0 });
    }

    /// Before a commit: when the cable on the Transport's `run` input is
    /// gone, the transport stays as the input left it, and the Run toggle
    /// takes that state, so it shows the truth and works again.
    pub(crate) fn keep_run_state(&mut self) {
        let driven = run_is_driven(&self.session.controller);
        if self.rig.midi.following_clock.is_none()
            && self.session.run_driven
            && !driven
            && let Some((transport, index)) = transport_run(&self.session.controller)
            && let Some(running) = transport_running(&self.session.controller)
        {
            let value = if running { 1.0 } else { 0.0 };
            if self
                .session
                .controller
                .graph()
                .node(transport)
                .is_some_and(|n| n.params[index] != value)
            {
                self.set_param(transport.0, index, value);
            }
        }
        self.session.run_driven = driven;
    }
}
