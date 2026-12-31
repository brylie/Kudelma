//! What the status line says of a commit: its feedback loops, a second Scale and
//! Tuning module, and knobs with no live value.

use crate::{App, modulation};

impl App {
    /// What every commit says of the patch's feedback loops.
    pub(crate) fn loops_text(&self) -> String {
        let report = self.session.controller.last_report();
        let inserted = report.inserted_delays().count();
        // A loop through the follow edge has no cable on the canvas between
        // the Scale and Tuning module and its follower (scale-and-tuning.md).
        let through_scale = report.loops.iter().filter(|group| group.through_follow).count();
        match report.loops.len() {
            0 => "no feedback loops".to_string(),
            n => format!(
                "{n} feedback {}, {inserted} automatic 1-sample {} (dashed){}",
                if n == 1 { "loop" } else { "loops" },
                if inserted == 1 { "delay" } else { "delays" },
                if through_scale == 0 {
                    String::new()
                } else {
                    format!(
                        ", {through_scale} {} through the patch scale",
                        if through_scale == 1 { "loop" } else { "loops" }
                    )
                },
            ),
        }
    }

    /// The status bar's warning when the patch has more than one Scale and
    /// Tuning module. It names the one that is used, the lowest ID, by its
    /// tile's caption, since a player cannot see module IDs
    /// (scale-and-tuning.md).
    pub(crate) fn unused_scales_text(&self) -> Option<String> {
        let unused = self.session.controller.last_report().unused_scales.len();
        if unused == 0 {
            return None;
        }
        let graph = self.session.controller.graph();
        let used = graph.scale_module()?;
        let names = modulation::Names::new(graph, &self.session.hierarchy);
        Some(format!(
            "This patch has {} Scale and Tuning modules. Only {} is used.",
            unused + 1,
            names.module(used)
        ))
    }

    pub(crate) fn report(&mut self) {
        let loops = self.loops_text();
        self.alerts.say(loops);
        if let Some(warning) = self.unused_scales_text() {
            self.alerts.append_warning(&format!("; {warning}"));
        }
        let report = self.session.controller.last_report();
        // Warn only on entry into the overflow state, including after a
        // patch has returned below the table limit.
        if self.alerts.live_values_full(report.without_live_value > 0) {
            self.alerts.append_warning(&format!(
                "; {} modulated {} show no live value (table full)",
                report.without_live_value,
                if report.without_live_value == 1 {
                    "knob"
                } else {
                    "knobs"
                }
            ));
        }
    }
}
