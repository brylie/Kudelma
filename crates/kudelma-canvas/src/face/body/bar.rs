//! A struck bar seen from the side, with the arch cut under it, what stands
//! under it, and the mallet on it (module-faces.md, The body form, A struck
//! bar).

use super::{BodyLive, BodyPicture, CORD, FaceLayout, free_bar};
use crate::face::{WELL_PADDING, chain, mallet};
use kudelma_style::{SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// How a bar looks. Mirrors `kudelma_core::StruckBar`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StruckBar {
    /// Its length, in percent of the plot.
    pub long: u8,
    /// Its thickness at its ends, in percent of the plot's height.
    pub thick: u8,
    /// How much of its thickness is cut away under its middle, in percent.
    pub arch: u8,
    /// Whether it is wood, and not metal.
    pub wood: bool,
    /// What stands under it.
    pub under: UnderBar,
}

/// What stands under a struck bar. Mirrors `kudelma_core::UnderBar`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UnderBar {
    /// Nothing.
    #[default]
    Nothing,
    /// A wooden box, as long as the bar.
    Box,
    /// A tube, open at its top, with a disc in it.
    Tube {
        /// Its width, in percent of the plot's.
        wide: u8,
        /// How far the disc leaves it open, in percent.
        open: u8,
        /// Whether a shaft turns the disc.
        shaft: bool,
    },
}

/// Where a bar's middle line lies, down from the plot's top, as a share of its
/// height: under the middle, so the mallet has its room above.
pub(super) const LINE: f32 = 0.58;

/// The widest swing, from the bar's edges, as a share of the plot's height.
const REACH: f32 = 0.26;

/// Where the arch starts and ends, as shares of the bar's length.
const ARCH: [f32; 2] = [0.2, 0.8];

/// How full the arch is: under 1 it rises fast and is long and flat at its
/// top.
const FULL: f32 = 0.7;

/// Pieces along the bar, enough for the arch's edge to look like a curve.
const PIECES: usize = 80;

/// From the bar to what stands under it, as a share of the plot's height.
const APART: f32 = 0.1;

/// How far a tube's disc and its shaft lie below its top, and how far the
/// shaft reaches past its sides, as shares of the plot's height.
const DISC: [f32; 2] = [0.08, 0.18];

/// How tall the open disc stands beside how wide the shut one lies: it is seen
/// a little from the side.
const DISC_TALL: f32 = 0.55;

/// Half a support's foot and its height, as shares of the plot's height.
const SUPPORT: [f32; 2] = [0.05, 0.08];

/// A bar's place in the well.
#[derive(Debug, Clone, Copy)]
struct Lying {
    /// Its box, before the arch is cut.
    rect: Rect,
    /// How deep the arch is in its middle, in px.
    cut: f32,
}

impl Lying {
    /// Where `look`'s bar lies in `plot`.
    fn of(plot: Rect, look: StruckBar) -> Self {
        let share = |percent: u8| f32::from(percent.min(100)) / 100.0;
        let size = Size::new(plot.width * share(look.long), plot.height * share(look.thick));
        let corner = Point::new(
            plot.x + (plot.width - size.width) * 0.5,
            plot.y + plot.height * LINE - size.height * 0.5,
        );
        Self {
            rect: Rect::new(corner, size),
            cut: size.height * share(look.arch),
        }
    }

    /// The place `t` of the way along it.
    fn x(self, t: f32) -> f32 {
        self.rect.x + self.rect.width * t
    }

    /// Its lower edge at `t` of the way along it.
    fn under(self, t: f32) -> f32 {
        let [from, to] = ARCH;
        let way = ((t - from) / (to - from)).clamp(0.0, 1.0);
        self.rect.y + self.rect.height - self.cut * (std::f32::consts::PI * way).sin().max(0.0).powf(FULL)
    }
}

/// How far across the plot `share` of a bar is, from its left end at 0 to its
/// right end at 1.
pub(super) fn across(look: StruckBar, share: f32) -> f32 {
    0.5 + (share - 0.5) * f32::from(look.long.min(100)) / 100.0
}

/// The bar at rest with what stands under it. `full` is false at the reduced
/// zoom step, where the holds, the disc, and the mallet are left out.
pub(super) fn build(
    layout: &FaceLayout,
    (picture, look): (&BodyPicture, StruckBar),
    full: bool,
    style: &Style,
    shapes: &mut Vec<Shape>,
) {
    let lying = Lying::of(layout.plot, look);
    let floor = layout.area.y + layout.area.height - WELL_PADDING;
    let top = lying.rect.y + lying.rect.height + layout.plot.height * APART;
    let stick = style.faces.body.stick;
    let dim = style.surfaces.text_dim;
    match look.under {
        UnderBar::Nothing => {}
        UnderBar::Box => shapes.push(Shape::new(
            Rect::new(
                Point::new(lying.rect.x, top),
                Size::new(lying.rect.width, (floor - top).max(0.0)),
            ),
            stick,
            Color::TRANSPARENT,
            dim,
            stick,
        )),
        UnderBar::Tube { wide, open, shaft } => {
            let tube = tube(layout.plot, wide, top, floor);
            let [left, right] = [tube.x, tube.x + tube.width];
            let corners = [(left, top), (left, floor), (right, floor), (right, top)].map(|(x, y)| Point::new(x, y));
            shapes.extend(
                corners
                    .windows(2)
                    .map(|pair| chain::segment(pair[0], pair[1], stick, dim)),
            );
            if full && shaft {
                let [_, past] = DISC;
                let [from, to] = shaft_ends(layout.plot, tube, past);
                shapes.push(chain::segment(from, to, style.faces.body.edge, dim));
            }
            if full && (shaft || open < 100) {
                let [from, to] = disc(layout.plot, tube, open);
                shapes.push(chain::segment(from, to, stick, style.surfaces.text));
            }
        }
    }
    bar(layout, (picture, look), full, style, shapes);
}

/// The tube `wide` percent of `plot` across, from `top` down to `floor`.
fn tube(plot: Rect, wide: u8, top: f32, floor: f32) -> Rect {
    let width = plot.width * f32::from(wide.min(100)) / 100.0;
    Rect::new(
        Point::new(plot.x + (plot.width - width) * 0.5, top),
        Size::new(width, (floor - top).max(0.0)),
    )
}

/// The ends of the shaft through `tube`, `past` its sides.
fn shaft_ends(plot: Rect, tube: Rect, past: f32) -> [Point; 2] {
    let y = tube.y + plot.height * DISC[0];
    let past = plot.height * past;
    [tube.x - past, tube.x + tube.width + past].map(|x| Point::new(x, y))
}

/// The ends of the disc in `tube`: upright when it is all `open`, and flat,
/// from side to side, when it is shut.
fn disc(plot: Rect, tube: Rect, open: u8) -> [Point; 2] {
    let (up, along) = (f32::from(open.min(100)) / 100.0 * std::f32::consts::FRAC_PI_2).sin_cos();
    // It keeps clear of the tube's sides.
    let half = tube.width * 0.42;
    let middle = Point::new(tube.x + tube.width * 0.5, tube.y + plot.height * DISC[0]);
    [-1.0, 1.0].map(|side: f32| Point::new(middle.x + side * half * along, middle.y - side * half * DISC_TALL * up))
}

/// The mallet, the bar over it, and what holds the bar: the part that the
/// overlay draws again over a swing.
fn bar(
    layout: &FaceLayout,
    (picture, look): (&BodyPicture, StruckBar),
    full: bool,
    style: &Style,
    shapes: &mut Vec<Shape>,
) {
    let lying = Lying::of(layout.plot, look);
    let Rect { x, y, width, height } = lying.rect;
    // Under the bar, whose top edge cuts a soft head flat.
    if let Some(hardness) = picture.hardness.filter(|_| full) {
        let at = Point::new(lying.x(picture.place), y);
        shapes.extend(mallet::resting(layout, at, height, (hardness, true), style));
    }
    let body = &style.faces.body;
    let text = style.surfaces.text;
    let fill = if look.wood { body.wood } else { text };
    let step = 1.0 / PIECES as f32;
    // Each piece reaches under the next, so no seam shows between them. An
    // opaque colour hides that.
    shapes.extend((0..PIECES).map(|n| {
        let t = n as f32 * step;
        let under = lying.under(t).min(lying.under(t + step));
        let wide = if n + 1 < PIECES { 2.0 } else { 1.0 };
        plain(
            Point::new(lying.x(t), y),
            Size::new(width * step * wide, under - y),
            fill,
        )
    }));
    let edge = |from: Point, to: Point| chain::segment(from, to, body.edge, text);
    let (right, bottom) = (x + width, y + height);
    shapes.push(edge(Point::new(x, y), Point::new(right, y)));
    for end in [x, right] {
        shapes.push(edge(Point::new(end, y), Point::new(end, bottom)));
    }
    let at = |n: usize| {
        let t = n as f32 * step;
        Point::new(lying.x(t), lying.under(t))
    };
    // The flat parts are one line each: round caps along a straight edge would
    // show as teeth.
    let mut from = at(0);
    for n in 1..=PIECES {
        let to = at(n);
        if n == PIECES || at(n + 1).y != from.y || to.y != from.y {
            shapes.push(edge(from, to));
            from = to;
        }
    }
    if !full {
        return;
    }
    let dim = style.surfaces.text_dim;
    for t in [CORD, 1.0 - CORD] {
        if let UnderBar::Tube { .. } = look.under {
            // A cord goes through it: a hole, inside the thinnest bar.
            let radius = body.hold.min(height * 0.3);
            let middle = Point::new(lying.x(t), y + height * 0.5);
            shapes.push(chain::dot(
                middle,
                radius,
                style.surfaces.face_well,
                dim,
                body.edge * 0.5,
            ));
        } else {
            // Two short lines that meet under the bar.
            let [half, tall] = SUPPORT.map(|share| share * layout.plot.height);
            let tip = Point::new(lying.x(t), bottom + body.stick);
            shapes.extend(
                [-half, half].map(|by| chain::segment(Point::new(tip.x + by, tip.y + tall), tip, body.stick, dim)),
            );
        }
    }
}

/// A square-cornered area in `fill`.
fn plain(corner: Point, size: Size, fill: Color) -> Shape {
    Shape::new(Rect::new(corner, size), 0.0, fill, Color::TRANSPARENT, 0.0)
}

/// The overlay's shapes of a bar: the disc at the place it plays now, dashed,
/// and while the bar swings its band, from its upper and its lower edge, with
/// the bar over it.
pub(super) fn marks(
    layout: &FaceLayout,
    (picture, look): (&BodyPicture, StruckBar),
    live: &BodyLive,
    full: bool,
    style: &Style,
) -> Vec<Shape> {
    let mut shapes = Vec::new();
    let lying = Lying::of(layout.plot, look);
    if let (UnderBar::Tube { wide, .. }, Some(open), true) = (look.under, live.open, full) {
        let floor = layout.area.y + layout.area.height - WELL_PADDING;
        let top = lying.rect.y + lying.rect.height + layout.plot.height * APART;
        let ends = disc(layout.plot, tube(layout.plot, wide, top, floor), open);
        let line = style.canvas.controls.live_shape_line;
        shapes.extend(
            crate::controls::live_dashes(&ends, style)
                .into_iter()
                .map(|(from, to)| chain::segment(from, to, line, style.roles.assignment)),
        );
    }
    let reach = layout.plot.height * REACH * live.swing.clamp(0.0, 1.0);
    // A swing thinner than the bar's edge is hidden by it.
    if reach.is_nan() || reach < style.faces.body.edge * 0.5 {
        return shapes;
    }
    let step = 1.0 / PIECES as f32;
    let ends = |n: usize| {
        let t = n as f32 * step;
        let by = reach * free_bar(t).abs();
        [lying.rect.y - by, lying.under(t) + by].map(|y| Point::new(lying.x(t), y))
    };
    for n in 0..PIECES {
        let [[from, below], [to, next]] = [ends(n), ends(n + 1)];
        let top = (from.y + to.y) * 0.5;
        let size = Size::new(to.x - from.x, (below.y + next.y) * 0.5 - top);
        shapes.push(plain(Point::new(from.x, top), size, style.faces.body.band));
    }
    if full {
        let audio = style.signal(SignalRole::Audio);
        for n in 0..PIECES {
            let (from, to) = (ends(n), ends(n + 1));
            shapes.extend([0, 1].map(|side| chain::segment(from[side], to[side], style.faces.body.edge, audio)));
        }
    }
    bar(layout, (picture, look), full, style, &mut shapes);
    shapes
}
