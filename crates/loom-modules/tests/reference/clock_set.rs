//! Reference renders of the clock set's modules.

use super::*;
use loom_core::{input, output, param};

/// Reference render for `loom.clock.quantise`: triggers at odd times held
/// to the beat of the bar phase (4 steps), across a tempo change from 300 to
/// 200 BPM, a stop and a start, and a change to 3/4. At 16 kHz, so the file
/// stays small.
#[test]
fn quantise() {
    let running = TransportSettings {
        tempo: 300.0,
        ..TransportSettings::default()
    };
    let steady = Harness::new(&clock::QUANTISE)
        .sample_rate(16_000.0)
        .seconds(2.0)
        .transport(running)
        .param(param!(clock::QUANTISE, "steps"), 4.0)
        .input(
            input!(clock::QUANTISE, "trigger"),
            // No pulses from 0.3 to 0.6 s, so the gate falls on the grid.
            Signal::from_fn(|frame| {
                let gap = (4_800..9_600).contains(&frame);
                if !gap && frame % 2_777 < 400 { 1.0 } else { 0.0 }
            }),
        );
    // A reset or a copy cannot replay a schedule of changes, so they are
    // checked on the steady tempo.
    steady.check_reset();
    assert!(steady.check_copy_state(5_000));
    let slower = TransportSettings {
        tempo: 200.0,
        ..running
    };
    steady
        .transport_at(0.6, slower)
        .transport_at(
            0.9,
            TransportSettings {
                running: false,
                ..slower
            },
        )
        .transport_at(1.2, slower)
        .transport_at(
            1.5,
            TransportSettings {
                time_signature: loom_core::TimeSignature::new(3, 4),
                ..slower
            },
        )
        .check(reference!("quantise"));
}

/// Reference render for `loom.clock.start-reset` with no cables: a wait of
/// 0.1 s, then the transport's play gate and reset through its normals, a
/// stop, a start, a reset, and a tempo change. At 16 kHz, so the file stays
/// small.
#[test]
fn start_reset() {
    let running = TransportSettings {
        tempo: 300.0,
        ..TransportSettings::default()
    };
    let cabled = Harness::new(&clock::START_RESET)
        .sample_rate(16_000.0)
        .seconds(1.0)
        .transport(running)
        .param(param!(clock::START_RESET, "delay"), 0.1)
        .input(
            input!(clock::START_RESET, "run"),
            Signal::from_fn(|frame| if (4_000..6_000).contains(&frame) { 0.0 } else { 1.0 }),
        )
        .input(
            input!(clock::START_RESET, "reset"),
            Signal::from_fn(|frame| if (9_000..9_100).contains(&frame) { 1.0 } else { 0.0 }),
        );
    // A reset or a copy cannot replay a schedule of changes, so they are
    // checked on cables and a steady tempo.
    cabled.check_reset();
    assert!(cabled.check_copy_state(5_000));
    cabled.check_block_sizes();
    // With no cables, `run` follows the play gate and `reset` the transport
    // reset (ADR-0043): a stop, a start, a reset, and a tempo change.
    let stopped = TransportSettings {
        running: false,
        ..running
    };
    Harness::new(&clock::START_RESET)
        .sample_rate(16_000.0)
        .seconds(1.0)
        .transport(running)
        .param(param!(clock::START_RESET, "delay"), 0.1)
        .transport_at(0.25, stopped)
        .transport_at(0.375, running)
        .transport_reset_at(0.5)
        .transport_at(
            0.625,
            TransportSettings {
                tempo: 200.0,
                ..running
            },
        )
        .check(reference!("start_reset"));
}

/// Reference render for `loom.clock.clock`: dotted 1/16 at 300 BPM from bar
/// 1, with a gate width of 25 percent.
#[test]
fn clock() {
    Harness::new(&clock::CLOCK)
        .seconds(0.25)
        .transport(TransportSettings {
            tempo: 300.0,
            ..TransportSettings::default()
        })
        .param(param!(clock::CLOCK, "note"), 19.0)
        .param(param!(clock::CLOCK, "width"), 0.25)
        // The render was made before gates 2 to 4 existed, and swing 50
        // leaves these three as they were, bit for bit.
        .reference_outputs(&[
            output!(clock::CLOCK, "phase"),
            output!(clock::CLOCK, "trigger"),
            output!(clock::CLOCK, "gate"),
        ])
        .check(reference!("clock"));
}

/// Reference render for `loom.clock.clock` with swing: eighths at 300 BPM
/// swung to two thirds, Gate 2 at twice the rate swung to three quarters,
/// and the swings turned at a quarter of a second, so the next pair takes
/// the new value (clock.md, Swing).
#[test]
fn clock_swing() {
    Harness::new(&clock::CLOCK)
        .seconds(0.6)
        .transport(TransportSettings {
            tempo: 300.0,
            ..TransportSettings::default()
        })
        .param(param!(clock::CLOCK, "note"), 15.0)
        .param(param!(clock::CLOCK, "swing"), 0.667)
        .param(param!(clock::CLOCK, "ratio2"), 16.0)
        .param(param!(clock::CLOCK, "swing2"), 0.75)
        .param(param!(clock::CLOCK, "ratio3"), 15.0)
        .param(param!(clock::CLOCK, "swing3"), 0.8)
        .param_at(0.25, param!(clock::CLOCK, "swing"), 0.55)
        .param_at(0.25, param!(clock::CLOCK, "swing2"), 0.5)
        .check(reference!("clock_swing"));
}

/// Reference render for `loom.clock.clock` with ratios: quarter notes at
/// 300 BPM, Gate 2 at 3 times, Gate 3 at 1/3, and Gate 4 at 1/2, across a
/// stop, a start where the stop left off, and a change to 3/4, which is a
/// jump. Every gate rises together on bar 1. At 16 kHz, so the file stays
/// small.
#[test]
fn clock_ratios() {
    let running = TransportSettings {
        tempo: 300.0,
        ..TransportSettings::default()
    };
    Harness::new(&clock::CLOCK)
        .sample_rate(16_000.0)
        .seconds(1.6)
        .transport(running)
        .param(param!(clock::CLOCK, "ratio2"), 17.0)
        .param(param!(clock::CLOCK, "ratio3"), 13.0)
        .param(param!(clock::CLOCK, "ratio4"), 14.0)
        .transport_at(
            0.55,
            TransportSettings {
                running: false,
                ..running
            },
        )
        .transport_at(0.7, running)
        .transport_at(
            1.1,
            TransportSettings {
                time_signature: loom_core::TimeSignature::new(3, 4),
                ..running
            },
        )
        .check(reference!("clock_ratios"));
}
