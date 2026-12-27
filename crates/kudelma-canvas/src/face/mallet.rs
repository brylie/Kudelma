//! The mallet of the struck bodies. On a bell's edge and round a plucked
//! string's handle it is a ring: wide and faint for a soft one, small and
//! bright for a hard one. On a bar and on a skin it is a head on a stick:
//! large and dim for a soft one, small and bright for a hard one. So it reads
//! Hardness by size and by brightness, without colour (module-faces.md, The
//! body form and The bells form).

use super::{FaceLayout, WELL_PADDING, chain};
use kudelma_style::Style;
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Vector};

/// How deep the softest head sinks into what it lies on, as a share of its
/// radius, how fast that falls as it hardens, and how deep the hardest sinks,
/// so that it touches.
const SINKS: [f32; 3] = [0.42, 1.3, 0.02];

/// The most of a bar's thickness that a head sinks into, so it never shows
/// under a thin one.
const SINKS_MOST: f32 = 0.9;

/// The way a drum's stick points from its head, right and down: 28 degrees
/// under level.
const DRUM_WAY: [f32; 2] = [0.882_947_6, 0.469_471_57];

/// The ring's radius for `hardness`, from 0, the softest, to 1, the hardest,
/// on a face `span` high, standing `clear` px out from what it rings round:
/// none at a bell's edge, the handle and its gap on a struck place.
pub(crate) fn radius(span: f32, hardness: f32, clear: f32) -> f32 {
    clear + span * (0.06 + 0.09 * (1.0 - hardness.clamp(0.0, 1.0)))
}

/// The ring round `centre`, `radius` wide, for `hardness`.
pub(crate) fn ring(centre: Point, radius: f32, hardness: f32, style: &Style) -> Shape {
    let hard = hardness.clamp(0.0, 1.0);
    let soft = style.faces.body.mallet;
    let edge = style.surfaces.text_dim.faded(soft + (1.0 - soft) * hard);
    super::chain::dot(centre, radius, Color::TRANSPARENT, edge, style.faces.body.edge)
}

/// The radius of a head for `hardness`.
fn head_radius(hardness: f32, style: &Style) -> f32 {
    let [soft, hard] = style.faces.body.head;
    soft + (hard - soft) * hardness.clamp(0.0, 1.0)
}

/// A head at `centre` for `hardness`: its fill says how hard it is, and its
/// edge always shows whole.
fn head(centre: Point, hardness: f32, style: &Style) -> Shape {
    let edge = style.surfaces.text_dim;
    let radius = head_radius(hardness, style);
    chain::dot(centre, radius, style.mallet_head(hardness), edge, style.faces.body.edge)
}

/// The head that lies at `at` on something `thick`, for its hardness, and
/// with its stick where the pair says so. The caller draws what it lies on
/// over it, which cuts a soft head flat there and leaves a hard one round.
pub(super) fn resting(
    layout: &FaceLayout,
    at: Point,
    thick: f32,
    (hardness, stick): (f32, bool),
    style: &Style,
) -> Vec<Shape> {
    let hard = hardness.clamp(0.0, 1.0);
    let radius = head_radius(hard, style);
    let [soft, falls, least] = SINKS;
    let sinks = (radius * (soft * (1.0 - hard).powf(falls) + least)).min(thick * SINKS_MOST);
    let centre = Point::new(at.x, at.y - radius + sinks);
    let mut shapes = Vec::new();
    if stick {
        let lean = std::f32::consts::FRAC_1_SQRT_2;
        // It ends inside the well, also where the bar's end is near its side.
        let room = (centre.x - layout.area.x).min(centre.y - layout.area.y) - WELL_PADDING * 0.5;
        let far = (radius + style.faces.body.stick_long).min(room / lean);
        if far > radius {
            let end = |by: f32| Point::new(centre.x - lean * by, centre.y - lean * by);
            let width = style.faces.body.stick;
            shapes.push(chain::segment(end(radius), end(far), width, style.surfaces.text_dim));
        }
    }
    shapes.push(head(centre, hard, style));
    shapes
}

/// The head on a skin at `struck`, seen from above, with its stick `long` px
/// from there, over the rim. No stick where a hand plays.
pub(super) fn on_skin(struck: Point, hardness: f32, long: Option<f32>, style: &Style) -> Vec<Shape> {
    let mut shapes = Vec::new();
    if let Some(long) = long {
        let end = struck + Vector::new(DRUM_WAY[0] * long, DRUM_WAY[1] * long);
        let width = style.faces.body.stick;
        // The well's colour on both sides keeps it clear of the rim.
        let clear = width + 2.0 * style.faces.handle.gap;
        shapes.push(chain::segment(struck, end, clear, style.surfaces.face_well));
        shapes.push(chain::segment(struck, end, width, style.surfaces.text_dim));
    }
    shapes.push(head(struck, hardness, style));
    shapes
}

/// The radius of the head on a skin while it is opened round the handle, which
/// is never smaller than the head: past it, nothing of the mallet hides what is
/// under it but its stick.
pub(super) fn opened_radius(hardness: f32, style: &Style) -> f32 {
    let handle = &style.faces.handle;
    head_radius(hardness, style).max(handle.size * 0.5 + handle.gap + style.faces.body.edge)
}

/// The head on a skin opened to a ring round the handle at `struck`, while the
/// handle shows: never so small that the handle would cover it.
pub(super) fn opened(struck: Point, hardness: f32, style: &Style) -> Shape {
    let edge = style.faces.body.edge;
    let radius = opened_radius(hardness, style);
    chain::dot(struck, radius, style.surfaces.face_well, style.surfaces.text_dim, edge)
}
