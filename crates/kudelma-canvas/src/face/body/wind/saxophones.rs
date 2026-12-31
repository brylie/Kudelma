//! One straight bell and three turned ones. Show the movement at
//! the mouthpiece and leave the keys still.

use super::{Drawing, WindKind};

impl Drawing<'_> {
    /// The neck gets longer and doubles back on the baritone.
    pub(super) fn saxophone(&mut self, kind: WindKind, full: bool) {
        use WindKind::*;
        if kind == SopranoSax {
            for side in [-1.0, 1.0] {
                self.edge([0.32, 0.48 + 0.034 * side], [0.79, 0.48 + 0.09 * side]);
            }
            self.bell(0.95, 0.48, 0.19);
            if full {
                self.holes(0.42, 0.74, 0.48, 6);
            }
            return;
        }

        let (start, count) = match kind {
            AltoSax => {
                self.path(&[[0.32, 0.48], [0.37, 0.31], [0.42, 0.26]]);
                (0.42, 4)
            }
            TenorSax => {
                self.path(&[[0.32, 0.48], [0.35, 0.43], [0.39, 0.24], [0.44, 0.19], [0.48, 0.26]]);
                (0.48, 5)
            }
            _ => {
                self.path(&[
                    [0.32, 0.48],
                    [0.38, 0.36],
                    [0.43, 0.36],
                    [0.47, 0.48],
                    [0.45, 0.56],
                    [0.40, 0.58],
                    [0.37, 0.48],
                    [0.40, 0.22],
                    [0.46, 0.15],
                    [0.53, 0.26],
                ]);
                (0.53, 6)
            }
        };
        // The cone widens as it enters the bow. The bell opens upwards.
        self.path(&[
            [start, 0.21],
            [0.74, 0.62],
            [0.78, 0.65],
            [0.81, 0.58],
            [0.80, 0.48],
            [0.76, 0.40],
            [0.96, 0.34],
            [0.92, 0.48],
            [0.91, 0.69],
            [0.87, 0.81],
            [0.79, 0.85],
            [0.72, 0.82],
            [start, 0.31],
            [start, 0.21],
        ]);
        if full {
            for i in 1..=count {
                let t = i as f32 / (count + 1) as f32;
                self.ring(start + t * (0.73 - start), 0.26 + 0.46 * t, self.style.faces.body.bead);
            }
        }
    }

    /// The soprano shows a falling jaw. Air under a cushioned reed
    /// opens a gap on the alto. The tenor shows the hum and the
    /// baritone shows both ends of a vibrato, without flashing at its rate.
    pub(super) fn mouthpiece(&mut self, kind: WindKind, action: f32) {
        use WindKind::*;
        match kind {
            SopranoSax => {
                self.hand([0.15, 0.42], [0.32, 0.45]);
                self.hand([0.15, 0.53 + 0.28 * action], [0.32, 0.51]);
            }
            AltoSax => {
                self.hand([0.15, 0.40], [0.32, 0.45]);
                self.hand([0.15, 0.52 + 0.20 * action], [0.32, 0.51]);
                for i in [0.0, 1.0] {
                    let y = 0.46 + i * 0.075 * action;
                    self.edge([0.13, y], [0.16 + 0.09 * action, y]);
                }
            }
            TenorSax => {
                self.hand([0.27, 0.42], [0.32, 0.48]);
                self.hand([0.27, 0.54], [0.32, 0.48]);
                let a = 0.27 * action;
                for x in [0.13, 0.20] {
                    self.hand([x, 0.48], [x + 0.0175, 0.48 - a]);
                    self.hand([x + 0.0175, 0.48 - a], [x + 0.0525, 0.48 + a]);
                    self.hand([x + 0.0525, 0.48 + a], [x + 0.07, 0.48]);
                }
            }
            _ => {
                for side in [-1.0, 1.0] {
                    let y = 0.48 + side * (0.04 + action * 0.25);
                    self.hand([0.15, y], [0.22, y]);
                    self.hand([0.22, y], [0.32, 0.48]);
                }
            }
        }
    }
}
