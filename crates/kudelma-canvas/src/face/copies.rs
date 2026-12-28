//! The copies strip: a band of light for each copy of a wave that plays, at its
//! pitch now, on an axis of cents from the oscillator's, over a soft cloud that
//! shows where the copies drift (module-faces.md, The copies strip). The axis
//! and the cloud are the still picture; the bands are live, drawn by the
//! overlay, so the drift builds no tile again.

use super::mesh::{DrawnMesh, FaceMesh, MeshInstance};
use super::{FaceLayout, FacePicture, FaceValue, Picture};
use kudelma_style::{DARK, Style};
use kudelma_ui::paint::{Shape, packed};
use kudelma_ui_core::{Color, Point, Rect, Size};
use std::sync::Arc;

/// The most copies a strip shows.
pub const MAX_COPY_MARKS: usize = 8;

/// The ticks on each side of the pitch, in cents.
const TICKS: [f32; 3] = [10.0, 50.0, 100.0];

/// The numbers under the axis, in cents, right of the pitch only: the left
/// side is the same.
const NUMBERS: [f32; 3] = [0.0, 10.0, 100.0];

/// Where the axis bends, in cents: nearly even under it, and closer and closer
/// past it.
const BEND: f32 = 10.0;

/// The end of the axis, in cents: the widest detune and the widest drift
/// together.
const END: f32 = 120.0;

/// How much of a ripple the cloud carries for its brightness: all of it from
/// five eighths up.
const CLOUD_CARRIES: f32 = 1.6;

/// Under this share a ripple is too faint to draw.
const LEAST_CLOUD: f32 = 0.02;

/// The most bars of light in the ripples of one copy: two waves on each side,
/// of two bars each.
const RIPPLE_BARS: usize = 8;

/// The cloud of a strip, from the settings: where its copies drift.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CopiesPicture {
    /// The cloud; `None` while nothing drifts.
    mesh: Option<Arc<FaceMesh>>,
    /// How bright the cloud is in each column, from 0 to 1.
    light: Vec<f32>,
    /// The stretches of pitch that a copy can reach, in cents.
    reach: Vec<[f32; 2]>,
}

impl CopiesPicture {
    /// The picture of a cloud of `points`, `columns` across, each with a
    /// brightness and a place on the scale of hues; `light` is the brightness
    /// of each column, and `reach` what a copy can reach, in cents.
    pub fn new(columns: usize, points: &[[f32; 2]], light: Vec<f32>, reach: Vec<[f32; 2]>) -> Self {
        // The hue is the same down a column.
        let most: Vec<f32> = points
            .iter()
            .take(columns)
            .map(|[_, hue]| DARK.copies_cloud_most(*hue))
            .collect();
        let points: Vec<[f32; 2]> = points
            .chunks(columns.max(1))
            .flat_map(|row| row.iter().zip(&most))
            .map(|([bright, hue], most)| [bright * most, *hue])
            .collect();
        Self {
            mesh: FaceMesh::new(columns, &points).map(Arc::new),
            light,
            reach,
        }
    }

    /// How bright the cloud is at `x` along the axis, and 0 past its ends.
    fn light_at(&self, x: f32) -> f32 {
        let Some(last) = self.light.len().checked_sub(1).filter(|_| (0.0..=1.0).contains(&x)) else {
            return 0.0;
        };
        let at = x * last as f32;
        let from = at as usize;
        let to = (from + 1).min(last);
        self.light[from] + (self.light[to] - self.light[from]) * (at - from as f32)
    }
}

/// One copy as it plays now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CopyMark {
    /// Its distance from the pitch, in cents.
    pub cents: f32,
    /// How far it is in, from 0, not heard, to 1.
    pub level: f32,
}

/// What a strip shows now, which the overlay draws: each copy, those not heard
/// at a level of 0, and how much of the ripples beside them shows, from 0 to 1.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CopiesLive {
    /// The marks, in the order the copies come in.
    pub marks: [CopyMark; MAX_COPY_MARKS],
    /// How much of the ripples shows.
    pub ripples: f32,
}

impl CopiesLive {
    /// The copies that are heard.
    fn heard(&self) -> impl Iterator<Item = &CopyMark> {
        self.marks.iter().filter(|mark| mark.level > 0.0)
    }

    /// The bars of light it draws at most, for the frame budget.
    pub(crate) fn units(&self) -> u32 {
        let ripples = if self.ripples > 0.0 { RIPPLE_BARS } else { 0 };
        (self.heard().count() * (DARK.faces.copies.band_width.len() + ripples)) as u32
    }
}

/// Where `cents` stands along the axis, from 0 at its left end to 1 at its
/// right: the pitch in the middle, and the axis bent by a logarithm to each
/// side, so 5 cents and 100 can both be read.
pub fn place(cents: f32) -> f32 {
    let from_middle = (cents.abs() / BEND).ln_1p() / (END / BEND).ln_1p();
    (0.5 + 0.5 * from_middle.copysign(cents)).clamp(0.0, 1.0)
}

/// The plot of a strip in `rect`: as wide as the axis, and as high as the line
/// at the pitch, with the numbers' row under it.
pub(super) fn plot(rect: Rect) -> Rect {
    let look = &DARK.faces.copies;
    Rect::new(
        Point::new(rect.x + look.pad, rect.y + look.top),
        Size::new((rect.width - 2.0 * look.pad).max(0.0), look.pitch),
    )
}

/// An upright bar on the axis at `x`, `width` by `height`, with square ends.
fn upright(layout: &FaceLayout, x: f32, size: [f32; 2], colour: Color) -> Shape {
    bar(layout, x, size, 0.0, colour)
}

/// An upright bar of light on the axis at `x`, with round ends.
fn glow(layout: &FaceLayout, x: f32, size: [f32; 2], colour: Color, light: f32) -> Shape {
    bar(layout, x, size, size[0] * 0.5, Color { a: light, ..colour })
}

/// An upright bar on the axis at `x`, `width` by `height`, its corners
/// `radius` round.
fn bar(layout: &FaceLayout, x: f32, [width, height]: [f32; 2], radius: f32, colour: Color) -> Shape {
    let at = layout.at(x, 0.5);
    Shape::new(
        Rect::new(
            Point::new(at.x - width * 0.5, at.y - height * 0.5),
            Size::new(width, height),
        ),
        radius,
        colour,
        Color::TRANSPARENT,
        0.0,
    )
}

/// The still picture: the axis and its ticks under the cloud, and the longer
/// line at the pitch over it. When the system asks for more contrast, the
/// cloud has an outline.
pub(crate) fn build(layout: &FaceLayout, picture: &CopiesPicture, style: &Style, out: &mut Picture<'_>) {
    let look = &style.faces.copies;
    let axis = &style.faces.line;
    let left = layout.at(0.0, 0.5);
    out.shapes.push(Shape::new(
        Rect::new(
            Point::new(left.x, left.y - axis.axis_width * 0.5),
            Size::new(layout.plot.width, axis.axis_width),
        ),
        0.0,
        axis.axis,
        Color::TRANSPARENT,
        0.0,
    ));
    for cents in TICKS.into_iter().flat_map(|cents| [-cents, cents]) {
        let tick = [axis.axis_width, look.tick];
        out.shapes.push(upright(layout, place(cents), tick, axis.axis));
    }
    let line = [axis.axis_width, look.pitch];
    out.over
        .push(upright(layout, place(0.0), line, style.surfaces.text_dim));
    if look.crisp > 0.0 {
        out.over.extend(picture.reach.iter().map(|ends| {
            let [from, to] = ends.map(|cents| layout.at(place(cents), 0.5));
            Shape::new(
                Rect::new(
                    Point::new(from.x, from.y - look.outline_height * 0.5),
                    Size::new(to.x - from.x, look.outline_height),
                ),
                look.outline_radius,
                Color::TRANSPARENT,
                style.surfaces.text_dim,
                look.outline,
            )
        }));
    }
}

/// The cloud of the strip at `key`, if it is a strip with one, large enough
/// for its picture.
pub(crate) fn mesh(
    layout: &FaceLayout,
    key: (u32, usize),
    value: Option<&FaceValue>,
    style: &Style,
) -> Option<DrawnMesh> {
    let FacePicture::Copies(picture) = &value?.picture else {
        return None;
    };
    let mesh = picture.mesh.as_ref().filter(|_| layout.fits)?;
    let (left, height) = (layout.at(0.0, 0.5), style.faces.copies.cloud);
    let [columns, rows] = mesh.size().map(f32::from);
    Some(DrawnMesh {
        key,
        instance: MeshInstance {
            place: [left.x, left.y - height * 0.5, layout.plot.width, height],
            stops: style.faces.scale.stops.map(packed),
            lit: packed(style.faces.now),
            // Square corners, and no part that turns to white: white is now.
            params: [0.0, 0.0, columns, rows],
            reach: [1.0, 1.0, 0.0, 0.0],
        },
        mesh: mesh.clone(),
    })
}

/// What plays now: a band of light for each copy that is heard, with its
/// ripples on the cloud, or a crisp mark when the system asks for more
/// contrast. The light adds up where bands cross, by plain layering.
pub(crate) fn marks(layout: &FaceLayout, picture: &CopiesPicture, live: &CopiesLive, style: &Style) -> Vec<Shape> {
    let look = &style.faces.copies;
    if look.crisp > 0.0 {
        let mark = |mark: &CopyMark| {
            let height = (mark.level.min(1.0) * look.mark).max(look.least);
            upright(layout, place(mark.cents), [look.line, height], style.faces.now)
        };
        return live.heard().map(mark).collect();
    }
    let mut shapes = Vec::with_capacity(live.units() as usize);
    for mark in live.heard() {
        let (x, level) = (place(mark.cents), mark.level.min(1.0));
        let tall = look.shortest + (1.0 - look.shortest) * level;
        if live.ripples > 0.0 {
            ripples(layout, picture, x, [level * live.ripples, tall], style, &mut shapes);
        }
        let colour = style.copy_band(x);
        let bars = look.band_width.iter().zip(&look.band_height).zip(&look.band_light);
        shapes.extend(
            bars.map(|((width, height), light)| glow(layout, x, [*width, height * tall], colour, light * level)),
        );
    }
    shapes
}

/// The ripples of the band at `x`, as strong as `light` and `tall` of their
/// height: two faint waves on each side, only where the cloud is, since a light
/// outside it would say that a copy can get there.
fn ripples(
    layout: &FaceLayout,
    picture: &CopiesPicture,
    x: f32,
    [light, tall]: [f32; 2],
    style: &Style,
    out: &mut Vec<Shape>,
) {
    let look = &style.faces.copies;
    for (at, strength) in look.ripple_at.iter().zip(&look.ripple_light) {
        for away in [-at, *at] {
            let x = x + away / layout.plot.width;
            let on_cloud = (picture.light_at(x) * CLOUD_CARRIES).min(1.0);
            if on_cloud <= LEAST_CLOUD {
                continue;
            }
            let colour = style.copy_ripple(x);
            let light = look.ripple_bar * strength * light * on_cloud;
            let bars = look.ripple_width.iter().zip(&look.ripple_height);
            out.extend(bars.map(|(width, height)| glow(layout, x, [*width, height * tall], colour, light)));
        }
    }
}

/// The numbers under the axis, each with the middle of its place, and the
/// left end of their row, for "voice 1".
pub(crate) fn numbers(layout: &FaceLayout) -> ([(String, Point); 3], Point) {
    let area = layout.area;
    let foot = layout.plot.y + layout.plot.height;
    let y = (foot + area.y + area.height) * 0.5;
    let number = |cents: f32| (format!("{cents}"), Point::new(layout.at(place(cents), 0.5).x, y));
    (NUMBERS.map(number), Point::new(area.x + DARK.faces.well.padding, y))
}

#[cfg(test)]
mod tests;
