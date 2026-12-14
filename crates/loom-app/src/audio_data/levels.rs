//! Building the levels of the patch's wavetables off the UI thread
//! (`docs/design/wavetables.md`, rules 13 and 14).

use super::{Done, Job};
use crate::App;
use loom_core::{LoomError, TableKey};
use loom_host_desktop::audio_file::LoadError;

impl App {
    /// Starts building the levels of a table that some wavetable slot holds and
    /// does not play yet. The old table plays meanwhile. False when there is
    /// none, or each failed already.
    pub(super) fn start_levels(&mut self) -> bool {
        let waiting = self.session.controller.levels_to_build();
        // A table the patch no longer holds is let go, with its audio.
        let unbuilt = &mut self.session.audio.unbuilt;
        unbuilt.retain(|key| waiting.contains(key));
        let next = waiting.into_iter().find(|key| !unbuilt.contains(key));
        let Some(key) = next else {
            return false;
        };
        let build = key.clone();
        self.start_job(Job::Levels(key), move |stop| {
            build.build(stop).map(Done::Levels).map_err(LoadError::from)
        });
        true
    }

    /// Plays the levels built from `key` in every place that holds that table
    /// now. A build that failed keeps the old table playing, and is not tried
    /// again while the patch holds it.
    ///
    /// # Errors
    ///
    /// When the command queue is full, so the levels wait.
    pub(super) fn levels_arrived(&mut self, key: &TableKey, result: &Result<Done, LoadError>) -> Result<(), LoomError> {
        match result {
            Ok(Done::Levels(levels)) => self.session.controller.set_levels(key, levels),
            Ok(Done::Audio(_)) | Err(_) => {
                self.session.audio.unbuilt.push(key.clone());
                Ok(())
            }
        }
    }
}
