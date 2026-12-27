//! The levels Pan and Width publish for their faces (module-faces.md, The
//! stereo field face): the running peaks of two signals.

use crate::distort::reach::Reach;
use kudelma_core::{DisplayFormat, DisplayKind, DisplayRange, DisplaySpec};

/// A display value of a peak, from 0 to 1.
pub(super) const fn display(name: &'static str, label: &'static str, description: &'static str) -> DisplaySpec {
    DisplaySpec {
        name,
        label,
        description,
        kind: DisplayKind::Level,
        range: DisplayRange {
            min: 0.0,
            max: 1.0,
            unit: "",
            format: DisplayFormat::Number { decimals: 2 },
        },
        text: None,
    }
}

/// The running peaks of two signals.
#[derive(Debug, Clone, Copy)]
pub(super) struct Levels([Reach; 2]);

impl Levels {
    /// Both at 0.
    pub(super) fn new(sample_rate: f32) -> Self {
        Self([Reach::new(sample_rate); 2])
    }

    /// One frame of each signal.
    #[inline]
    pub(super) fn tick(&mut self, frame: [f32; 2]) {
        for (peak, value) in self.0.iter_mut().zip(frame) {
            peak.tick(value);
        }
    }

    /// The two peaks now.
    pub(super) fn values(&self) -> [f32; 2] {
        self.0.map(|peak| peak.value())
    }

    /// Back to 0.
    pub(super) fn reset(&mut self) {
        self.0.iter_mut().for_each(Reach::reset);
    }
}
