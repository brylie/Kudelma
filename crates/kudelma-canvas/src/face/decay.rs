//! The decay face (module-faces.md, The decay face): how a sound fades, as a
//! glow with time to the right and pitch upward, and two numbers under it.
//!
//! The glow is a mesh, built when a setting changes. A light runs through it
//! while sound comes in; it is drawn with the mesh and builds nothing.

use super::mesh::{DrawnMesh, FaceMesh, MeshInstance, MeshLight};
use super::taps::Side;
use super::{FaceLayout, FacePicture, FaceValue, Picture};
use crate::trace::Segment;
use kudelma_style::{DARK, FaceDecay, Style};
use kudelma_ui::paint::packed;
use kudelma_ui_core::Point;
use std::sync::Arc;

/// The face's geometry: layout, read from `DARK`, as every face's is.
const DECAY: FaceDecay = DARK.faces.decay;

/// What a decay face draws from the settings. Places are shares of the well:
/// across from its left, and up from its foot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DecayPicture {
    /// The glow.
    pub mesh: Option<Arc<FaceMesh>>,
    /// The line round it, where it has faded: drawn when the system asks for
    /// more contrast.
    pub outline: Vec<[f32; 2]>,
    /// The same line at the values the module plays now, dashed; empty while
    /// those are what is set.
    pub live: Vec<[f32; 2]>,
    /// Where the sound starts and where it is gone, across.
    pub ends: [f32; 2],
    /// The numbers under the two, such as "20 ms" and "2.8 s".
    pub times: [String; 2],
}

/// The light over a decay face now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DecayLive {
    /// Where the light is across the well, from 0 to 1; `None` while none
    /// runs.
    pub at: Option<f32>,
    /// With reduced motion, in place of a moving light: true while sound comes
    /// in, when the whole glow is a little lighter.
    pub glow: bool,
}

impl DecayLive {
    /// True while there is a light: at rest the face asks for no frames.
    pub fn shows(&self) -> bool {
        self.at.is_some() || self.glow
    }
}

/// A place of the picture on the face.
fn point(layout: &FaceLayout, [x, up]: [f32; 2]) -> Point {
    let well = layout.image_place();
    Point::new(well.x + x * well.width, well.y + (1.0 - up) * well.height)
}

/// The glow of the face at `key`, if it is a decay face large enough for its
/// picture.
pub(crate) fn mesh(
    layout: &FaceLayout,
    key: (u32, usize),
    value: Option<&FaceValue>,
    style: &Style,
) -> Option<DrawnMesh> {
    let FacePicture::Decay(picture) = &value?.picture else {
        return None;
    };
    let mesh = picture.mesh.as_ref().filter(|_| layout.fits)?;
    let (well, look) = (layout.image_place(), &style.faces.decay);
    let [columns, rows] = mesh.size().map(f32::from);
    Some(DrawnMesh {
        key,
        instance: MeshInstance {
            place: [well.x, well.y, well.width, well.height],
            stops: style.faces.scale.stops.map(packed),
            lit: packed(style.faces.now),
            params: [style.faces.well.radius, look.whiten, columns, rows],
            reach: [look.ahead, look.behind, look.lean, 0.0],
        },
        mesh: mesh.clone(),
    })
}

/// The light over the glow of the face at `key`; none on a face too small for
/// its picture.
pub(crate) fn light(layout: &FaceLayout, key: (u32, usize), live: &DecayLive, style: &Style) -> Option<MeshLight> {
    let look = &style.faces.decay;
    let strength = if live.glow { look.light_still } else { look.light };
    (layout.fits && live.shows()).then_some(MeshLight {
        key,
        at: live.at.filter(|_| !live.glow),
        strength,
    })
}

/// The lines over the glow: its edge, when the system asks for more contrast,
/// and the dashed edge at the values that play.
pub(crate) fn build(layout: &FaceLayout, picture: &DecayPicture, style: &Style, out: &mut Picture<'_>) {
    let place = |points: &[[f32; 2]]| -> Vec<Point> { points.iter().map(|&at| point(layout, at)).collect() };
    let min_px = style.canvas.trace.min_px;
    let look = &style.faces.decay;
    if let Some(colour) = style.decay_edge() {
        out.lines.extend(
            place(&picture.outline)
                .windows(2)
                .map(|pair| Segment::with_width(pair[0], pair[1], colour, layout.area, look.outline, min_px)),
        );
    }
    let (colour, width) = (style.roles.assignment, style.canvas.controls.live_shape_line);
    out.lines.extend(
        crate::controls::live_dashes(&place(&picture.live), style)
            .into_iter()
            .map(|(from, to)| Segment::with_width(from, to, colour, layout.area, width, min_px)),
    );
}

/// The two numbers: under the start, and under the end, clear of each other
/// and of the well's sides.
pub(super) fn labels<'a>(layout: &FaceLayout, picture: &'a DecayPicture) -> Vec<(&'a str, Point, Side)> {
    let well = layout.image_place();
    let width = |text: &str| crate::scene::text_width(text, crate::tile_text::LABEL_SIZE);
    let [start, end] = picture.ends.map(|x| well.x + x * well.width);
    let [first, last] = [&picture.times[0], &picture.times[1]];
    let y = well.y + well.height - DECAY.foot;
    let left = (start - DECAY.back).max(well.x + DECAY.margin);
    let half = width(last) * 0.5;
    let middle = end
        .max(left + width(first) + DECAY.apart + half)
        .min(well.x + well.width - DECAY.margin - half);
    vec![
        (first.as_str(), Point::new(left, y), Side::Start),
        (last.as_str(), Point::new(middle, y), Side::Centre),
    ]
}

#[cfg(test)]
mod tests;
