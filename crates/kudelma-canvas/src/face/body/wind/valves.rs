//! The trumpet piston and the tuba's slur. Both follow a held key.

use super::Drawing;

/// Horizontal position of the moving piston.
const FIRST: f32 = 0.41;
/// From the free valve to the lower stop.
const fn travel(pressed: f32) -> f32 {
    0.09 + 0.27 * pressed
}

impl Drawing<'_> {
    /// Leadpipe, tuning slide, valve block and the flare past the return.
    /// Two short marks either side of the button show half travel.
    pub(super) fn trumpet(&mut self, full: bool) {
        self.edge([0.15, 0.37], [0.15, 0.51]);
        self.path(&[
            [0.15, 0.44],
            [0.67, 0.44],
            [0.71, 0.49],
            [0.72, 0.61],
            [0.71, 0.73],
            [0.67, 0.78],
            [0.32, 0.78],
            [0.28, 0.73],
            [0.27, 0.64],
            [0.30, 0.57],
            [0.79, 0.57],
        ]);
        self.edge([0.30, 0.68], [0.79, 0.68]);
        self.bell(0.95, 0.625, 0.22);
        for x in [FIRST, 0.51, 0.61] {
            self.path(&[
                [x - 0.018, 0.81],
                [x - 0.018, 0.40],
                [x + 0.018, 0.40],
                [x + 0.018, 0.81],
            ]);
            if x != FIRST {
                self.edge([x, 0.40], [x, travel(0.0)]);
                self.edge([x - 0.025, travel(0.0)], [x + 0.025, travel(0.0)]);
            }
        }
        if full {
            for side in [-1.0, 1.0] {
                self.edge([FIRST + 0.04 * side, travel(0.5)], [FIRST + 0.06 * side, travel(0.5)]);
            }
        }
    }

    /// A single continuous stroke, including the constriction at 50%.
    pub(super) fn piston(&mut self, action: f32) {
        let y = travel(action);
        self.hand([FIRST, 0.40], [FIRST, y]);
        self.hand([FIRST - 0.025, y], [FIRST + 0.025, y]);
    }

    /// The wide bell opens upwards. The long path folds back around
    /// the shorter valve loops. Keep the left side for the lip.
    pub(super) fn tuba(&mut self, full: bool) {
        self.path(&[
            [0.54, 0.08],
            [0.35, 0.08],
            [0.43, 0.24],
            [0.48, 0.40],
            [0.48, 0.68],
            [0.53, 0.81],
            [0.61, 0.86],
            [0.84, 0.86],
            [0.92, 0.74],
            [0.93, 0.58],
            [0.89, 0.42],
            [0.84, 0.37],
            [0.69, 0.37],
            [0.65, 0.46],
            [0.65, 0.68],
        ]);
        self.path(&[
            [0.54, 0.08],
            [0.69, 0.08],
            [0.61, 0.24],
            [0.56, 0.40],
            [0.56, 0.66],
            [0.61, 0.74],
            [0.82, 0.74],
            [0.87, 0.66],
            [0.87, 0.53],
            [0.82, 0.48],
            [0.74, 0.48],
            [0.71, 0.55],
            [0.71, 0.68],
        ]);
        self.edge([0.28, 0.42], [0.28, 0.66]);
        self.path(&[
            [0.28, 0.54],
            [0.32, 0.54],
            [0.36, 0.69],
            [0.36, 0.78],
            [0.40, 0.83],
            [0.43, 0.75],
            [0.43, 0.45],
        ]);
        if full {
            for y in [0.45, 0.56, 0.67] {
                self.edge([0.39, y], [0.72, y]);
                self.edge([0.39, y - 0.03], [0.39, y + 0.03]);
            }
        }
    }

    /// Lower the lip for a pedal tone. Neutral is the middle of the cup.
    pub(super) fn slur(&mut self, action: f32) {
        let y = 0.83 - 0.58 * action;
        self.hand([0.15, y], [0.22, y]);
        self.hand([0.22, y], [0.27, 0.54]);
    }
}
