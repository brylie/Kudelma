//! The hand drums with named strokes. Times and weights are estimates.

use super::{Clusters, HERTZ, Kind, m, strong};

/// The air resonance around 75 Hz couples most strongly to a palm in
/// the middle. The asymmetric skin modes respond near the edge. Tune
/// follows the open tone. The upper ratios roughly follow a circular
/// membrane. Levels and times are estimates (drum.md, Djembe).
pub(super) const DJEMBE: Kind = Kind {
    modes: &[
        strong(m(1, 1, 1.0, 0.53), 2.4),
        strong(m(0, 1, 75.0 / 350.0, 0.62), 1.2),
        m(2, 1, 1.34, 0.32),
        m(3, 1, 1.67, 0.25),
        m(1, 2, 1.83, 0.19),
        strong(m(2, 2, 2.20, 0.17), 1.7),
        strong(m(5, 1, 2.29, 0.14), 2.2),
        m(3, 2, 2.55, 0.12),
        m(4, 2, 2.89, 0.1),
        m(5, 2, 3.22, 0.09),
    ],
    hz: 350.0,
    top: 8500.0,
    high_ring: 0.065,
    falls: [0.015, 0.028],
    touch: [0.006, 0.00023],
    usual: [0.48, 0.36],
    stiffens: HERTZ,
    drawn: None,
    wires: None,
};

/// Open, taut skins. Ratios follow the first zeros of the circular
/// membrane above. The larger drum has a longer contact and tail.
pub(super) const MACHO: Kind = Kind {
    modes: &[
        strong(m(0, 1, 1.0, 0.69), 2.84),
        m(0, 1, 0.62, 0.27),
        m(1, 1, 1.59, 0.19),
        m(2, 1, 2.14, 0.13),
        m(0, 2, 2.3, 0.11),
        m(3, 1, 2.65, 0.10),
        m(1, 2, 2.92, 0.08),
    ],
    hz: 480.0,
    top: 9000.0,
    high_ring: 0.155,
    falls: [0.038, 0.019],
    touch: [0.0026, 0.00009],
    usual: [0.6, 0.42],
    stiffens: HERTZ,
    drawn: Some(Clusters {
        level: 1.86,
        tilt: -0.47,
        fall: 0.54,
    }),
    wires: None,
};

/// The lower, more resonant skin.
pub(super) const HEMBRA: Kind = Kind {
    modes: &[
        strong(m(0, 1, 1.0, 0.79), 2.65),
        strong(m(0, 1, 0.7, 0.46), 1.35),
        m(1, 1, 1.59, 0.26),
        m(2, 1, 2.14, 0.18),
        m(0, 2, 2.3, 0.15),
        m(3, 1, 2.65, 0.12),
        m(1, 2, 2.92, 0.1),
    ],
    hz: 320.0,
    top: 7600.0,
    touch: [0.0028, 0.00011],
    ..MACHO
};

/// A central load brings groups of modes close to harmonics.
/// See Raman's observations in the kit research notes. The small
/// splits and the loss of each mode are estimates.
pub(super) const DAYAN: Kind = Kind {
    modes: &[
        strong(m(0, 1, 1.0, 1.35), 2.1),
        strong(m(1, 1, 2.0, 0.92), 1.63),
        m(2, 1, 2.99, 0.52),
        m(0, 2, 3.01, 0.49),
        m(3, 1, 3.98, 0.29),
        m(1, 2, 4.02, 0.27),
        m(4, 1, 4.98, 0.31),
        m(2, 2, 5.01, 0.28),
        m(0, 3, 5.07, 0.23),
    ],
    hz: 260.0,
    top: 8400.0,
    high_ring: 0.07,
    falls: [0.006, 0.018],
    touch: [0.0045, 0.00031],
    usual: [0.55, 0.52],
    stiffens: HERTZ,
    drawn: None,
    wires: None,
};

/// An off-centre load splits the bass drum's upper modes.
pub(super) const BAYAN: Kind = Kind {
    modes: &[
        strong(m(0, 1, 1.0, 1.67), 2.0),
        m(1, 1, 1.86, 0.71),
        m(1, 1, 2.08, 0.59),
        m(2, 1, 2.75, 0.45),
        m(0, 2, 314.0 / 100.0, 0.31),
        m(3, 1, 3.7, 0.21),
        m(1, 2, 4.22, 0.18),
    ],
    hz: 100.0,
    top: 6100.0,
    falls: [0.05, 0.063],
    touch: [0.007, 0.00062],
    ..DAYAN
};
