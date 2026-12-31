//! The patch as it is now: what a save would write, its name in the title, and its
//! recovery copy (autosave.md).

use crate::{App, alerts, files, recovery};
use kudelma_patch::Patch;
use std::time::Instant;

impl App {
    /// Each tile's layout as the file writes it, by flat id.
    pub(crate) fn layout_fn(&self) -> impl Fn(u32) -> kudelma_patch::Layout + '_ {
        let session = &self.session;
        move |id: u32| {
            let shown = session.positions.get(&id);
            let position = match session.unknown_positions.get(&id) {
                // A placeholder nobody moved keeps the position from its
                // file, exactly (unknown-modules.md, rule 1).
                Some((original, initial)) if shown == Some(initial) => *original,
                _ => shown.map(|&(x, y)| (x.round(), y.round())),
            };
            kudelma_patch::Layout {
                position,
                size: session.sizes.get(&id).copied(),
            }
        }
    }

    /// The patch as it would be saved now.
    pub(crate) fn current_patch(&self) -> Patch {
        let session = &self.session;
        // Through the hierarchy, so the sub-patches are written as the file
        // holds them (ADR-0039, invariant 5).
        let mut patch = session
            .hierarchy
            .unflatten(session.controller.graph(), self.layout_fn());
        patch.metadata = session.document.info().clone();
        patch
    }

    /// Writes or deletes the recovery copy when one is due
    /// (`docs/design/autosave.md`). Runs on a timer and after save, open,
    /// and new.
    pub(crate) fn autosave(&mut self, now: Instant) {
        if !self.run_files.autosave_on() {
            return;
        }
        let current = self.current_patch();
        let session = &mut self.session;
        let history = &mut session.edits.history;
        let store = &session.audio.store;
        let reports = self
            .run_files
            .autosave(&mut session.document, now, current, history, store);
        for report in reports {
            self.autosave_report(report);
        }
    }

    /// Tells the player what autosave reported. A failure stays on screen as
    /// a warning until autosave works again: the safety net is gone, but
    /// nothing else is wrong, so it never interrupts playing.
    pub(crate) fn autosave_report(&mut self, report: recovery::Report) {
        match report {
            recovery::Report::Failed(line) => self.alerts.warn_kept(alerts::Cause::Autosave, line),
            recovery::Report::Works => {
                self.alerts.clear(alerts::Cause::Autosave);
                self.alerts.say(recovery::AUTOSAVE_WORKS);
            }
            // After what a Save said at the same moment: that may be a warning.
            recovery::Report::Note(line) => self.alerts.warn_after(&line),
        }
    }

    pub(crate) fn title(&self) -> String {
        files::titled(&self.patch_name(), self.unsaved())
    }
}
