//! Single plates. Spectra and losses estimated from Big Rusty Drums (CC0).

use super::{HI_HAT, Kind};

/// Larger, thinner plates have more modes per hertz. These estimates
/// put more modes below 2 kHz on the crash. The lower edge bends
/// further and passes energy up faster. Neither plate has a pedal.
pub(super) const CRASH: Kind = Kind {
    modes: &[
        (210.0, 0.0),
        (1000.0, 38.0),
        (2000.0, 83.0),
        (4000.0, 130.0),
        (8000.0, 166.0),
        (21000.0, 192.0),
    ],
    // A wide band around 475 Hz carries the edge blow. The high
    // modes and the delayed wash fill in as the plate flexes.
    spectrum: &[
        (210.0, -32.0),
        (320.0, -14.0),
        (410.0, -3.0),
        (475.0, 0.0),
        (555.0, -5.0),
        (750.0, -14.0),
        (1350.0, -21.0),
        (2600.0, -20.0),
        (4500.0, -13.0),
        (8500.0, -15.0),
        (13000.0, -18.0),
        (21000.0, -29.0),
    ],
    wash: [
        (480.0, 0.62),
        (890.0, 0.32),
        (4300.0, 1.12),
        (8400.0, 1.24),
        (13900.0, 1.36),
    ],
    touch: [0.000105, 0.000125],
    click: 7.6,
    contact: [0.95, 8.3, 0.044],
    passes: 0.015,
    rings_across: 33.0,
    open_cycles: 18400.0,
    open_spread: 2.0,
    closed: HI_HAT.closed,
};

/// A stiffer plate, less high wash and a longer ring. The bell adds a
/// small group of modes to the plate where the metal rises at the centre.
pub(super) const RIDE: Kind = Kind {
    modes: &[
        (260.0, 0.0),
        (1000.0, 27.0),
        (2000.0, 63.0),
        (4000.0, 124.0),
        (8000.0, 162.0),
        (21000.0, 192.0),
    ],
    // The bow sustains the low partials after the tip departs.
    // The trough between 1 and 3 kHz keeps the ring out of the way
    // of the separate bell. See the CC0 kit measurements.
    spectrum: &[
        (260.0, -12.0),
        (310.0, -4.0),
        (410.0, 0.0),
        (540.0, -1.0),
        (670.0, -7.0),
        (850.0, -4.5),
        (1100.0, -12.0),
        (1800.0, -23.0),
        (3000.0, -19.0),
        (4800.0, -6.0),
        (7100.0, -5.0),
        (12000.0, -10.0),
        (21000.0, -24.0),
    ],
    wash: [
        (490.0, 0.24),
        (850.0, 0.19),
        (4700.0, 1.08),
        (8200.0, 1.05),
        (13000.0, 1.0),
    ],
    click: 5.8,
    touch: [0.000098, 0.00013],
    contact: [0.7, 4.8, 0.04],
    passes: 0.009,
    rings_across: 29.0,
    open_cycles: 13800.0,
    open_spread: 1.8,
    closed: HI_HAT.closed,
};
