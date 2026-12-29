//! The names of a note band's two ends, over the line (module-faces.md, The
//! note range).

use super::{LINE, LinePicture, label_gap, point};
use crate::face::FaceLayout;
use crate::scene::text_width;
use crate::tile_text::LABEL_SIZE;
use kudelma_ui_core::Point;

/// The names of a band's two ends, whichever way round the band is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BandNames {
    /// The lower end's name, then the higher one's.
    pub ends: [String; 2],
    /// Both in one name, for a band too short for two.
    pub one: String,
}

/// Each end's name and the middle of it: over its end of the band, clear of
/// the last note's dot, and inside the axis's ends. A band too short for two
/// names has one, over its middle.
pub(super) fn band_names<'a>(layout: &FaceLayout, picture: &'a LinePicture) -> impl Iterator<Item = (&'a str, Point)> {
    placed(layout, picture).into_iter().flatten()
}

/// The names in their order along the axis.
fn placed<'a>(layout: &FaceLayout, picture: &'a LinePicture) -> [Option<(&'a str, Point)>; 2] {
    let (Some(names), Some(&[a, b])) = (&picture.band_names, picture.bands.first()) else {
        return [None; 2];
    };
    let [left, right] = [0.0, 1.0].map(|at| point(layout, picture, 0, at));
    let y = left.y - LINE.output_dot * 0.5 - LABEL_SIZE * 0.6;
    let half = |name: &str| text_width(name, LABEL_SIZE) * 0.5;
    let over = |name: &'a String, at: f32| {
        let half = half(name);
        let x = point(layout, picture, 0, at).x.min(right.x - half).max(left.x + half);
        (name.as_str(), Point::new(x, y))
    };
    let [low, high] = &names.ends;
    let (first, second) = (over(low, a.min(b)), over(high, a.max(b)));
    if second.1.x - first.1.x >= half(low) + half(high) + 2.0 * label_gap() {
        [Some(first), Some(second)]
    } else {
        [Some(over(&names.one, (a + b) * 0.5)), None]
    }
}
