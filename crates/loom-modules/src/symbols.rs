//! Symbols that stand over a value in place of a word: the picture a module
//! already shows, with the one part lit that the value changes
//! (`docs/design/panel-widgets.md`, Symbol over a value).

use loom_core::Symbol;

/// The flat start before an envelope rises.
pub(crate) const SYMBOL_DELAY: &Symbol = &Symbol {
    rest: &[
        [0.028, 0.056],
        [0.167, 0.056],
        [0.306, 0.889],
        [0.444, 0.889],
        [0.583, 0.500],
        [0.778, 0.500],
        [0.972, 0.056],
    ],
    lit: &[[0.028, 0.056], [0.167, 0.056]],
};

/// The rise of an envelope.
pub(crate) const SYMBOL_ATTACK: &Symbol = &Symbol {
    rest: &[
        [0.028, 0.056],
        [0.167, 0.056],
        [0.306, 0.889],
        [0.444, 0.889],
        [0.583, 0.500],
        [0.778, 0.500],
        [0.972, 0.056],
    ],
    lit: &[[0.167, 0.056], [0.306, 0.889]],
};

/// The flat top of an envelope.
pub(crate) const SYMBOL_HOLD: &Symbol = &Symbol {
    rest: &[
        [0.028, 0.056],
        [0.167, 0.056],
        [0.306, 0.889],
        [0.444, 0.889],
        [0.583, 0.500],
        [0.778, 0.500],
        [0.972, 0.056],
    ],
    lit: &[[0.306, 0.889], [0.444, 0.889]],
};

/// The first fall of an envelope.
pub(crate) const SYMBOL_DECAY: &Symbol = &Symbol {
    rest: &[
        [0.028, 0.056],
        [0.167, 0.056],
        [0.306, 0.889],
        [0.444, 0.889],
        [0.583, 0.500],
        [0.778, 0.500],
        [0.972, 0.056],
    ],
    lit: &[[0.444, 0.889], [0.583, 0.500]],
};

/// The held level of an envelope.
pub(crate) const SYMBOL_SUSTAIN: &Symbol = &Symbol {
    rest: &[
        [0.028, 0.056],
        [0.167, 0.056],
        [0.306, 0.889],
        [0.444, 0.889],
        [0.583, 0.500],
        [0.778, 0.500],
        [0.972, 0.056],
    ],
    lit: &[[0.583, 0.500], [0.778, 0.500]],
};

/// The last fall of an envelope.
pub(crate) const SYMBOL_RELEASE: &Symbol = &Symbol {
    rest: &[
        [0.028, 0.056],
        [0.167, 0.056],
        [0.306, 0.889],
        [0.444, 0.889],
        [0.583, 0.500],
        [0.778, 0.500],
        [0.972, 0.056],
    ],
    lit: &[[0.778, 0.500], [0.972, 0.056]],
};

/// A straight rise and the bent one over it.
pub(crate) const SYMBOL_CURVE: &Symbol = &Symbol {
    rest: &[[0.111, 0.056], [0.889, 0.889]],
    lit: &[
        [0.111, 0.056],
        [0.169, 0.320],
        [0.276, 0.536],
        [0.431, 0.702],
        [0.636, 0.820],
        [0.889, 0.889],
    ],
};

/// The rise of a peak.
pub(crate) const SYMBOL_RISE: &Symbol = &Symbol {
    rest: &[[0.083, 0.056], [0.500, 0.889], [0.917, 0.056]],
    lit: &[[0.083, 0.056], [0.500, 0.889]],
};

/// The fall of a peak.
pub(crate) const SYMBOL_FALL: &Symbol = &Symbol {
    rest: &[[0.083, 0.056], [0.500, 0.889], [0.917, 0.056]],
    lit: &[[0.500, 0.889], [0.917, 0.056]],
};

/// The low end of a sweep.
pub(crate) const SYMBOL_START: &Symbol = &Symbol {
    rest: &[[0.111, 0.111], [0.889, 0.889]],
    lit: &[[0.111, 0.111], [0.267, 0.267]],
};

/// The high end of a sweep.
pub(crate) const SYMBOL_END: &Symbol = &Symbol {
    rest: &[[0.111, 0.111], [0.889, 0.889]],
    lit: &[[0.889, 0.889], [0.733, 0.733]],
};

/// The length of a sweep.
pub(crate) const SYMBOL_TIME: &Symbol = &Symbol {
    rest: &[[0.111, 0.333], [0.889, 0.944]],
    lit: &[[0.111, 0.056], [0.889, 0.056]],
};

/// The low end of a response, cut.
pub(crate) const SYMBOL_LOWCUT: &Symbol = &Symbol {
    rest: &[
        [0.083, 0.056],
        [0.140, 0.258],
        [0.199, 0.420],
        [0.260, 0.542],
        [0.323, 0.624],
        [0.389, 0.667],
        [0.917, 0.667],
    ],
    lit: &[
        [0.083, 0.056],
        [0.140, 0.258],
        [0.199, 0.420],
        [0.260, 0.542],
        [0.323, 0.624],
        [0.389, 0.667],
    ],
};

/// The low shelf of a response.
pub(crate) const SYMBOL_LOWSHELF: &Symbol = &Symbol {
    rest: &[
        [0.083, 0.778],
        [0.278, 0.778],
        [0.322, 0.767],
        [0.367, 0.733],
        [0.411, 0.678],
        [0.456, 0.600],
        [0.500, 0.500],
        [0.544, 0.402],
        [0.589, 0.331],
        [0.633, 0.287],
        [0.678, 0.269],
        [0.722, 0.278],
        [0.917, 0.278],
    ],
    lit: &[
        [0.083, 0.778],
        [0.278, 0.778],
        [0.322, 0.767],
        [0.367, 0.733],
        [0.411, 0.678],
        [0.456, 0.600],
        [0.500, 0.500],
    ],
};

/// The bell of a response.
pub(crate) const SYMBOL_BELL: &Symbol = &Symbol {
    rest: &[
        [0.083, 0.222],
        [0.250, 0.222],
        [0.304, 0.247],
        [0.357, 0.320],
        [0.407, 0.442],
        [0.454, 0.613],
        [0.500, 0.833],
        [0.546, 0.613],
        [0.593, 0.442],
        [0.643, 0.320],
        [0.696, 0.247],
        [0.750, 0.222],
        [0.917, 0.222],
    ],
    lit: &[
        [0.250, 0.222],
        [0.304, 0.247],
        [0.357, 0.320],
        [0.407, 0.442],
        [0.454, 0.613],
        [0.500, 0.833],
        [0.546, 0.613],
        [0.593, 0.442],
        [0.643, 0.320],
        [0.696, 0.247],
        [0.750, 0.222],
    ],
};

/// The high shelf of a response.
pub(crate) const SYMBOL_HIGHSHELF: &Symbol = &Symbol {
    rest: &[
        [0.083, 0.278],
        [0.278, 0.278],
        [0.322, 0.287],
        [0.367, 0.313],
        [0.411, 0.358],
        [0.456, 0.420],
        [0.500, 0.500],
        [0.544, 0.582],
        [0.589, 0.651],
        [0.633, 0.707],
        [0.678, 0.749],
        [0.722, 0.778],
        [0.917, 0.778],
    ],
    lit: &[
        [0.500, 0.500],
        [0.544, 0.600],
        [0.589, 0.678],
        [0.633, 0.733],
        [0.678, 0.767],
        [0.722, 0.778],
        [0.917, 0.778],
    ],
};

/// The high end of a response, cut.
pub(crate) const SYMBOL_HIGHCUT: &Symbol = &Symbol {
    rest: &[
        [0.083, 0.667],
        [0.611, 0.667],
        [0.677, 0.624],
        [0.740, 0.542],
        [0.801, 0.420],
        [0.860, 0.258],
        [0.917, 0.056],
    ],
    lit: &[
        [0.611, 0.667],
        [0.677, 0.624],
        [0.740, 0.542],
        [0.801, 0.420],
        [0.860, 0.258],
        [0.917, 0.056],
    ],
};
