//! Tests for the place in the phrase where the song jumps or Loop changes.

use super::*;
use kudelma_core::TransportSettings;

const RATE: f32 = 48_000.0;

/// The transport `position` quarter notes into the song, after a jump or not.
fn at(position: f64, jumped: bool) -> TransportInfo {
    let settings = TransportSettings {
        running: true,
        ..TransportSettings::default()
    };
    TransportInfo::new(RATE, settings, position).with_jump(jumped)
}

/// A phrase of four quarter notes.
fn set(loops: bool) -> Settings {
    Settings {
        length: 4.0,
        loops,
        rate: RATE,
    }
}

/// A cable in Play that stays high, from a rise on the frame that `rose` says.
fn held(rose: bool) -> Gate {
    Gate {
        cabled: true,
        high: true,
        rose,
        fell: false,
    }
}

/// A run that started at quarter note 8, with Loop as `loops` says.
fn started(loops: bool) -> Own {
    let mut own = Own::new();
    let step = own.frame(&at(8.0, false), 0, set(loops), held(true), false);
    assert!(matches!(step.play, Move::Start { .. }));
    own
}

/// A run that plays once starts again when the song jumps to before it, and
/// ends with End when the song jumps past its end.
#[test]
fn a_run_that_plays_once_follows_a_jump() {
    let mut own = started(false);
    let back = own.frame(&at(2.0, true), 0, set(false), held(false), false);
    assert_eq!((back.phase, back.ended), (0.0, false));
    assert!(matches!(back.play, Move::Start { origin: 0.0, .. }));
    // It plays on from there: one beat later it is a quarter through.
    let on = own.frame(&at(3.0, false), 0, set(false), held(false), false);
    assert_eq!((on.phase, on.play), (0.25, Move::Go { to: 1.0 }));

    let past = started(false).frame(&at(20.0, true), 0, set(false), held(false), false);
    assert_eq!((past.ended, past.play), (true, Move::Silent));
}

/// A run that goes round stays on its own bar lines after a jump, either way.
#[test]
fn a_run_that_goes_round_keeps_its_lines() {
    for position in [1.0, 21.0] {
        let step = started(true).frame(&at(position, true), 0, set(true), held(false), false);
        assert_eq!((step.phase, step.ended), (0.25, false), "at {position}");
        assert!(matches!(step.play, Move::Start { .. }));
    }
}

/// Loop turned on after a run has ended goes on where the round would be, while
/// Play is high, and not after a trigger.
#[test]
fn loop_turned_on_goes_on_with_a_held_gate() {
    let mut own = started(false);
    assert!(own.frame(&at(12.0, false), 0, set(false), held(false), false).ended);
    let on = own.frame(&at(13.0, false), 0, set(true), held(false), false);
    assert_eq!(on.phase, 0.25);
    assert!(matches!(on.play, Move::Start { .. }));

    let mut own = started(false);
    let low = Gate {
        high: false,
        fell: true,
        ..held(false)
    };
    own.frame(&at(8.5, false), 0, set(false), low, false);
    assert!(
        own.frame(&at(12.0, false), 0, set(false), Gate { fell: false, ..low }, false)
            .ended
    );
    let still = own.frame(&at(13.0, false), 0, set(true), Gate { fell: false, ..low }, false);
    assert_eq!(still.play, Move::Silent);
}
