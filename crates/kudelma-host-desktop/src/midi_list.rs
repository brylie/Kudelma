//! The list of MIDI inputs, which the app reads four times a second.

use super::{HostError, MidiInputInfo, input_infos, midi_input, port_names};
#[cfg(target_os = "macos")]
use std::sync::Mutex;

/// The MIDI inputs now, with unique names and port identities.
///
/// On macOS one client is kept for this and used every time. The app lists
/// the inputs four times a second, and CoreMIDI keeps each client until the
/// program ends, as the client library does not close it. A kept client sees
/// inputs come and go as a new one does. Elsewhere a client closes when it is
/// dropped, so each call opens its own.
pub fn midi_inputs() -> Result<Vec<MidiInputInfo>, HostError> {
    #[cfg(target_os = "macos")]
    {
        static KEPT: Mutex<Option<midir::MidiInput>> = Mutex::new(None);
        let mut kept = KEPT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if kept.is_none() {
            *kept = Some(midi_input()?);
        }
        Ok(kept.as_ref().map(listed).unwrap_or_default())
    }
    #[cfg(not(target_os = "macos"))]
    midi_input().map(|client| listed(&client))
}

/// The MIDI inputs as `client` sees them.
fn listed(client: &midir::MidiInput) -> Vec<MidiInputInfo> {
    let ports = client.ports();
    input_infos(port_names(client, &ports), ports.iter().map(|p| p.id()).collect())
}
