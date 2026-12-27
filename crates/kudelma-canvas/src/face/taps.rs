//! The taps face (module-faces.md, The taps face): stems on a fixed
//! logarithmic time axis, for when a sound comes back and how loud.
//!
//! The app gives what it shows as plain data, as for every face: the axis's
//! end labels, its decade ticks, and the stems, each already placed on the
//! axis from 0 at its start to 1 at its end. The module's own function gives
//! the stems, so the canvas only draws them. They are the still picture, in
//! the control buffer, built on change: a taps face takes no part of the
//! frame budget (module-faces.md, Drawing).

use super::handle::Outline;
use super::number_line::{End, head};
use super::{FaceLayout, HandlePlace};
use crate::trace::Segment;
use kudelma_style::{DARK, FaceLine, FaceTaps, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The axis and its ticks are the number line's: layout, read from `DARK`.
const LINE: FaceLine = DARK.faces.line;
/// The stems' width and the labels' room: layout.
const TAPS: FaceTaps = DARK.faces.taps;

/// The height of the row under the axis that holds its ticks and their
/// labels: layout, so the plot keeps room for them.
pub const LABEL_BAND: f32 = LINE.tick + crate::tile_text::LABEL_SIZE * super::LINE_HEIGHT;

/// The still picture of a taps face, from the module's own function: built
/// on change, never per frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EchoPicture {
    /// The axis's end labels, fixed strings such as "0.1 ms" and "2 s":
    /// what the axis spans, not a knob's text.
    pub ends: [String; 2],
    /// A tick at each power of ten of a second inside the axis.
    pub decades: Vec<Decade>,
    /// The echoes, in time order.
    pub stems: Vec<EchoStem>,
    /// The beat ticks' places along the axis, from the shortest note: each
    /// power of two of the beat from 1/16 to a whole note, and 1 bar, at
    /// the tempo, inside the axis. Empty on a face with no tempo.
    pub beats: Vec<f32>,
    /// The handle drawn as the hollow mark, by its place in the face's
    /// handles: a ring with an empty centre and a dashed guide down to the
    /// axis.
    pub hollow: Option<usize>,
    /// For each handle, in the face's order, the end of the axis its value
    /// is past, if it is: it sits at that end with an arrow pointing out.
    pub past: Vec<Option<End>>,
    /// The index in `stems` of the first echo, the first stem after time
    /// 0: 1 on the All-Pass when it draws its stem at 0, else 0. The
    /// Reduced step keeps it, so a face still says its time.
    pub first_echo: usize,
    /// The name of the sound at time 0, beside its stem; `None` on a face
    /// that draws none.
    pub direct: Option<&'static str>,
    /// The band a delay sweeps through; `None` on a face whose delay stands
    /// still.
    pub sweep: Option<EchoSweep>,
    /// For each handle, in the face's order, true for one that only moves
    /// up and down, drawn as a short bar.
    pub bars: Vec<bool>,
}

/// The band a delay sweeps through, placed on the axis (module-faces.md, A
/// sweep on the taps face).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EchoSweep {
    /// Its ends, from 0 at the axis start to 1 at its end.
    pub band: [f32; 2],
    /// The level of each copy, which its white stem now stands at.
    pub level: f32,
}

/// What a stem is, told by its shape (module-faces.md, The taps face, The
/// stems).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum EchoKind {
    /// A clean copy, and the sound at time 0: a line.
    #[default]
    Plain,
    /// A copy off its even place by this share, from -1 to 1, of the most
    /// the face draws, with a tick below the axis at the even place.
    Adrift(f32),
    /// A smeared copy: a bar, from a stem's width at 0 to the widest at 1.
    Smeared(f32),
    /// A copy that lost its high sounds: a thinner line, by this share of the
    /// way from the thinnest stem to a plain one.
    Dulled(f32),
}

/// Where the copies of a sweep are now (module-faces.md, A sweep on the taps
/// face). The overlay draws them, so a moving copy builds no tile again.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TapsLive {
    /// Where each copy of a sweep is now, from 0 at the axis start to 1 at
    /// its end; 0 for none. All 0 with reduced motion, when the band stands
    /// for the sweep.
    pub copies: [f32; MAX_COPIES],
}

/// The most copies a sweep draws, the Modulated Delay's in Ensemble:
/// behaviour, not style.
pub const MAX_COPIES: usize = 6;

impl TapsLive {
    /// True while anything is drawn: at rest the face asks for no frames.
    pub fn shows(&self) -> bool {
        self.copies.iter().any(|at| *at > 0.0)
    }
}

/// The live marks: a white stem for each copy of a sweep where it is now.
pub(crate) fn marks(layout: &FaceLayout, picture: &EchoPicture, live: &TapsLive, style: &Style) -> Vec<Shape> {
    let Some(sweep) = picture.sweep else {
        return Vec::new();
    };
    let axis = axis_y(layout);
    live.copies
        .iter()
        .filter(|at| **at > 0.0)
        .flat_map(|at| {
            let top = layout.at(*at, height(layout, sweep.level));
            [
                upright(top.x, axis, top.y, TAPS.stem_width, style.faces.now),
                stem_head(layout, top, style.faces.now),
            ]
        })
        .collect()
}

/// A decade tick: its place on the axis and the label it takes where there
/// is room for it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Decade {
    /// Its place, from 0 at the axis start to 1 at its end.
    pub at: f32,
    /// Its label, such as "10 ms".
    pub label: String,
}

/// One echo, placed on the axis.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EchoStem {
    /// Its place, from 0 at the axis start to 1 at its end; a time past an
    /// end sits at that end.
    pub at: f32,
    /// Its level, linear, from 0 at the axis to 1 at the plot's top.
    pub level: f32,
    /// True for a later repeat, drawn in `text_dim`.
    pub faded: bool,
    /// What it is, which its shape says.
    pub kind: EchoKind,
    /// True when a handle sits on it: it never merges into the falling
    /// line.
    pub holds_handle: bool,
}

/// The most stems a face draws; the rest are the falling line, so the
/// picture costs the same at every feedback (module-faces.md, Close stems
/// merge): behaviour, not style.
pub const MAX_STEMS: usize = 64;

/// True for a signed taps face, whose stems can hang below its axis.
fn signed(layout: &FaceLayout) -> bool {
    matches!(layout.archetype, super::Archetype::Taps { signed: true, .. })
}

/// The y of the axis: the plot's bottom, or its middle on a signed face,
/// at every setting, so the picture does not jump when a level changes
/// sign. The stems stand on it, and its ticks hang under it.
pub fn axis_y(layout: &FaceLayout) -> f32 {
    let share = if signed(layout) { 0.5 } else { 1.0 };
    layout.plot.y + layout.plot.height * share
}

/// The bottom of the plot, under which the labels hang in [`LABEL_BAND`],
/// whichever place the axis has.
fn plot_bottom(layout: &FaceLayout) -> f32 {
    layout.plot.y + layout.plot.height
}

/// Where a level sits on the plot, from 0 at its bottom to 1 at its top:
/// its size above the axis at the bottom, or, on a signed face, above or
/// below the axis at the middle, with 1 at the top and -1 at the bottom.
fn height(layout: &FaceLayout, level: f32) -> f32 {
    if signed(layout) {
        0.5 + 0.5 * level.clamp(-1.0, 1.0)
    } else {
        level.abs()
    }
}

/// Where a sound at time 0 stands on a signed face: in a column of its own,
/// before the axis, since a log axis has no 0 (module-faces.md, The taps
/// face, The direct sound's column).
pub const BEFORE_AXIS: f32 = -1.0;

/// The x of `at`, from 0 at the axis start to 1 at its end, or of the
/// direct sound's column for [`BEFORE_AXIS`] on a signed face.
fn along(layout: &FaceLayout, at: f32) -> f32 {
    if at < 0.0 && signed(layout) {
        layout.well().x + TAPS.direct[0]
    } else {
        layout.at(at, 0.0).x
    }
}

/// The point at `at` along the axis, at `level` of the face's height.
fn spot(layout: &FaceLayout, at: f32, level: f32) -> Point {
    Point::new(along(layout, at), layout.at(0.0, height(layout, level)).y)
}

/// Where a stem at `at` with `level` ends: at least [`FaceTaps::stem_least`]
/// from the axis, on its level's side, unless it is silent.
fn stem_top(layout: &FaceLayout, at: f32, level: f32) -> Point {
    let (axis, top) = (axis_y(layout), spot(layout, at, level));
    let far = top.y - axis;
    if level == 0.0 || far.abs() >= TAPS.stem_least {
        return top;
    }
    let side = if level < 0.0 && signed(layout) { 1.0 } else { -1.0 };
    Point::new(top.x, axis + side * TAPS.stem_least)
}

/// The room a signed face keeps left of its plot, for the direct sound's
/// column; none on another.
pub(super) fn direct_room(layout: &FaceLayout) -> f32 {
    if signed(layout) {
        (layout.well().x + TAPS.direct[1] - layout.plot.x).clamp(0.0, layout.plot.width)
    } else {
        0.0
    }
}

/// A handle's centre on a taps face: at its place on the axes, kept one
/// handle radius inside the plot's part on its side of the axis, so it stays clear
/// of the axis and its ticks and of the plot's top edge. The stems keep
/// their true heights (module-faces.md, Every handle stays inside the
/// plot).
pub fn handle_centre(layout: &FaceLayout, place: HandlePlace) -> Point {
    let at = spot(layout, place.x, place.y);
    let radius = super::HANDLE_SIZE * 0.5;
    // On a signed face a handle on a negative stem stays below the axis, as
    // its stem does. A level of -0 is a level going down from none.
    let (top, bottom) = if signed(layout) && place.y.is_sign_negative() {
        (axis_y(layout) + radius, plot_bottom(layout) - radius)
    } else {
        (layout.plot.y + radius, axis_y(layout) - radius)
    };
    Point::new(
        at.x,
        if top <= bottom {
            at.y.clamp(top, bottom)
        } else {
            (top + bottom) * 0.5
        },
    )
}

/// A beat tick's length: half a decade tick's, so the two time marks
/// below the axis differ by their length, and only a decade has a label.
pub const BEAT_TICK: f32 = TAPS.beat_tick;

/// The x of each beat tick drawn: each at least `beat_gap` from the one
/// drawn before it, so the long notes near the axis end do not crowd
/// (module-faces.md, The taps face, Beat ticks).
pub fn beat_ticks(layout: &FaceLayout, beats: &[f32]) -> Vec<f32> {
    let mut drawn: Vec<f32> = Vec::new();
    for &at in beats {
        let x = along(layout, at);
        if drawn.last().is_none_or(|last| x - last >= TAPS.beat_gap) {
            drawn.push(x);
        }
    }
    drawn
}

/// A rectangle from `x - width / 2` to `x + width / 2`, `from` down to `to`.
fn upright(x: f32, from: f32, to: f32, width: f32, colour: Color) -> Shape {
    let (top, bottom) = (from.min(to), from.max(to));
    Shape::new(
        Rect::new(Point::new(x - width * 0.5, top), Size::new(width, bottom - top)),
        0.0,
        colour,
        Color::TRANSPARENT,
        0.0,
    )
}

/// The dot on the top of a white stem at `top`, kept inside the plot.
fn stem_head(layout: &FaceLayout, top: Point, colour: Color) -> Shape {
    let size = TAPS.stem_head;
    let y = top.y.max(layout.plot.y + size * 0.5);
    let dot = Outline::centred(Point::new(top.x, y), [size; 2], size * 0.5);
    Shape::new(dot.rect, dot.radius, colour, Color::TRANSPARENT, 0.0)
}

/// How far a stem at index `i` may reach to a side, in world units: a third
/// of the way to its nearest neighbour, so an early or late copy never
/// passes the next one and two smeared ones never touch.
fn reach(xs: &[f32], i: usize) -> f32 {
    let before = i.checked_sub(1).map(|j| xs[i] - xs[j]);
    let after = xs.get(i + 1).map(|next| next - xs[i]);
    before.into_iter().chain(after).fold(f32::INFINITY, f32::min) / 3.0
}

/// One solid stem from the axis to `top`, as its kind draws it, with at most
/// `reach` to each side.
fn solid_stem(layout: &FaceLayout, stem: &EchoStem, top: Point, reach: f32, colour: Color, shapes: &mut Vec<Shape>) {
    let axis = axis_y(layout);
    let (offset, width) = match stem.kind {
        EchoKind::Plain => (0.0, TAPS.stem_width),
        EchoKind::Adrift(share) => {
            let most = TAPS.adrift.min(reach);
            (share.clamp(-1.0, 1.0) * most, TAPS.stem_width)
        }
        EchoKind::Smeared(share) => {
            let wide = TAPS.stem_width + (TAPS.smear - TAPS.stem_width) * share.clamp(0.0, 1.0);
            (0.0, wide.min(reach * 2.0).max(TAPS.stem_width))
        }
        EchoKind::Dulled(share) => {
            let thin = TAPS.crowd_width;
            (0.0, thin + (TAPS.stem_width - thin) * share.clamp(0.0, 1.0))
        }
    };
    shapes.push(upright(top.x + offset, axis, top.y, width, colour));
}

/// Which stems are drawn: each holding a handle, and each other whose
/// neighbours on both sides are at least [`FaceTaps::stem_gap`] away, up
/// to [`MAX_STEMS`]. The rest merge into the falling line. The gaps are in
/// world units, so the same stems merge at every zoom.
pub fn drawn_stems(layout: &FaceLayout, stems: &[EchoStem]) -> Vec<bool> {
    let xs: Vec<f32> = stems.iter().map(|stem| along(layout, stem.at)).collect();
    let mut count = 0;
    (0..stems.len())
        .map(|i| {
            let apart = |j: usize| (xs[i] - xs[j]).abs() >= TAPS.stem_gap;
            let alone = (i == 0 || apart(i - 1)) && (i + 1 == stems.len() || apart(i + 1));
            let drawn = stems[i].holds_handle || (alone && count < MAX_STEMS);
            count += usize::from(drawn);
            drawn
        })
        .collect()
}

/// The still picture, into the control buffer: under the stems, the bands,
/// the axis, and its decade ticks; the stems that stay apart, a negative
/// one hollow and below the axis; each run of merged stems as a dashed
/// falling line through their sizes, above the axis, and a cap at the last
/// echo; and over all, the shown handles. At the Reduced step (`full`
/// false) the axis and the first echo, with the All-Pass's stem at 0
/// before it, which shows the sign (rule 7).
pub(crate) fn build(
    layout: &FaceLayout,
    picture: &EchoPicture,
    bands: &[[f32; 2]],
    full: bool,
    style: &Style,
    out: &mut super::Picture<'_>,
) {
    let plot = layout.plot;
    let axis = axis_y(layout);
    let shapes = &mut *out.shapes;
    if full {
        if let Some(sweep) = picture.sweep {
            let [from, to] = sweep.band.map(|at| along(layout, at));
            shapes.push(Shape::new(
                Rect::new(Point::new(from, plot.y), Size::new(to - from, axis - plot.y)),
                0.0,
                style.faces.taps.sweep,
                style.surfaces.text_dim,
                TAPS.sweep_edge,
            ));
        }
        super::band_shapes(layout, bands, style, shapes);
    }
    shapes.push(Shape::new(
        Rect::new(
            Point::new(plot.x, axis - LINE.axis_width * 0.5),
            Size::new(plot.width, LINE.axis_width),
        ),
        0.0,
        style.faces.line.axis,
        Color::TRANSPARENT,
        0.0,
    ));
    for decade in picture.decades.iter().filter(|_| full) {
        let x = layout.at(decade.at, 0.0).x;
        shapes.push(upright(
            x,
            axis,
            axis + LINE.tick,
            LINE.tick_width,
            style.surfaces.text_dim,
        ));
    }
    // The beat ticks hang below the axis beside the decade ticks, half as
    // long: every time mark is below the axis and every echo above it, so
    // a tick never reads as an echo, by its side and not its colour.
    for x in beat_ticks(layout, &picture.beats).into_iter().filter(|_| full) {
        shapes.push(upright(
            x,
            axis,
            axis + BEAT_TICK,
            LINE.tick_width,
            style.surfaces.text_dim,
        ));
    }
    let colour = |stem: &EchoStem| {
        if stem.faded {
            style.surfaces.text_dim
        } else {
            style.signal(SignalRole::Audio)
        }
    };
    let drawn = if full {
        drawn_stems(layout, &picture.stems)
    } else {
        (0..picture.stems.len())
            .map(|i| i == 0 || i == picture.first_echo)
            .collect()
    };
    let xs: Vec<f32> = picture.stems.iter().map(|stem| along(layout, stem.at)).collect();
    for (i, stem) in picture.stems.iter().enumerate().filter(|(i, _)| drawn[*i]) {
        let top = stem_top(layout, stem.at, stem.level);
        // A copy off its even place keeps a tick there, below the axis with
        // the other time marks; a merged one has no place to be off.
        if let EchoKind::Adrift(share) = stem.kind
            && full
            && share != 0.0
        {
            let colour = style.surfaces.text_dim;
            shapes.push(upright(top.x, axis, axis + LINE.tick, LINE.tick_width, colour));
        }
        if stem.level < 0.0 && signed(layout) {
            let width = TAPS.hollow_width;
            shapes.push(Shape::new(
                Rect::new(Point::new(top.x - width * 0.5, axis), Size::new(width, top.y - axis)),
                0.0,
                Color::TRANSPARENT,
                colour(stem),
                TAPS.hollow_edge,
            ));
        } else {
            solid_stem(layout, stem, top, reach(&xs, i), colour(stem), shapes);
        }
    }
    if full {
        falling_line(layout, picture, &drawn, style, out);
    }
}

/// Handle `index`'s shape at `place`: a short bar for one that only moves
/// up and down, else a dot. The hollow mark is a ring, so it is round.
pub(crate) fn handle_shape(
    layout: &FaceLayout,
    picture: &EchoPicture,
    index: usize,
    place: HandlePlace,
    style: &Style,
) -> Outline {
    let bar = picture.bars.get(index).copied().unwrap_or(false) && picture.hollow != Some(index);
    if bar {
        let radius = style.canvas.controls.handle_radius;
        Outline::centred(layout.handle_centre(place), style.faces.handle.bar, radius)
    } else {
        Outline::dot(layout.handle_rect(place))
    }
}

/// Handle `index`'s mark at `place`, as `mark` outlines it, in `colour`: a disc
/// or a bar, or the hollow mark's ring with an empty centre and its dashed
/// guide down to the axis, to the level the next pass comes back at; and the
/// end arrow when its value lies past the axis, on the handle's inner side,
/// pointing out, so it stays inside the plot.
pub(super) fn handle_mark(
    layout: &FaceLayout,
    picture: &EchoPicture,
    (index, place): (usize, HandlePlace),
    mark: Outline,
    colour: Color,
    style: &Style,
) -> Vec<Shape> {
    let centre = layout.handle_centre(place);
    let mut shapes = Vec::new();
    if picture.hollow == Some(index) {
        let foot = Point::new(centre.x, layout.plot.y + layout.plot.height);
        let top = Point::new(centre.x, mark.rect.y + mark.rect.height);
        let dashes = super::cut(&[(top, foot, true)], &style.faces.curve.lines.dash, LINE.tick_width);
        let dim = style.surfaces.text_dim;
        shapes.extend(
            dashes
                .into_iter()
                .map(|(from, to)| super::capsule(from, to, LINE.tick_width, dim)),
        );
        shapes.push(mark.gap(style.surfaces.face_well, style));
        shapes.push(Shape::new(
            mark.rect,
            mark.radius,
            Color::TRANSPARENT,
            colour,
            TAPS.ring,
        ));
    } else {
        shapes.extend(mark.mark(colour, style.surfaces.face_well, style));
    }
    if let Some(end) = picture.past.get(index).copied().flatten() {
        let direction = match end {
            End::Low => -1.0,
            End::High => 1.0,
        };
        let reach = super::HANDLE_SIZE * 0.5 + LINE.arrow_width;
        head(
            Point::new(centre.x - direction * reach, centre.y),
            direction,
            colour,
            &mut shapes,
        );
    }
    shapes
}

/// Each run of merged stems as one dashed line through their tops at
/// their sizes, |level|, so it never crosses the axis, in the colour of the
/// run's first stem; and an upright cap at the last merged echo. On the log
/// axis the line is a curve, since each top is at its true place.
fn falling_line(
    layout: &FaceLayout,
    picture: &EchoPicture,
    drawn: &[bool],
    style: &Style,
    out: &mut super::Picture<'_>,
) {
    let top = |stem: &EchoStem| layout.at(stem.at, height(layout, stem.level.abs()));
    let pattern = &style.faces.curve.lines.dash;
    let (width, min_px) = (TAPS.fall_width, style.canvas.trace.min_px);
    let mut last = None;
    let merged: Vec<usize> = (0..picture.stems.len()).filter(|&i| !drawn[i]).collect();
    for run in merged.chunk_by(|a, b| b - a == 1) {
        let stems = run.iter().map(|&i| &picture.stems[i]);
        let colour = if picture.stems[run[0]].faded {
            style.surfaces.text_dim
        } else {
            style.signal(SignalRole::Audio)
        };
        let points: Vec<Point> = stems.map(top).collect();
        let pieces: Vec<(Point, Point, bool)> = points.windows(2).map(|pair| (pair[0], pair[1], true)).collect();
        out.lines.extend(
            super::cut(&pieces, pattern, width)
                .into_iter()
                .map(|(from, to)| Segment::with_width(from, to, colour, layout.area, width, min_px)),
        );
        last = points.last().map(|&at| (at, colour));
    }
    if let Some((at, colour)) = last {
        out.over.push(upright(
            at.x,
            at.y - TAPS.cap * 0.5,
            at.y + TAPS.cap * 0.5,
            width,
            colour,
        ));
    }
}

/// Where a label sits against its anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Its left edge at the anchor: the axis's start label.
    Start,
    /// Centred on the anchor: a decade label.
    Centre,
    /// Its right edge at the anchor: the axis's end label.
    End,
}

/// The labels under the axis, in world units, each with its text and its
/// side: the two end labels, but for the first where a narrow signed face has
/// no room for both, and each decade label whose box lies
/// at least [`FaceTaps::label_room`] from the end labels' and from every
/// decade label already kept, left to right (module-faces.md, Decade
/// ticks).
pub fn labels<'a>(layout: &FaceLayout, picture: &'a EchoPicture) -> Vec<(&'a str, Point, Side)> {
    let size = crate::tile_text::LABEL_SIZE;
    let y = plot_bottom(layout) + LINE.tick + size * super::LINE_HEIGHT * 0.5;
    let (left, right) = (layout.plot.x, layout.plot.x + layout.plot.width);
    let width = |text: &str| crate::scene::text_width(text, size);
    let mut kept: Vec<[f32; 2]> = vec![
        [left, left + width(&picture.ends[0])],
        [right - width(&picture.ends[1]), right],
    ];
    let mut labels = Vec::new();
    // The direct sound's column can leave a narrow face no room for both.
    if !signed(layout) || kept[0][1] + TAPS.label_room <= kept[1][0] {
        labels.push((picture.ends[0].as_str(), Point::new(left, y), Side::Start));
    }
    labels.push((picture.ends[1].as_str(), Point::new(right, y), Side::End));
    labels.extend(direct_label(layout, picture));
    for decade in &picture.decades {
        let x = layout.at(decade.at, 0.0).x;
        let half = width(&decade.label) * 0.5;
        let room = TAPS.label_room;
        let clear = kept
            .iter()
            .all(|&[from, to]| x + half + room <= from || x - half - room >= to);
        if clear {
            kept.push([x - half, x + half]);
            labels.push((decade.label.as_str(), Point::new(x, y), Side::Centre));
        }
    }
    labels
}

/// The name of the sound at time 0. On a signed face it is in the row of
/// the axis's labels, under its column. On another it is to the right of its
/// stem's tip, left out where another stem, or a sweep's band, comes under
/// it, so nothing cuts its words; and with no stem at 0.
fn direct_label<'a>(layout: &FaceLayout, picture: &'a EchoPicture) -> Option<(&'a str, Point, Side)> {
    let name = picture.direct?;
    if signed(layout) {
        let y = plot_bottom(layout) + LINE.tick + crate::tile_text::LABEL_SIZE * super::LINE_HEIGHT * 0.5;
        return Some((name, Point::new(along(layout, BEFORE_AXIS), y), Side::Centre));
    }
    let (stem, others) = picture.stems.split_first().filter(|(stem, _)| stem.at <= 0.0)?;
    let size = crate::tile_text::LABEL_SIZE;
    let from = layout.at(0.0, 0.0).x + super::HANDLE_SIZE * 0.5 + LINE.tick;
    let end = from + crate::scene::text_width(name, size) + LINE.tick;
    let first = others.iter().map(|other| other.at);
    let band = picture.sweep.map(|sweep| sweep.band[0]);
    if first
        .chain(band)
        .any(|at| along(layout, at) - TAPS.stem_head * 0.5 < end)
    {
        return None;
    }
    let half = size * super::LINE_HEIGHT * 0.5;
    let tip = layout.at(0.0, height(layout, stem.level)).y;
    let y = tip.min(axis_y(layout) - half).max(layout.plot.y + half);
    Some((name, Point::new(from, y), Side::Start))
}

#[cfg(test)]
mod tests;
