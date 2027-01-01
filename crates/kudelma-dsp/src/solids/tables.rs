//! The resonances, losses and mallets of each struck body.

use super::{HERTZ, Kind, Start, TOUCH_FALLS, WOUND, p};

// The ratios of the xylophone, and of the marimba's fourth and fifth modes, are
// one measured bar of each (J. Woodhouse, *Euphonics*, section 3.3). The
// marimba's second and third modes are at 4 and 10 times the note, as its maker
// tunes them and as the recordings below have them from C2 to C4. How they
// slide on small bars is from T. D. Rossing, J. Yoo, and A. Morrison, *Acoust.
// Sci. & Tech.* 25(6), 2004, and the third starts to slide at E4, where the
// recorded one does. That mode 2 rings a quarter as long as mode 1 and mode 3 a
// tenth is from I. Bork, *Applied Acoustics* 46, 1995, as others quote it. The tube's effect
// on the ring is from F. Soares and others, *Tecniacústica*, 2022, at a middle
// distance from the bar. How loud each mode sounds, what the tube adds, and the
// mallets' times are our own round numbers, set by measuring in the lab. Nobody
// has judged them by ear yet.
//
// The marimba's third mode and its mallet are set against recordings, each
// mode read as a straight fall in decibels and followed back to the blow. A few
// milliseconds of doubt about the onset are a few decibels of doubt there.
//
// Ten fortissimo notes of the University of Iowa Musical Instrument Samples:
// yarn mallets on C2 to C6, rubber on C4, E4, G4, and C5, and cord on C4. On C4
// the third mode starts 13, 10, and 5 dB under the first, and it rings 0.06 to
// 0.08 as long, where Bork's tenth is the round figure. The yarn mallet's click
// fades fast up the keyboard: 2 dB over the first mode on C3, 13 dB under on
// C4, 37 dB under on C5, and gone on C6. So that player's mallet touches every
// bar for about as long, and ours does too: the usual one for two thirds of a
// millisecond in a full blow. The third mode is 2.5 times as loud as the first for
// a blow that wakes all alike, as a higher mode sends more sound out for the
// same swing.
//
// The marimba of the Versilian Community Sample Library, struck soft, medium,
// and loud on seven notes, gives how the blow's speed changes the touch
// ([`WOUND`]).
//
// How long a bar rings is our own fit to the same ten notes: the first mode
// falls by 0.6 nepers a second and by 0.0122 more for each hertz of the note.
// That is 4.9 s on C2, 1.8 s on C4, and 0.5 s on C6, where the recordings have
// 5.0 to 5.4 s, 1.5 to 1.6 s, and 0.5 s. A loss in step with the pitch is a
// bar that loses the same share of its sound in every swing, a Q of about 260.
// The marimba of the Versilian library rings two to three times longer on
// every note, so this is one instrument in one room.
//
// Not settled: on C2 the third mode starts 16 dB lower in the one Iowa take
// than ours. The low loud notes of the Versilian library start it level with
// the first mode or up to 9 dB over, as ours do, so ours stays. The recorded
// fourth mode is near 19 times the note on the low bars, where ours is at
// 16.27.

pub(super) const MARIMBA: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0),
        p(4.0, 0.5, 0.25).slides(740.0, 2.5),
        p(10.0, 2.5, 0.06).slides(330.0, 4.5),
        p(16.27, 0.2, 0.06).slides(131.0, 6.0),
        p(24.22, 0.12, 0.04),
    ],
    loss: [0.6, 0.0122, 0.0],
    start: Start::Bar,
    touch: [0.003, 0.0003],
    tube: [2.0, 0.35],
    damper: None,
    hardness: 0.67,
    falls: None,
    stiffens: WOUND,
};

pub(super) const XYLOPHONE: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0),
        p(3.0, 0.7, 0.5),
        p(6.16, 0.5, 0.25),
        p(10.29, 0.35, 0.12),
        p(14.01, 0.2, 0.08),
        p(19.66, 0.12, 0.06),
    ],
    loss: [9.0, 0.0, 5.0e-6],
    start: Start::Bar,
    touch: [0.0015, 0.0002],
    tube: [2.0, 0.4],
    damper: None,
    hardness: 0.6,
    falls: Some(TOUCH_FALLS),
    stiffens: HERTZ,
};

pub(super) const VIBRAPHONE: Kind = Kind {
    // Its second mode is in tune at two octaves, and C4 falls by 1.2 nepers a
    // second (Wang and others, *ICSV* 19, 2012). The higher ratios are the
    // marimba's, as both bars are cut to 1 : 4 : 10.
    partials: &[
        p(1.0, 1.0, 1.0),
        p(4.0, 0.4, 0.4),
        p(9.9, 0.25, 0.15),
        p(16.3, 0.12, 0.08),
    ],
    loss: [1.18, 0.0, 2.5e-7],
    start: Start::Bar,
    touch: [0.003, 0.0003],
    tube: [2.0, 0.35],
    damper: Some(0.18),
    hardness: 0.45,
    falls: Some(TOUCH_FALLS),
    stiffens: HERTZ,
};

/// Bending modes of a steel bar (C. Gough, "Musical Acoustics", 2007,
/// figs. 15.121 and 15.122). Ratios, levels, losses and mallet are our own
/// fit to VCSL Glockenspiel, files G4, C5, C6 and C7 (CC0, 2026).
/// Each file sounds an octave above its name.
pub(super) const GLOCKENSPIEL: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0),
        p(3.04, 2.25, 0.155).between(784.0, 4186.0, 2.67),
        p(5.69, 3.85, 0.108).between(784.0, 2093.0, 5.28),
        p(9.28, 3.65, 0.076).between(1046.5, 2093.0, 8.56),
        p(13.76, 1.7, 0.055),
    ],
    loss: [0.69, 0.0, 1.8e-7],
    start: Start::Bar,
    touch: [0.0009, 0.0001],
    tube: [1.0, 1.0],
    damper: None,
    hardness: 0.96,
    falls: None,
    stiffens: -1.25,
};

/// The measured mean of 233 church tubes (W. A. Hibbert, "Tubular bells", 2022),
/// as ratios to the pitch that is heard, an octave below the fourth mode. The
/// levels follow one tube, where the fifth mode is strongest and the first two
/// are hardly there (W. A. Hibbert, "Modes of vibration of a tubular bell",
/// 2024). No measured orchestral chime and no decay was found.
pub(super) const TUBULAR_BELLS: Kind = Kind {
    partials: &[
        p(0.24, 0.03, 1.3),
        p(0.65, 0.06, 1.2),
        p(1.25, 0.25, 1.1),
        p(2.0, 0.8, 1.0).pair(),
        p(2.88, 1.0, 0.8).pair(),
        p(3.86, 0.7, 0.6).pair(),
        p(4.93, 0.5, 0.45).pair(),
        p(6.08, 0.35, 0.35).pair(),
        p(7.3, 0.25, 0.28).pair(),
        p(8.62, 0.18, 0.22).pair(),
    ],
    loss: [0.75, 0.0, 5.0e-7],
    start: Start::Blow,
    touch: [0.0016, 0.0003],
    tube: [1.0, 1.0],
    damper: Some(0.35),
    hardness: 0.5,
    falls: Some(TOUCH_FALLS),
    stiffens: HERTZ,
};

/// One measured bowl (A. Gołaś and R. Filipek, *Archives of Acoustics* 41(1),
/// 2016, table 2). No measured decay was found.
pub(super) const SINGING_BOWL: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0).pair(),
        p(2.82, 0.8, 0.5).pair(),
        p(5.19, 0.5, 0.25).pair(),
        p(7.92, 0.3, 0.13).pair(),
        p(10.94, 0.2, 0.08).pair(),
    ],
    loss: [0.25, 0.0, 1.5e-6],
    start: Start::Blow,
    touch: [0.005, 0.0008],
    tube: [1.0, 1.0],
    damper: None,
    hardness: 0.35,
    falls: Some(TOUCH_FALLS),
    stiffens: HERTZ,
};

/// The second partial is the mean of five tines (D. Chapman, *Canadian
/// Acoustics* 34(3), 2006, table 1), and the third is theory's for a tine held
/// at one end, lowered as much as the second is. The ring is read from his
/// figure 2.
pub(super) const KALIMBA: Kind = Kind {
    partials: &[p(1.0, 1.0, 1.0), p(5.63, 1.2, 0.3), p(15.8, 1.0, 0.1)],
    loss: [4.3, 0.0, 6.5e-6],
    start: Start::Pluck,
    touch: [0.003, 0.0003],
    tube: [1.0, 1.0],
    damper: None,
    hardness: 0.5,
    falls: Some(TOUCH_FALLS),
    stiffens: HERTZ,
};

/// Steel plates like a glockenspiel's (C. Gough, "Musical Acoustics", *Springer
/// Handbook of Acoustics*, 2007, from a measured C6 bar), each over a wooden box
/// that favours the first mode, with felt hammers. No measured celesta was
/// found, so its levels and ring are our own round numbers.
pub(super) const CELESTA: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0),
        p(2.71, 0.25, 0.5),
        p(5.15, 0.12, 0.3),
        p(8.43, 0.06, 0.2),
    ],
    loss: [1.6, 0.0, 4.0e-7],
    start: Start::Blow,
    touch: [0.003, 0.0004],
    tube: [1.0, 1.0],
    damper: Some(0.15),
    hardness: 0.45,
    falls: Some(TOUCH_FALLS),
    stiffens: HERTZ,
};

/// The fork drives the resonator at its fundamental. See JASA 93,
/// 2382 (1993) and our 2027 measurements of VCSL Hand Chimes.
/// The bright clapper modes die away well before the air in the tube.
pub(super) const HAND_CHIMES: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0),
        p(1.48, 0.19, 0.018).between(440.0, 2093.0, 1.24),
        p(3.0, 0.13, 0.034),
        p(6.0, 0.35, 0.043).between(262.0, 900.0, 5.79),
        p(15.2, 0.24, 0.011),
    ],
    loss: [0.08, 0.00095, 0.0],
    start: Start::Blow,
    touch: [0.0015, 0.00015],
    tube: [1.0, 1.0],
    damper: None,
    hardness: 0.66,
    falls: Some(TOUCH_FALLS),
    stiffens: HERTZ,
};

/// A short tube free at both ends. The second bending mode drops
/// from about 2.74 to 2.0 times the pitch in the VCSL takes.
/// The short, high component near 9 kHz is a fit to the strike.
pub(super) const TUBULAR_GLOCKENSPIEL: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0),
        p(2.74, 0.84, 0.19).between(1568.0, 3136.0, 2.0),
        p(4.5, 0.62, 0.14).between(1568.0, 3136.0, 3.2),
        p(5.89, 0.45, 0.055).between(1568.0, 3520.0, 2.64),
    ],
    loss: [1.6, 0.0, 2.1e-7],
    start: Start::Bar,
    touch: [0.0013, 0.00019],
    tube: [1.0, 1.0],
    damper: None,
    hardness: 0.67,
    falls: Some(TOUCH_FALLS),
    stiffens: HERTZ,
};

/// The first three modes follow the wooden key. The next three
/// represent the much shorter buzz, excited by the first mode.
/// Our fit to six keys, three beaters and three strengths in VCSL.
pub(super) const BALAFON: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0),
        p(3.86, 0.8, 0.55).between(277.18, 1046.5, 2.5),
        p(8.08, 1.1, 0.35).between(277.18, 1396.91, 3.9),
        p(2.0, 0.10, 0.22),
        p(3.0, 0.075, 0.17),
        p(5.0, 0.062, 0.12),
    ],
    loss: [3.0, 0.0085, 0.0],
    start: Start::Bar,
    touch: [0.0019, 0.00014],
    tube: [1.0, 1.0],
    damper: None,
    hardness: 0.58,
    falls: Some(0.61),
    stiffens: WOUND,
};
