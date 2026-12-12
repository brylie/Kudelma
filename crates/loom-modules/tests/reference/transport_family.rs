//! Reference renders of the transport family's modules.

use super::*;

/// Reference render for `loom.clock.transport`: its signals at 300 BPM in
/// 3/4 from bar 1. Without the engine nothing reads its requests, so the
/// render shows the outputs alone.
#[test]
fn transport() {
    Harness::new(&transport::TRANSPORT)
        .seconds(0.5)
        .transport(TransportSettings {
            tempo: 300.0,
            time_signature: loom_core::TimeSignature::new(3, 4),
            ..TransportSettings::default()
        })
        .check(reference!("transport"));
}
