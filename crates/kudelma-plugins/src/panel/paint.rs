//! CPU drawing for native instrument windows. A density of two uses
//! the original artwork, double-size glyphs and twice the drawing resolution.
use super::{Snapshot, layout::*};
use crate::{FIRST, state::*};
#[cfg(feature = "patch-player")]
mod player;
#[cfg(feature = "patch-player")]
pub(super) use player::{draw, draw_browser};
use std::fmt::Write;

type Color = u32;
const IVORY: Color = 0xfff8ea;
const GOLD: Color = 0xf0c782;
const GREY: Color = 0xc3cfcc;
const RAIL: Color = 0x53605d;
const DARK: Color = 0x101719;
const BRONZE: Color = 0xa18455;
const OPAQUE: Color = 0xff000000;
#[cfg(not(feature = "patch-player"))]
const ART: usize = (WIDTH * HERO * 4 * 3) as usize;
#[cfg(not(feature = "patch-player"))]
static GRAND: &[u8; ART] = include_bytes!(concat!(env!("OUT_DIR"), "/grand.rgb"));
#[cfg(not(feature = "patch-player"))]
static UPRIGHT: &[u8; ART] = include_bytes!(concat!(env!("OUT_DIR"), "/upright.rgb"));

/// Offset into the alpha mask, bearings, dimensions and unrounded advance.
#[derive(Clone, Copy)]
struct Glyph(usize, i32, i32, i32, i32, f32);

/// The five sizes in the two font atlases from build.rs.
#[derive(Clone, Copy)]
enum Face {
    Tiny,
    Small,
    Normal,
    Brand,
    Title,
}
use Face::*;

static GLYPHS: [[Glyph; 319]; 10] = include!(concat!(env!("OUT_DIR"), "/glyphs.rs"));
static INK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ink.bin"));

/// Blend red and blue in parallel, then green. The weights always sum to 256.
fn mix(a: Color, b: Color, portion: f64) -> Color {
    let u = (portion.clamp(0., 1.) * 256.) as u32;
    let blend = |mask: u32| (((a & mask) * (256 - u) + (b & mask) * u) >> 8) & mask;
    blend(0xff00ff) | blend(0x00ff00)
}

/// Use concert note names with C4 for MIDI 60.
pub(super) fn note_name(n: usize) -> String {
    let name = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][n % 12];
    format!("{name}{}", n / 12 - 1)
}

/// One top-down surface. Geometry uses logical units and dot uses physical pixels.
struct Painter<'a> {
    pixels: &'a mut [Color],
    scale: i32,
}

impl Painter<'_> {
    /// At 1x each pixel averages one 2 by 2 square of the original RGB image.
    #[cfg(not(feature = "patch-player"))]
    fn artwork(&mut self, data: &[u8; ART]) {
        if self.scale == 2 {
            for (dst, &[r, g, b]) in self.pixels.iter_mut().zip(data.as_chunks::<3>().0) {
                *dst = Color::from_be_bytes([255, r, g, b]);
            }
        } else {
            const ROW: usize = WIDTH as usize * 6;
            for (dst, rows) in self
                .pixels
                .as_chunks_mut::<{ WIDTH as usize }>()
                .0
                .iter_mut()
                .zip(data.as_chunks::<{ 2 * ROW }>().0)
            {
                for (i, pixel) in dst.iter_mut().enumerate() {
                    let channel = |x: usize| {
                        let j = 6 * i + x;
                        let pair = |j| u32::from(rows[j]) + u32::from(rows[j + 3]);
                        ((pair(j) + pair(j + ROW) + 2) / 4) as u8
                    };
                    *pixel = Color::from_be_bytes([255, channel(0), channel(1), channel(2)]);
                }
            }
        }
    }

    /// The alpha byte is opaque for 32-bit X11 visuals. Other displays ignore it.
    fn dot(&mut self, x: i32, y: i32, color: Color, alpha: f64) {
        let w = WIDTH * self.scale;
        if x < 0 || x >= w || y < 0 || y >= HEIGHT * self.scale || alpha <= 0. {
            return;
        }
        let pixel = &mut self.pixels[(y * w + x) as usize];
        *pixel = OPAQUE | if alpha >= 1. { color } else { mix(*pixel, color, alpha) };
    }

    /// Fill a rounded rectangle with a vertical wash.
    fn fill(&mut self, r: Rect, a: Color, b: Color, radius: i32, alpha: f64) {
        let s = self.scale;
        let (w, h, radius) = (r.w * s, r.h * s, f64::from(radius * s));
        for j in 0..h {
            let color = mix(a, b, f64::from(j) / f64::from((h - 1).max(1)));
            let dy = radius - f64::from(j.min(h - 1 - j)) - 0.5;
            for i in 0..w {
                let dx = radius - f64::from(i.min(w - 1 - i)) - 0.5;
                let coverage = if dx > 0. && dy > 0. {
                    (radius + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0., 1.)
                } else {
                    1.
                };
                self.dot(r.x * s + i, r.y * s + j, color, alpha * coverage);
            }
        }
    }

    /// Atlas order in build.rs skips control codes. Unknown characters
    /// take one replacement glyph each, regardless of their UTF-8 length.
    fn glyph(&self, face: Face, ch: char) -> Glyph {
        let index = match ch {
            ' '..='~' => ch as usize - 32,
            '\u{a0}'..='\u{17f}' => ch as usize - 160 + 95,
            '‘' | '’' => '\'' as usize - 32,
            '“' | '”' => '"' as usize - 32,
            '–' | '—' => '-' as usize - 32,
            _ => '?' as usize - 32,
        };
        GLYPHS[face as usize + (self.scale as usize - 1) * 5][index]
    }

    /// Centre from the advances before rounding any glyph to its pixel grid.
    fn text(&mut self, label: &str, x: i32, baseline: i32, face: Face, color: Color, centre: bool) {
        let mut pen = (x * self.scale) as f32;
        if centre {
            for ch in label.chars() {
                pen -= self.glyph(face, ch).5 / 2.;
            }
        }
        for ch in label.chars() {
            let Glyph(mut offset, left, top, w, h, advance) = self.glyph(face, ch);
            let x = pen.round() as i32 + left;
            for j in 0..h {
                for i in 0..w {
                    self.dot(
                        x + i,
                        baseline * self.scale - top + j,
                        color,
                        f64::from(INK[offset]) / 255.,
                    );
                    offset += 1;
                }
            }
            pen += advance;
        }
    }

    /// Draw the four turns of the Kudelma mark.
    fn mark(&mut self) {
        let s = self.scale;
        let weight = f64::from(s);
        for py in 20 * s..42 * s {
            for px in 26 * s..59 * s {
                let (i, j) = (f64::from(px) / weight, f64::from(py) / weight);
                let mut d: f64 = 10.;
                let mut from: f64 = 33.;
                for (k, y) in [29., 36., 25., 33.].into_iter().enumerate() {
                    let x = 28. + k as f64 * 7.;
                    let dy = j - j.clamp(from.min(y), from.max(y));
                    d = d.min((i - x).hypot(dy));
                    if (k % 2 == 0) == (j <= y) || j == y {
                        d = d.min(((i - x - 3.5).hypot(j - y) - 3.5).abs());
                    }
                    from = y;
                }
                d = d.min((i - 56.).hypot(j - j.clamp(29., 33.)));
                self.dot(px, py, GOLD, (1.3 - d) * weight + 0.5);
            }
        }
    }

    /// The brass rim and pointer use one sweep, from 138 to 402 degrees.
    fn dial(&mut self, x: i32, y: i32, value: f64, selected: bool) {
        let angle = (138. + 264. * value).to_radians();
        let (dy, dx) = angle.sin_cos();
        let s = self.scale;
        let scale = f64::from(s);
        let edge = |distance: f64| (distance - 0.5) * scale + 0.5;
        for py in -33 * s..=33 * s {
            for px in -33 * s..=33 * s {
                let (i, j) = (f64::from(px) / scale, f64::from(py) / scale);
                let r = (i * i + j * j).sqrt();
                if r > 33. {
                    continue;
                }
                let (a, b) = (x * s + px, y * s + py);
                if r > 29. {
                    let mut theta = j.atan2(i);
                    if theta < std::f64::consts::FRAC_PI_2 {
                        theta += std::f64::consts::TAU;
                    }
                    if (138f64.to_radians()..=402f64.to_radians()).contains(&theta) {
                        self.dot(
                            a,
                            b,
                            if theta <= angle { GOLD } else { RAIL },
                            edge(1.55 - (r - 31.).abs()),
                        );
                    }
                } else {
                    let shine = 0.5 + (i + j) / 74.;
                    self.dot(a, b + s, 0x070b0c, edge(28.5 - r));
                    let rim = if selected {
                        IVORY
                    } else {
                        mix(0xffdb9a, 0x594325, shine)
                    };
                    self.dot(a, b, rim, edge(27.1 - r));
                    self.dot(a, b, mix(0x54605f, 0x101314, shine), edge(25.3 - r));
                    let d = (i * dx + j * dy).clamp(14., 22.);
                    self.dot(a, b, 0xffdc9d, edge(1.65 - (i - dx * d).hypot(j - dy * d)));
                }
            }
        }
    }

    /// The focus outline is independent of the selected value.
    fn button(&mut self, r: Rect, label: &str, active: bool, selected: bool) {
        let border = if selected {
            IVORY
        } else if active {
            BRONZE
        } else {
            RAIL
        };
        self.fill(r, border, border, 6, 1.);
        let base = if active { 0x39362b } else { 0x151d1d };
        self.fill(rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2), base, base, 5, 1.);
        self.text(
            label,
            r.x + r.w / 2,
            r.y + r.h / 2 + 5,
            Small,
            if active { GOLD } else { IVORY },
            true,
        );
    }

    /// Show saved travel and the live MIDI position separately.
    #[cfg(not(feature = "patch-player"))]
    fn pedal(&mut self, y: i32, value: f64, live: f32, label: &str, percent: &str, selected: bool) {
        let x = PEDAL_START;
        self.text(label, x, y + 17, Normal, if selected { GOLD } else { IVORY }, false);
        self.text(percent, x + TRAVEL - 15, y + 17, Small, GOLD, true);
        let top = y + 33;
        self.fill(rect(x, top, TRAVEL, 3), RAIL, RAIL, 1, 1.);
        let pos = (value * f64::from(TRAVEL)).round() as i32;
        self.fill(rect(x, top, pos, 3), GOLD, BRONZE, 1, 1.);
        self.fill(rect(x + pos - 6, top - 5, 12, 12), 0xffda9b, 0xe7b56f, 6, 1.);
        if live > 0. {
            let line = (live * TRAVEL as f32).round() as i32;
            self.fill(rect(x + line - 1, top - 8, 3, 19), IVORY, IVORY, 1, 1.);
        }
    }

    /// Pressed white keys shorten towards the back rail.
    fn white_key(&mut self, n: usize, mut r: Rect, held: bool) {
        if held {
            r.h -= 3;
        }
        r.w -= 1;
        let color = |down, up| if held { down } else { up };
        self.fill(r, color(0x996421, 0xb9ae95), color(0x996421, 0x958870), 2, 1.);
        self.fill(
            rect(r.x, r.y, r.w, r.h - 4),
            color(0xebbf75, 0xe1d8c6),
            color(0xf1ba60, 0xe5dcc7),
            2,
            1.,
        );
        self.fill(
            rect(r.x + 1, r.y, r.w - 2, r.h - 5),
            color(0xffda8c, 0xfffdf4),
            color(0xf3b568, 0xf5f0e2),
            2,
            1.,
        );
        if n.is_multiple_of(12) {
            self.text(&note_name(n), r.x + r.w / 2, r.y + r.h - 11, Tiny, 0x736855, true);
        }
    }

    /// Raised black keys cast a narrow shadow on their neighbours.
    fn black_key(&mut self, mut r: Rect, held: bool) {
        if held {
            r.h -= 2;
        }
        self.fill(rect(r.x - 1, r.y, r.w + 3, r.h + 3), 0, 0, 3, 0.24);
        self.fill(r, 0x070809, 0x050607, 2, 1.);
        let (a, b) = if held {
            (0x734728, 0xe9b469)
        } else {
            (0x393d3f, 0x242729)
        };
        self.fill(rect(r.x + 1, r.y, r.w - 2, r.h - 5), a, b, 1, 1.);
        if !held {
            self.fill(rect(r.x + 2, r.y, r.w - 4, r.h - 6), 0x232527, 0x101215, 1, 1.);
        }
        self.fill(
            rect(r.x + 1, r.y + r.h - 6, r.w - 2, 2),
            if held { GOLD } else { 0x555758 },
            0x212324,
            0,
            1.,
        );
    }

    /// Draw each control in its hit area, including focus and live pedal travel.
    #[cfg(not(feature = "patch-player"))]
    fn controls(&mut self, frame: &Snapshot) {
        let v = &frame.values;
        let upright = v[MODEL] >= 0.5;
        self.fill(rect(0, HERO, WIDTH, 130), 0x242d2d, 0x171f20, 0, 1.);
        self.fill(rect(0, HERO, WIDTH, 1), BRONZE, BRONZE, 0, 1.);
        self.fill(rect(592, 178, 1, 92), RAIL, RAIL, 0, 1.);
        for (i, (r, control)) in CONTROLS.into_iter().enumerate() {
            let focused = frame.focus == Some(i);
            match control {
                Control::Select(id, second, label) => self.button(r, label, (v[id] >= 0.5) == second, focused),
                Control::Reset => self.button(r, "Reset", false, focused),
                Control::Silence => self.button(r, "Silence", false, focused),
                Control::Bypass => self.button(r, "Bypass", v[BYPASS] >= 0.5, focused),
                Control::Slider(id) => {
                    let name = NAMES[id].to_str().expect("ASCII control names");
                    let percent = format!("{}%", (100. * v[id]).round() as i32);
                    if matches!(id, DAMPER | SOFT) {
                        let label = if id == SOFT && !upright { "Una corda" } else { name };
                        self.pedal(
                            r.y,
                            v[id],
                            frame.pedals[usize::from(id == SOFT)],
                            label,
                            &percent,
                            focused,
                        );
                    } else {
                        let x = r.x + r.w / 2;
                        self.dial(x, 208, v[id], focused);
                        self.text(&percent, x, 248, Small, GOLD, true);
                        self.text(name, x, 267, Normal, IVORY, true);
                    }
                }
            }
        }
    }

    /// White keys sit behind the black keys and a short shadow from the case.
    fn keyboard(&mut self, frame: &Snapshot) {
        self.fill(rect(0, 288, WIDTH, HEIGHT - 288), DARK, DARK, 0, 1.);
        self.fill(rect(EDGE, 288, WIDTH - 2 * EDGE, 3), GOLD, 0x2f1512, 0, 1.);
        self.fill(rect(EDGE, 291, WIDTH - 2 * EDGE, 5), 0xa12434, 0x520611, 0, 1.);
        for (i, &r) in KEYS.iter().enumerate() {
            let n = FIRST + i;
            if !black(n) {
                self.white_key(n, r, frame.held[i]);
            }
        }
        for (i, &r) in KEYS.iter().enumerate() {
            if black(FIRST + i) {
                self.black_key(r, frame.held[i]);
            }
        }
        for i in 0..16 {
            self.fill(
                rect(EDGE, KEY_TOP + i, WIDTH - EDGE * 2, 1),
                0,
                0,
                0,
                f64::from(16 - i) / 32.,
            );
        }
    }

    /// Show held notes and sostenuto, or the playing hint when the keys are up.
    fn status(&mut self, frame: &Snapshot) {
        let mut notes = String::new();
        let mut down = 0;
        for (i, held) in frame.held.iter().enumerate() {
            if *held {
                down += 1;
                if down <= 10 {
                    let _ = write!(notes, "{}   ", note_name(FIRST + i));
                }
            }
        }
        if down > 10 {
            notes = format!("{down} keys down");
        }
        if frame.pedals[2] >= 0.5 {
            notes.insert_str(0, "Sostenuto   ");
        }
        if frame.values[BYPASS] >= 0.5 {
            notes = "Bypassed   /   Press Bypass to play again".into();
        }
        if notes.is_empty() {
            self.text(
                "Play near the front of a key for a stronger strike",
                17,
                450,
                Small,
                GREY,
                false,
            );
        } else {
            self.text(&notes, 17, 450, Small, GOLD, false);
        }
        self.text(
            "Shift for fine control   /   Double-click to reset",
            552,
            450,
            Small,
            GREY,
            false,
        );
    }
}

/// Paint the art, controls and 88 keys in their stacking order.
#[cfg(not(feature = "patch-player"))]
pub(super) fn draw(pixels: &mut [Color], frame: &Snapshot) {
    let mut p = Painter {
        pixels,
        scale: frame.density,
    };
    let upright = frame.values[MODEL] >= 0.5;
    p.artwork(if upright { UPRIGHT } else { GRAND });
    p.mark();
    p.text("Kudelma", 65, 37, Brand, IVORY, false);
    p.text(
        if upright { "Upright Piano" } else { "Concert Grand" },
        24,
        88,
        Title,
        IVORY,
        false,
    );
    p.controls(frame);
    p.keyboard(frame);
    p.status(frame);
}
