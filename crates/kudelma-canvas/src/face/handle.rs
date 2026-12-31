//! The one look of a handle on a face (module-faces.md, The look of a
//! handle). No picture draws one: the overlay does. EQ has dots, which show
//! only while the pointer or the keyboard is in the picture. A contour has none:
//! a player drags the parts of its line. A map has a reticle, which always
//! shows. The one that is pointed at, dragged, or chosen with the keys is in the
//! value colour. A curve draws the points a player drags through here too.

use super::strokes::{capsule, cutoff_line};
use super::{FaceLayout, FacePicture, FaceValue};
use kudelma_style::{DARK, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size, Vector};

/// A handle's shape: its solid part, without the gap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Outline {
    pub rect: Rect,
    /// Its corners' radius: half its side for a dot.
    pub radius: f32,
}

impl Outline {
    /// A dot that fills `rect`.
    pub fn dot(rect: Rect) -> Self {
        Self {
            rect,
            radius: rect.width * 0.5,
        }
    }

    /// A box of `size` round `centre`.
    pub fn centred(centre: Point, [wide, high]: [f32; 2], radius: f32) -> Self {
        Self {
            rect: Rect::new(
                Point::new(centre.x - wide * 0.5, centre.y - high * 0.5),
                Size::new(wide, high),
            ),
            radius,
        }
    }

    /// The same shape at `share` of its size, round the same centre.
    fn scaled(self, share: f32) -> Self {
        let size = [self.rect.width * share, self.rect.height * share];
        Self::centred(self.rect.center(), size, self.radius * share)
    }

    /// A band `width` wide in `colour`, from `from` outside the shape
    /// outwards.
    fn band(self, from: f32, width: f32, colour: Color) -> Shape {
        let reach = from + width;
        // A square corner stays square, as a corner point's.
        let radius = if self.radius > 0.0 { self.radius + reach } else { 0.0 };
        Shape::new(self.rect.expand(reach), radius, Color::TRANSPARENT, colour, width)
    }

    /// The handle: its gap in the colour `well`, then its solid part in
    /// `colour`.
    pub fn mark(self, colour: Color, well: Color, style: &Style) -> [Shape; 2] {
        let gap = style.faces.handle.gap;
        let radius = if self.radius > 0.0 { self.radius + gap } else { 0.0 };
        [
            // Filled under the solid part, so no line shows through the seam.
            Shape::new(self.rect.expand(gap), radius, well, Color::TRANSPARENT, 0.0),
            Shape::new(self.rect, self.radius, colour, Color::TRANSPARENT, 0.0),
        ]
    }

    /// The outline of its focus ring, `reach` outside it: a circle round a
    /// dot, a rounded box round a bar.
    pub fn ring(self, reach: f32) -> Self {
        Self {
            rect: self.rect.expand(reach),
            radius: self.radius + reach,
        }
    }

    /// The glow of a handle under the pointer: a soft band outside its gap,
    /// so it needs no mark drawn over it again.
    pub fn glow(self, style: &Style) -> Shape {
        let handle = &style.faces.handle;
        self.band(handle.gap, handle.glow, style.handle_glow())
    }
}

/// The colour of a handle: the value colour while it is `lit`, and otherwise
/// `rest`, the colour of the picture's line. The one place that says so
/// (module-faces.md, The look of a handle).
pub(crate) fn colour(lit: bool, rest: Color, style: &Style) -> Color {
    if lit { style.roles.value } else { rest }
}

/// What a player takes hold of to move a handle (module-faces.md, The look of
/// a handle).
#[derive(Debug, Clone, PartialEq)]
pub enum Grip {
    /// A dot on the handle's place.
    Dot(Point),
    /// A part of a contour's own line, as it is drawn, and where that part
    /// ends. A part of no length has no line.
    Part { line: Vec<Point>, end: Point },
    /// The lower level of the part of a contour that repeats: a straight line
    /// that shows only while it is lit, and the fall over it, which ends there.
    Level {
        line: Vec<Point>,
        fall: Vec<Point>,
        end: Point,
    },
    /// A reticle on a place of a map, whose well cuts it.
    Reticle { at: Point, well: Rect },
}

impl Grip {
    /// What moves handle `index` of a face; `None` for a handle not shown.
    pub fn of(layout: &FaceLayout, value: &FaceValue, index: usize) -> Option<Self> {
        let place = value.handles.get(index).filter(|place| place.shown)?;
        let at = layout.at(place.x, place.y);
        Some(match &value.picture {
            FacePicture::Contour(picture) => {
                let part = picture.parts.get(index).map_or(&[][..], Vec::as_slice);
                let placed = |points: &[[f32; 2]]| -> Vec<Point> {
                    let line = super::contour::cut_at_edge(points);
                    // One point is the start of a part past the plot's edge.
                    let line = if line.len() > 1 { line } else { Vec::new() };
                    line.iter().map(|&[x, y]| layout.at(x, y)).collect()
                };
                let line = placed(part);
                let level = picture.repeat.as_ref().and_then(|repeat| repeat.level.as_ref());
                match level.filter(|(handle, _)| *handle == index) {
                    Some((_, fall)) => Self::Level {
                        line,
                        fall: placed(fall),
                        end: at,
                    },
                    None => Self::Part { line, end: at },
                }
            }
            FacePicture::StateSpace(_) => Self::Reticle {
                at,
                well: layout.well(),
            },
            _ => Self::Dot(at),
        })
    }

    /// Whether it shows while no player is in the picture. A reticle does: it
    /// is the value itself.
    pub(crate) fn is_always_shown(&self) -> bool {
        matches!(self, Self::Reticle { .. })
    }

    /// Whether a press can take it: a part of no length has no line to press.
    pub fn takes_press(&self) -> bool {
        !matches!(self, Self::Part { line, .. } | Self::Level { line, .. } if line.is_empty())
    }

    /// The middle of it, where a press takes it.
    pub fn centre(&self) -> Point {
        match self {
            Self::Dot(at) | Self::Reticle { at, .. } => *at,
            Self::Part { line, end } | Self::Level { line, end, .. } => halfway(line).unwrap_or(*end),
        }
    }

    /// The box round what is drawn of it.
    pub fn bounds(&self) -> Rect {
        let handle = &DARK.faces.handle;
        match self {
            Self::Dot(at) => around(&[*at], handle.size * 0.5),
            Self::Reticle { at, .. } => around(&[*at], DARK.faces.reticle.reach),
            Self::Part { .. } | Self::Level { .. } => around(&self.line(), handle.part * 0.5),
        }
    }

    /// The box round every place that takes a press: at least 24 px a side at
    /// 100% zoom (visual-system.md, the floors).
    pub fn target(&self) -> Rect {
        match self {
            Self::Dot(at) => around(&[*at], DARK.faces.handle.target * 0.5),
            Self::Reticle { at, .. } => around(&[*at], DARK.faces.reticle.target * 0.5),
            Self::Part { .. } | Self::Level { .. } => around(&self.line(), DARK.faces.handle.reach),
        }
    }

    /// How far from it a press at `world` is, if the press takes it. A part of
    /// no length takes none.
    pub(crate) fn distance(&self, world: Point) -> Option<f32> {
        match self {
            Self::Dot(at) | Self::Reticle { at, .. } => self.target().contains(world).then(|| at.distance(world)),
            Self::Part { line, .. } => from_line(world, line),
            Self::Level { line, fall, .. } => {
                let (first, last) = (line.first()?, line.last()?);
                let gap = DARK.faces.contour.repeat_gap;
                if world.x < first.x - gap || world.x > last.x + gap {
                    return None;
                }
                let far = from_line(world, line)?;
                // Between the fall and the level it ends at, a press takes the
                // level: it counts as no farther than the fall, and the later
                // of two that are as near takes it. On the fall as it is drawn,
                // a press takes the fall, however steep it is.
                let drawn = DARK.faces.curve.width * 0.5;
                let under = from_line(world, fall).filter(|&fall| fall > drawn);
                let under = under.filter(|_| is_under(world, fall));
                Some(under.map_or(far, |fall| far.min(fall)))
            }
        }
    }

    /// The line it draws while it is lit: the part's own, or for a part of no
    /// length a short upright mark at its place.
    fn line(&self) -> Vec<Point> {
        match self {
            Self::Part { line, end } | Self::Level { line, end, .. } if line.is_empty() => {
                let half = Vector::new(0.0, DARK.faces.handle.upright * 0.5);
                vec![*end - half, *end + half]
            }
            Self::Part { line, .. } | Self::Level { line, .. } => line.clone(),
            Self::Dot(at) | Self::Reticle { at, .. } => vec![*at],
        }
    }

    /// What is drawn of it: in the value colour while it is `lit`, and
    /// otherwise in `rest`, the colour of the picture's line. `px` is a
    /// screen pixel in the world.
    pub(crate) fn marks(&self, lit: bool, rest: Color, px: f32, style: &Style) -> Vec<Shape> {
        let handle = &style.faces.handle;
        match self {
            Self::Dot(_) => {
                let share = if lit { 1.0 } else { handle.quiet };
                let mark = Outline::dot(self.bounds()).scaled(share);
                mark.mark(colour(lit, rest, style), style.surfaces.face_well, style)
                    .into()
            }
            // The line itself is what a player sees at rest.
            Self::Part { .. } | Self::Level { .. } if !lit => Vec::new(),
            Self::Part { .. } => {
                let line = self.line();
                let under = stroke(&line, handle.part + 2.0 * handle.gap, style.surfaces.face_well);
                let over = stroke(&line, handle.part, style.roles.value);
                under.into_iter().chain(over).collect()
            }
            // With no gap round it: the fall runs into it, and a gap would
            // cut its end off.
            Self::Level { .. } => stroke(&self.line(), handle.part, style.roles.value),
            Self::Reticle { at, well } => reticle(*at, *well, colour(lit, style.surfaces.text, style), px, style),
        }
    }

    /// The glow of a dot under the pointer. The others have none.
    pub(crate) fn glow(&self, style: &Style) -> Option<Shape> {
        matches!(self, Self::Dot(_)).then(|| Outline::dot(self.bounds()).glow(style))
    }

    /// The outline that its focus ring goes round: a circle round a dot and a
    /// rounded box round a reticle. `None` for a part, whose ring follows the
    /// line ([`Grip::ringed`]).
    pub(crate) fn outline(&self, style: &Style) -> Option<Outline> {
        match self {
            Self::Dot(_) => Some(Outline::dot(self.bounds())),
            Self::Reticle { .. } => Some(Outline {
                rect: self.bounds(),
                radius: style.canvas.controls.handle_radius,
            }),
            Self::Part { .. } | Self::Level { .. } => None,
        }
    }

    /// The focus ring of a part: a line `width` wide that follows it, outside
    /// the part's gap, for the part's marks to be drawn over.
    pub(crate) fn ringed(&self, width: f32, style: &Style) -> Vec<Shape> {
        let handle = &style.faces.handle;
        let line = self.line();
        let gap = handle.part + 2.0 * handle.gap;
        let mut shapes = stroke(&line, gap + 2.0 * width, style.roles.focus);
        // A level draws no gap of its own, so it is part of its ring.
        if matches!(self, Self::Level { .. }) {
            shapes.extend(stroke(&line, gap, style.surfaces.face_well));
        }
        shapes
    }
}

/// The box `reach` round all of `points`.
fn around(points: &[Point], reach: f32) -> Rect {
    let low = |of: fn(&Point) -> f32| points.iter().map(of).fold(f32::INFINITY, f32::min);
    let high = |of: fn(&Point) -> f32| points.iter().map(of).fold(f32::NEG_INFINITY, f32::max);
    let (left, top) = (low(|p| p.x), low(|p| p.y));
    let size = Size::new(high(|p| p.x) - left, high(|p| p.y) - top);
    Rect::new(Point::new(left, top), size).expand(reach)
}

/// The point halfway along `line`, by length.
fn halfway(line: &[Point]) -> Option<Point> {
    let long = |pair: &[Point]| pair[0].distance(pair[1]);
    let mut left = line.windows(2).map(long).sum::<f32>() * 0.5;
    let pair = line.windows(2).find(|pair| {
        let here = left <= long(pair);
        if !here {
            left -= long(pair);
        }
        here
    })?;
    let share = if long(pair) > 0.0 { left / long(pair) } else { 0.0 };
    Some(pair[0] + (pair[1] - pair[0]) * share)
}

/// How far `world` is from `line`, within the reach of a press.
fn from_line(world: Point, line: &[Point]) -> Option<f32> {
    let far = line.windows(2).map(|pair| away(world, pair[0], pair[1]));
    far.reduce(f32::min).filter(|&far| far <= DARK.faces.handle.reach)
}

/// Whether `world` is under `line`, which runs from left to right.
fn is_under(world: Point, line: &[Point]) -> bool {
    line.windows(2)
        .find(|pair| pair[0].x < pair[1].x && (pair[0].x..=pair[1].x).contains(&world.x))
        .is_some_and(|pair| {
            let share = (world.x - pair[0].x) / (pair[1].x - pair[0].x);
            let height = pair[0].y + (pair[1].y - pair[0].y) * share;
            world.y > height
        })
}

/// How far `world` is from the line between `from` and `to`.
fn away(world: Point, from: Point, to: Point) -> f32 {
    let (along, out) = (to - from, world - from);
    let square = along.x * along.x + along.y * along.y;
    let share = if square > 0.0 {
        ((along.x * out.x + along.y * out.y) / square).clamp(0.0, 1.0)
    } else {
        0.0
    };
    world.distance(from + along * share)
}

/// A line through `points`, `width` wide.
fn stroke(points: &[Point], width: f32, colour: Color) -> Vec<Shape> {
    let pairs = points.windows(2);
    pairs.map(|pair| capsule(pair[0], pair[1], width, colour)).collect()
}

/// How many straight pieces one of a reticle's four arcs has.
const ARC_PIECES: usize = 4;

/// A reticle at `at` in `colour`: a ring in four pieces, and between them four
/// lines outward, all open, so the place itself stays in view. An edge in the
/// well's colour keeps it clear of a bright image, and `well` cuts it.
fn reticle(at: Point, well: Rect, colour: Color, px: f32, style: &Style) -> Vec<Shape> {
    let look = &style.faces.reticle;
    let width = look.width.max(look.least * px);
    let edge = look.edge.max(px);
    let quarter = std::f32::consts::FRAC_PI_2;
    let toward = |angle: f32, far: f32| at + Vector::new(angle.cos(), angle.sin()) * far;
    let mut lines = Vec::new();
    for turn in 0..4 {
        let start = turn as f32 * quarter;
        lines.push([toward(start, look.radius), toward(start, look.reach)]);
        let span = quarter * (1.0 - look.open);
        let arc = |n: usize| {
            let along = quarter * look.open * 0.5 + span * n as f32 / ARC_PIECES as f32;
            toward(start + along, look.radius)
        };
        lines.extend((0..ARC_PIECES).map(|n| [arc(n), arc(n + 1)]));
    }
    let inside = well.expand(-(width * 0.5 + edge));
    let lines: Vec<_> = lines.into_iter().filter_map(|line| cut(line, inside)).collect();
    [(width + 2.0 * edge, style.surfaces.face_well), (width, colour)]
        .into_iter()
        .flat_map(|(width, colour)| lines.iter().map(move |&[from, to]| capsule(from, to, width, colour)))
        .collect()
}

/// The part of a line that is inside `area`, if any is.
fn cut([from, to]: [Point; 2], area: Rect) -> Option<[Point; 2]> {
    let along = to - from;
    let (mut start, mut end) = (0.0_f32, 1.0_f32);
    for (at, step, low, high) in [
        (from.x, along.x, area.x, area.x + area.width),
        (from.y, along.y, area.y, area.y + area.height),
    ] {
        if step.abs() <= f32::EPSILON {
            if at < low || at > high {
                return None;
            }
            continue;
        }
        let (a, b) = ((low - at) / step, (high - at) / step);
        start = start.max(a.min(b));
        end = end.min(a.max(b));
    }
    (start < end).then(|| [from + along * start, from + along * end])
}

/// All that shows while handle `index` of a face does, at a screen pixel `px`
/// of the world: the lines that belong to it alone, and its [`Grip`].
pub(crate) fn marks(
    layout: &FaceLayout,
    value: &FaceValue,
    (index, grip): (usize, &Grip),
    lit: bool,
    (px, style): (f32, &Style),
) -> Vec<Shape> {
    let rest = value.line_colour(style);
    let mut shapes = Vec::new();
    // The dashed line at a response curve's frequency shows and hides with
    // its handle (G9).
    if matches!(value.picture, FacePicture::Response) {
        cutoff_line(
            layout,
            value.handles[index],
            colour(lit, rest, style),
            style,
            &mut shapes,
        );
    }
    shapes.extend(grip.marks(lit, rest, px, style));
    shapes
}

#[cfg(test)]
pub(crate) mod tests;
