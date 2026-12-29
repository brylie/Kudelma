//! The tempo and the time signature that the patch plays, for the words and the
//! faces that read them.

use kudelma_core::Controller;

/// The tempo the transport plays, in quarter notes per minute: the MIDI
/// clock's while the patch follows one and it has a tempo, else the
/// patch's own.
pub(crate) fn played_tempo(controller: &Controller) -> f64 {
    controller
        .follows_midi_clock()
        .then(|| controller.rendered_tempo())
        .flatten()
        .unwrap_or_else(|| asked_transport(controller).0)
}

/// The time signature the transport plays: the one the patch's Transport
/// module sets.
pub(crate) fn played_signature(controller: &Controller) -> kudelma_core::TimeSignature {
    asked_transport(controller).1
}

/// The tempo and time signature the patch's Transport module asks for, from
/// its parameters, so an edit on its tile counts at once. Without a
/// Transport, the controller's own settings.
fn asked_transport(controller: &Controller) -> (f64, kudelma_core::TimeSignature) {
    controller
        .transport_module()
        .and_then(|id| controller.graph().node(id))
        .map(|node| kudelma_modules::transport::settings_of(&node.params))
        .unwrap_or_else(|| {
            let transport = controller.transport();
            (transport.tempo, transport.time_signature)
        })
}

/// The tempo the patch plays at now: the MIDI clock's while the patch
/// follows it and it has one, else the Transport module's tempo as an
/// assignment moves it or as it is set, which the engine takes from it,
/// else the transport's last sent settings; with the quarter notes in a bar
/// of the time signature. A module's words and a taps face's time read it,
/// so an edit on the Transport shows at once.
pub(crate) fn tempo_now(controller: &Controller) -> kudelma_core::Tempo {
    tempo_of(controller, true)
}

/// The tempo as the Transport's settings give it, with no assignment and no
/// MIDI clock: what an edit changes. A taps face takes an edit at once and
/// a live change at most every 100 ms ([`crate::faces::FaceTempo`]).
pub(crate) fn edited_tempo(controller: &Controller) -> kudelma_core::Tempo {
    tempo_of(controller, false)
}

/// The tempo now, `live` with what an assignment or the MIDI clock does to
/// it, or as the settings give it ([`asked_transport`]).
fn tempo_of(controller: &Controller, live: bool) -> kudelma_core::Tempo {
    let (asked, signature) = asked_transport(controller);
    // An assignment on the Transport's tempo moves the tempo the engine plays.
    let modulated = controller.transport_module().filter(|_| live).and_then(|id| {
        let node = controller.graph().node(id)?;
        let index = controller.param(id, crate::TRANSPORT_TEMPO).ok()?;
        Some(f64::from(
            node.spec(index)?.denormalize(controller.modulated(id, index)?),
        ))
    });
    let tempo = kudelma_core::clamp_tempo(modulated.unwrap_or(asked));
    let bpm = controller
        .follows_midi_clock()
        .then(|| controller.rendered_tempo())
        .flatten()
        .filter(|_| live)
        .unwrap_or(tempo);
    kudelma_core::Tempo {
        bpm,
        quarters_per_bar: signature.quarters_per_bar(),
    }
}
