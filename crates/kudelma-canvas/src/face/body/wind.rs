//! Wind players. Air left is at the left. The finger, slide, lips or reed
//! move in the picture. The bright line at the foot of the instrument
//! shows the sounding length. Only the moving parts are in the overlay.

mod saxophones;
mod valves;

use super::BodyLive;
use crate::face::chain::{dot, segment};
use kudelma_style::{SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect};

/// The instrument in the picture. Mirrors the wind outlines in the core.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindKind {
    /// Bassoon.
    Bassoon,
    /// Bass Clarinet.
    BassClarinet,
    /// Clarinet.
    Clarinet,
    /// Duduk.
    Duduk,
    /// Flute.
    Flute,
    /// Horn.
    Horn,
    /// Oboe.
    Oboe,
    /// Ocarina.
    Ocarina,
    /// Pan Flute.
    PanFlute,
    /// Piccolo.
    Piccolo,
    /// Soprano Recorder.
    Recorder,
    /// Trombone.
    Trombone,
    /// Trumpet.
    Trumpet,
    /// Tuba.
    Tuba,
    /// Soprano Saxophone.
    SopranoSax,
    /// Alto Saxophone.
    AltoSax,
    /// Tenor Saxophone.
    TenorSax,
    /// Baritone Saxophone.
    BaritoneSax,
}

/// What the model reports, as shares from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindLive {
    /// Position of this instrument's moving part.
    pub movement: f32,
    /// Length of tube in use at the current pitch.
    pub length: f32,
}

/// A drawing in fractions of the plot. Leave its top right for the words.
struct Drawing<'a> {
    plot: Rect,
    style: &'a Style,
    shapes: &'a mut Vec<Shape>,
}

impl Drawing<'_> {
    /// From the top left of the face.
    fn at(&self, x: f32, y: f32) -> Point {
        Point::new(self.plot.x + x * self.plot.width, self.plot.y + y * self.plot.height)
    }

    /// The fine outline of the body.
    fn edge(&mut self, from: [f32; 2], to: [f32; 2]) {
        self.line(from, to, self.style.faces.body.edge, self.style.surfaces.text_dim);
    }

    /// A connected outline. Neighbouring strokes share their round ends.
    fn path(&mut self, points: &[[f32; 2]]) {
        for pair in points.windows(2) {
            self.edge(pair[0], pair[1]);
        }
    }

    /// A round-ended length of tube.
    fn line(&mut self, [x, y]: [f32; 2], [u, v]: [f32; 2], width: f32, colour: Color) {
        self.shapes.push(segment(self.at(x, y), self.at(u, v), width, colour));
    }

    /// A hole in the tube or a turn of the horn.
    fn ring(&mut self, x: f32, y: f32, radius: f32) {
        self.shapes.push(dot(
            self.at(x, y),
            radius,
            Color::TRANSPARENT,
            self.style.surfaces.text_dim,
            self.style.faces.body.edge,
        ));
    }

    /// The lip of a bell, flaring towards the right.
    fn bell(&mut self, x: f32, y: f32, half: f32) {
        for side in [-1.0, 1.0] {
            self.edge([x - 0.16, y + 0.055 * side], [x - 0.06, y + half * 0.52 * side]);
            self.edge([x - 0.06, y + half * 0.52 * side], [x, y + half * side]);
        }
        self.edge([x, y - half], [x, y + half]);
    }

    /// A row of tone holes. The number distinguishes a short and a long
    /// tube. The picture does not claim to show a fingering.
    fn holes(&mut self, start: f32, end: f32, y: f32, count: usize) {
        for i in 0..count {
            self.ring(
                start + (end - start) * i as f32 / (count - 1) as f32,
                y,
                self.style.faces.body.bead,
            );
        }
    }

    /// The ocarina has a hollow vessel in place of a long tube.
    fn vessel(&mut self) {
        self.edge([0.16, 0.34], [0.38, 0.42]);
        self.edge([0.16, 0.44], [0.32, 0.60]);
        let points = [
            [0.38, 0.42],
            [0.49, 0.31],
            [0.66, 0.30],
            [0.82, 0.41],
            [0.95, 0.61],
            [0.79, 0.77],
            [0.58, 0.85],
            [0.40, 0.79],
            [0.32, 0.60],
        ];
        for pair in points.windows(2) {
            self.edge(pair[0], pair[1]);
        }
        self.holes(0.42, 0.73, 0.64, 4);
        self.ring(0.60, 0.47, self.style.faces.body.hold);
    }

    /// The flaring cone of an oboe, or a straight or bent clarinet.
    fn reed_tube(&mut self, kind: WindKind, full: bool) {
        let single = kind != WindKind::Oboe;
        let bass = kind == WindKind::BassClarinet;
        let start = if bass { 0.44 } else { 0.34 };
        let y = if bass { 0.66 } else { 0.56 };
        if bass {
            self.edge([0.34, 0.47], [start, 0.60]);
            self.edge([0.34, 0.57], [start, 0.72]);
        }
        for side in [-1.0, 1.0] {
            self.edge(
                [start, y + side * if single { 0.06 } else { 0.028 }],
                [0.77, y + side * 0.055],
            );
        }
        self.bell(0.93, y, if single { 0.18 } else { 0.12 });
        if full {
            self.holes(start + 0.04, 0.72, y, if bass { 4 } else { 6 });
        }
    }

    /// Air left on the vertical scale and sounding length on the
    /// horizontal one. Mouth pressure sets the brightness of the latter.
    fn air(&mut self, live: &BodyLive, length: f32) {
        let used = live.moves.unwrap_or_default().clamp(0.0, 1.0);
        let width = self.style.faces.body.line;
        let pressure = live.swing.clamp(0.0, 1.0);
        self.line(
            [0.05, 0.89],
            [0.05, 0.28 + 0.61 * used],
            width * 2.0,
            self.style.signal(SignalRole::Phase),
        );
        if pressure > 0.0 {
            let start = [0.15, 0.94];
            let end = [0.15 + 0.82 * length.clamp(0.0, 1.0), 0.94];
            self.line(
                start,
                end,
                width * (1.0 + pressure * 2.0),
                self.style.body_glow(pressure),
            );
            self.line(
                start,
                end,
                width * pressure.sqrt(),
                self.style.signal(SignalRole::Audio),
            );
        }
    }

    /// The opening or a player's hand. These movements are drawn even at rest.
    fn hand(&mut self, from: [f32; 2], to: [f32; 2]) {
        self.line(from, to, self.style.faces.body.line, self.style.surfaces.text);
    }
}

/// The fixed outline, in the tile. The air scale and sounding length
/// stay in place as the player moves.
pub(super) fn build(plot: Rect, kind: WindKind, full: bool, style: &Style, shapes: &mut Vec<Shape>) {
    use WindKind::*;
    let mut pen = Drawing { plot, style, shapes };
    pen.edge([0.05, 0.28], [0.05, 0.89]);
    pen.edge([0.15, 0.94], [0.97, 0.94]);
    if full {
        for y in [0.28, 0.585, 0.89] {
            pen.edge([0.025, y], [0.075, y]);
        }
    }
    match kind {
        Trumpet => pen.trumpet(full),
        Tuba => pen.tuba(full),
        SopranoSax | AltoSax | TenorSax | BaritoneSax => pen.saxophone(kind, full),
        Horn => {
            for r in [0.17, 0.26, 0.35] {
                pen.ring(0.43, 0.49, r * plot.height.min(plot.width * 0.47));
            }
            pen.edge([0.16, 0.39], [0.43, 0.14]);
            pen.edge([0.15, 0.33], [0.17, 0.45]);
            pen.edge([0.46, 0.65], [0.70, 0.61]);
            pen.edge([0.46, 0.80], [0.70, 0.72]);
            pen.bell(0.86, 0.665, 0.21);
        }
        Trombone => {
            pen.edge([0.16, 0.29], [0.16, 0.59]);
            pen.edge([0.16, 0.29], [0.43, 0.29]);
            pen.edge([0.16, 0.40], [0.43, 0.40]);
            pen.bell(0.59, 0.345, 0.15);
            pen.edge([0.23, 0.59], [0.23, 0.78]);
        }
        PanFlute => {
            for i in 0..8 {
                let x = 0.20 + i as f32 * 0.095;
                let foot = 0.85 - i as f32 * 0.048;
                pen.edge([x, 0.37], [x, foot]);
                pen.edge([x, foot], [x + 0.07, foot]);
                pen.edge([x + 0.07, foot], [x + 0.07, 0.37]);
            }
        }
        Ocarina => pen.vessel(),
        Bassoon => {
            pen.edge([0.16, 0.37], [0.27, 0.32]);
            pen.edge([0.27, 0.32], [0.44, 0.48]);
            for y in [0.48, 0.61, 0.75] {
                pen.edge([0.31, y], [0.92, y]);
            }
            pen.edge([0.92, 0.48], [0.92, 0.75]);
            pen.edge([0.31, 0.61], [0.23, 0.56]);
            pen.edge([0.31, 0.75], [0.23, 0.80]);
            pen.holes(0.60, 0.84, 0.545, 4);
        }
        Flute | Piccolo | Recorder | Duduk => {
            let end = if kind == Piccolo { 0.80 } else { 0.96 };
            let start = if matches!(kind, Recorder | Duduk) { 0.30 } else { 0.16 };
            for y in [0.50, 0.71] {
                pen.edge([start, y], [end, y]);
            }
            pen.edge([end, 0.50], [end, 0.71]);
            pen.edge([start, 0.50], [start, 0.71]);
            if matches!(kind, Recorder | Duduk) {
                pen.edge([0.15, 0.54], [start, 0.50]);
                pen.edge([0.15, 0.66], [start, 0.71]);
            } else {
                pen.ring(0.28, 0.605, style.faces.body.hold);
            }
            if full {
                pen.holes(0.44, end - 0.05, 0.605, if kind == Piccolo { 4 } else { 6 });
            }
        }
        Clarinet | BassClarinet | Oboe => pen.reed_tube(kind, full),
    }
}

/// The breath gauge, the sounding length and the part that moves. Drawing
/// them separately keeps a pressure change out of the cached tile.
pub(super) fn marks(plot: Rect, kind: WindKind, place: f32, live: &BodyLive, style: &Style) -> Vec<Shape> {
    use WindKind::*;
    let mut shapes = Vec::new();
    let mut pen = Drawing {
        plot,
        style,
        shapes: &mut shapes,
    };
    let voice = live.wind.unwrap_or(WindLive {
        movement: place,
        length: 0.0,
    });
    let action = voice.movement.clamp(0.0, 1.0);
    pen.air(live, voice.length);
    match kind {
        Trumpet => pen.piston(action),
        Tuba => pen.slur(action),
        SopranoSax | AltoSax | TenorSax | BaritoneSax => pen.mouthpiece(kind, action),
        Horn => {
            // Leave room for the wrist even with the bell fully open.
            let x = 0.92 - 0.15 * action;
            pen.hand([x, 0.60], [x, 0.73]);
            pen.hand([x, 0.73], [x + 0.05, 0.78]);
        }
        Trombone => {
            let x = 0.52 + 0.44 * action;
            for y in [0.59, 0.78] {
                pen.hand([0.16, y], [x, y]);
            }
            pen.hand([x, 0.59], [x, 0.78]);
            pen.hand([x - 0.25, 0.59], [x - 0.25, 0.78]);
        }
        Clarinet | BassClarinet | Oboe => {
            let y = if kind == BassClarinet { 0.52 } else { 0.56 };
            let top = if kind == Oboe { y - 0.23 * action } else { y - 0.06 };
            pen.hand([0.15, top], [0.34, y - 0.05]);
            let lower = if kind == Oboe {
                y + 0.23 * action
            } else {
                top + 0.46 * action
            };
            pen.hand([0.15, lower], [0.34, y + 0.05]);
        }
        Flute | Piccolo => {
            let x = if kind == Flute { 0.16 + 0.16 * action } else { 0.22 };
            let spread = if kind == Piccolo { 0.08 * (1.0 - action) } else { 0.025 };
            for side in [-1.0, 1.0] {
                pen.hand([x + side * spread, 0.19], [0.30 + side * spread * 0.4, 0.50]);
            }
        }
        Recorder | Duduk | Ocarina => {
            let (x, y, open) = match kind {
                Ocarina => (0.6, 0.47, 1.0 - action),
                Duduk => (0.44, 0.605, 1.0 - action),
                _ => (0.44, 0.605, action),
            };
            let tip = y - 0.24 * open;
            pen.hand([x - 0.045, tip - 0.18], [x, tip]);
            pen.shapes.push(dot(
                pen.at(x, tip),
                style.faces.body.hold,
                style.surfaces.text,
                Color::TRANSPARENT,
                0.0,
            ));
        }
        Bassoon => {
            pen.hand([0.55, 0.48], [0.43, 0.48 - 0.19 * action]);
        }
        PanFlute => {
            let x = 0.26 - 0.08 * action;
            pen.hand([x, 0.12], [0.27, 0.37]);
            pen.hand([x + 0.08, 0.12], [0.35, 0.37]);
        }
    }
    shapes
}
