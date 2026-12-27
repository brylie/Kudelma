//! A lane face: gates that have a length, as boxes on a time axis from left
//! to right (module-faces.md, The lane form). What comes in stands above
//! what goes out. The boxes follow what the module measures, so the overlay
//! draws them and the still picture is the well alone.

use super::{FaceLayout, WELL_PADDING, capsule};
use crate::scene::text_width;
use crate::tile_text::LABEL_SIZE;
use kudelma_style::Style;
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// In how many steps the box that stands for more gates fades away.
const FADE_STEPS: usize = 12;

/// How high a handle stands on the lower row, as a share of the plot: the
/// row's middle.
pub const ROW_MIDDLE: f32 = 0.22;

/// How far from the middle two handles of one box stand, one over it and one
/// under, so a short box leaves both in reach.
pub const ROW_APART: f32 = 0.13;

/// The word at the gate expected next.
const NEXT: &str = "next";

/// What a box stands for, which sets its row and its look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneLook {
    /// A gate that came in: hollow, in the upper row.
    In,
    /// The gate expected next: hollow and dim, in the upper row.
    Next,
    /// A gate that goes out: filled, in the lower row.
    Out,
    /// A gate that did not go out: hollow and dim, in the lower row.
    Unplayed,
    /// More gates than the face draws: a filled box that fades away.
    More,
}

/// How the boxes stand (module-faces.md, The lane form).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LaneLayout {
    /// Two rows: what comes in above, what goes out below.
    #[default]
    Two,
    /// One row as high as the plot.
    One,
    /// One row of events with no length, each a square with its middle where
    /// the event is.
    Events,
}

/// One gate on the axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaneMark {
    /// What it stands for.
    pub look: LaneLook,
    /// Where it starts, as a share of the axis. It may pass 1.
    pub from: f32,
    /// Where it ends, as a share of the axis. It may pass 1.
    pub to: f32,
}

/// The part of a lane face the app builds with its handles.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LanePicture {
    /// How the boxes stand.
    pub form: LaneLayout,
    /// How long the axis is, in the module's own unit: what a modulated
    /// handle is placed on.
    pub window: f32,
    /// Where each modulated handle would stand now, on the plot: a dashed
    /// line across the lower row, or an arrow for one past the axis's end.
    pub live: Vec<[f32; 2]>,
}

/// What a lane face shows live.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LaneLive {
    /// Every gate, in the order they are drawn.
    pub marks: Vec<LaneMark>,
    /// The lines of the grid, as shares of the axis. One that is true has an
    /// event that goes out on it.
    pub lines: Vec<(f32, bool)>,
    /// The wait before a gate goes out, as shares of the axis.
    pub wait: Option<[f32; 2]>,
    /// The mark that sounds, by its index, and where now is, as a share of
    /// the axis; none while nothing sounds.
    pub now: Option<(usize, f32)>,
    /// Where now is on a face that shows it all the time, as a share of the
    /// axis.
    pub playhead: Option<f32>,
    /// What stands beside the gate that came in: "In 84.0 ms".
    pub came: String,
    /// The words under the rows.
    pub words: String,
}

/// The upper row and the lower one, over the plot's whole width. A face with
/// one row has it twice, and events have one as high as their squares.
fn rows(layout: &FaceLayout, form: LaneLayout, style: &Style) -> [Rect; 2] {
    let (plot, gap) = (layout.plot, style.faces.lane.gap);
    match form {
        LaneLayout::Two => {}
        LaneLayout::One => return [plot; 2],
        LaneLayout::Events => {
            let side = style.faces.lane.event.min(plot.height);
            let y = plot.y + (plot.height - side) * 0.5;
            return [Rect::new(Point::new(plot.x, y), Size::new(plot.width, side)); 2];
        }
    }
    let height = ((plot.height - gap) * 0.5).max(0.0);
    [plot.y, plot.y + height + gap].map(|y| Rect::new(Point::new(plot.x, y), Size::new(plot.width, height)))
}

/// Where a mark stands in its row, at least `faces.lane.least` wide, so a
/// short gate shows. A mark past the axis's end stops there, and one that
/// starts past it is not drawn.
fn place(mark: &LaneMark, form: LaneLayout, [upper, lower]: [Rect; 2], style: &Style) -> Option<Rect> {
    if form == LaneLayout::Events {
        let middle = lower.x + mark.from * lower.width;
        let at = Point::new(middle - lower.height * 0.5, lower.y);
        return (0.0..=1.0)
            .contains(&mark.from)
            .then(|| Rect::new(at, Size::new(lower.height, lower.height)));
    }
    if !(0.0..1.0).contains(&mark.from) {
        return None;
    }
    let row = match mark.look {
        LaneLook::In | LaneLook::Next => upper,
        LaneLook::Out | LaneLook::Unplayed | LaneLook::More => lower,
    };
    let x = row.x + mark.from * row.width;
    let end = row.x + mark.to.min(1.0) * row.width;
    let width = (end - x).max(style.faces.lane.least).min(row.x + row.width - x);
    Some(Rect::new(Point::new(x, row.y), Size::new(width, row.height)))
}

/// How round the corners of the box `rect` are.
fn radius(rect: Rect, style: &Style) -> f32 {
    style.canvas.controls.track_radius.min(rect.width * 0.5)
}

/// A box in `fill` with an `edge`.
fn block(rect: Rect, fill: Color, edge: Option<Color>, style: &Style) -> Shape {
    let radius = radius(rect, style);
    let (edge, width) = edge.map_or((Color::TRANSPARENT, 0.0), |edge| (edge, style.faces.lane.line));
    Shape::new(rect, radius, fill, edge, width)
}

/// The gates that go out. Where they start less than `faces.lane.band`
/// apart they are one band, and where one runs into the next a hair of the
/// well stays between them, so they count as two.
fn outs(live: &LaneLive, form: LaneLayout, rows: [Rect; 2], style: &Style) -> Vec<Rect> {
    let mut drawn: Vec<Rect> = Vec::new();
    let mut started = f32::NEG_INFINITY;
    let marks = live.marks.iter().filter(|mark| mark.look == LaneLook::Out);
    for rect in marks.filter_map(|mark| place(mark, form, rows, style)) {
        let apart = rect.x - started;
        started = rect.x;
        match drawn.last_mut() {
            Some(last) if apart < style.faces.lane.band => {
                last.width = (rect.x + rect.width - last.x).max(last.width);
            }
            Some(last) => {
                last.width = last.width.min(rect.x - style.chrome.space.hair - last.x);
                drawn.push(rect);
            }
            None => drawn.push(rect),
        }
    }
    // The box that stands for more starts where the last may end.
    let more = live.marks.iter().find(|mark| mark.look == LaneLook::More);
    if let (Some(last), Some(more)) = (drawn.last_mut(), more.and_then(|mark| place(mark, form, rows, style))) {
        last.width = last.width.min(more.x - style.chrome.space.hair - last.x);
    }
    drawn
}

/// A hollow box for `mark` with its edge in `edge`. One that goes on past
/// the axis's end has no right side there, so it does not look as if it
/// ended.
fn hollow(mark: &LaneMark, rect: Rect, edge: Color, style: &Style) -> impl Iterator<Item = Shape> {
    let open = (mark.to > 1.0).then(|| {
        let width = (radius(rect, style) + style.faces.lane.line).min(rect.width * 0.5);
        let at = Point::new(rect.x + rect.width - width, rect.y);
        // Over the side and its corners, and over the ends of the two lines.
        // A hair wider, so none of the side's soft edge is left.
        let cover = Rect::new(at, Size::new(width, rect.height)).expand(style.chrome.space.hair);
        Shape::new(cover, 0.0, style.surfaces.well, Color::TRANSPARENT, 0.0)
    });
    std::iter::once(block(rect, Color::TRANSPARENT, Some(edge), style)).chain(open)
}

/// Everything a lane face draws but its words and its handles. `handles` is
/// true while the handles show: a gate that did not go out is there only to
/// hold its handle, so it shows with it.
pub(crate) fn marks(
    layout: &FaceLayout,
    picture: &LanePicture,
    live: &LaneLive,
    handles: bool,
    style: &Style,
) -> Vec<Shape> {
    let form = picture.form;
    let rows = rows(layout, form, style);
    let (gate, dim) = (style.roles.gate, style.surfaces.text_dim);
    let line = style.faces.lane.line;
    let mut shapes = grid(layout, live, style);
    if let Some(wait) = live.wait {
        let [from, to] = wait.map(|share| rows[1].x + share.clamp(0.0, 1.0) * rows[1].width);
        // An event's square is hollow, so its wait starts at its side.
        let side = if form == LaneLayout::Events {
            rows[1].height * 0.5
        } else {
            0.0
        };
        let y = rows[1].y + rows[1].height * 0.5;
        if from + side < to {
            shapes.push(capsule(Point::new(from + side, y), Point::new(to, y), line, dim));
        }
    }
    // An event is a point in time, so its square stays whole and the white line
    // goes behind it. A gate has a length, and the line crosses it.
    let events = form == LaneLayout::Events;
    if events {
        shapes.extend(playhead(layout, live, style));
    }
    shapes.extend(
        outs(live, form, rows, style)
            .into_iter()
            .map(|rect| block(rect, gate, None, style)),
    );
    for mark in &live.marks {
        let Some(rect) = place(mark, form, rows, style) else {
            continue;
        };
        match mark.look {
            LaneLook::Out => {}
            // A square that went out covers the one it came from.
            LaneLook::In if covered(live, mark, form, rows, style) => {}
            LaneLook::In if events => shapes.push(block(rect, style.surfaces.well, Some(gate), style)),
            LaneLook::In => shapes.extend(hollow(mark, rect, gate, style)),
            LaneLook::Unplayed if handles => shapes.extend(hollow(mark, rect, dim, style)),
            LaneLook::Unplayed => {}
            LaneLook::Next => {
                // The flag's pole goes through both rows: the step ends here.
                let foot = rows[1].y + rows[1].height;
                let x = rect.x + line * 0.5;
                shapes.push(capsule(Point::new(x, rect.y), Point::new(x, foot), line, dim));
                shapes.extend(hollow(mark, rect, dim, style));
            }
            LaneLook::More => shapes.extend(fading(rect, gate, style)),
        }
    }
    shapes.extend(now(live, form, rows, style));
    if !events {
        shapes.extend(playhead(layout, live, style));
    }
    shapes.extend(moved(picture, layout, rows[1], style));
    shapes
}

/// The white line where now is, on a face that has one.
fn playhead(layout: &FaceLayout, live: &LaneLive, style: &Style) -> Vec<Shape> {
    let Some(at) = live.playhead else {
        return Vec::new();
    };
    let (plot, width) = (layout.plot, style.faces.lane.now);
    let x = plot.x + at.clamp(0.0, 1.0) * plot.width - width * 0.5;
    let x = x.clamp(plot.x, plot.x + plot.width - width);
    white_line(x, (plot.y, plot.height), style).into_iter().collect()
}

/// The box that stands for more gates, which fades away to its end. Its
/// first corners are round, as every box's are.
fn fading(rect: Rect, colour: Color, style: &Style) -> impl Iterator<Item = Shape> {
    let width = rect.width / FADE_STEPS as f32;
    let radius = radius(rect, style);
    (0..FADE_STEPS).map(move |step| {
        let at = Point::new(rect.x + step as f32 * width, rect.y);
        let strength = 1.0 - (step + 1) as f32 / (FADE_STEPS + 1) as f32;
        // How far the round corner cuts into this piece, at its middle.
        let across = (radius - (step as f32 + 0.5) * width).max(0.0);
        let cut = radius - (radius * radius - across * across).sqrt();
        let piece = Rect::new(Point::new(at.x, at.y + cut), Size::new(width, rect.height - 2.0 * cut));
        Shape::new(piece, 0.0, colour.faded(strength), Color::TRANSPARENT, 0.0)
    })
}

/// What sounds, in white: the whole box where it is narrower than
/// `faces.lane.wide`, and else a line in it where now is. White is hard to
/// see on a gate's yellow, so the line has a gap of the well round it and
/// stands a little over and under its box.
fn now(live: &LaneLive, form: LaneLayout, rows: [Rect; 2], style: &Style) -> Vec<Shape> {
    let sounds = live.now.and_then(|(index, at)| {
        let mark = live.marks.get(index)?;
        Some((place(mark, form, rows, style)?, at))
    });
    let Some((rect, at)) = sounds else {
        return Vec::new();
    };
    let lane = &style.faces.lane;
    if rect.width < lane.wide {
        return vec![block(rect, style.faces.now, None, style)];
    }
    let x = rows[1].x + at * rows[1].width - lane.now * 0.5;
    let x = x.clamp(rect.x, rect.x + rect.width - lane.now);
    let gap = style.faces.handle.gap;
    white_line(x, (rect.y - gap, rect.height + 2.0 * gap), style).to_vec()
}

/// An upright white line from `x`, `height` high from `top`, with a gap of
/// the well round it.
fn white_line(x: f32, (top, height): (f32, f32), style: &Style) -> [Shape; 2] {
    let (width, gap) = (style.faces.lane.now, style.faces.handle.gap);
    let upright = |x: f32, width: f32, colour: Color| {
        let line = Rect::new(Point::new(x, top), Size::new(width, height));
        Shape::new(line, 0.0, colour, Color::TRANSPARENT, 0.0)
    };
    [
        upright(x - gap, width + 2.0 * gap, style.surfaces.well),
        upright(x, width, style.faces.now),
    ]
}

/// The lines of the grid over the whole plot, in the gate's colour where an
/// event goes out.
fn grid(layout: &FaceLayout, live: &LaneLive, style: &Style) -> Vec<Shape> {
    let (plot, line) = (layout.plot, style.faces.lane.line);
    let upright = |&(share, lit): &(f32, bool)| {
        let x = (plot.x + share * plot.width - line * 0.5).clamp(plot.x, plot.x + plot.width - line);
        let colour = if lit { style.roles.gate } else { style.faces.grid };
        let rect = Rect::new(Point::new(x, plot.y), Size::new(line, plot.height));
        Shape::new(rect, 0.0, colour, Color::TRANSPARENT, 0.0)
    };
    live.lines.iter().map(upright).collect()
}

/// True where the event that `mark` came in as went out so close by that the
/// two squares would touch.
fn covered(live: &LaneLive, mark: &LaneMark, form: LaneLayout, rows: [Rect; 2], style: &Style) -> bool {
    let at = |mark: &LaneMark| place(mark, form, rows, style).map(|rect| rect.x);
    let out = live.marks.iter().find(|mark| mark.look == LaneLook::Out);
    form == LaneLayout::Events
        && at(mark)
            .zip(out.and_then(at))
            .is_some_and(|(came, went)| went - came < rows[1].height)
}

/// A dashed line across the lower row where each modulated handle would
/// stand, with a gap of the well round it, since its colour is hard to see
/// on a gate's yellow. One arrow at the axis's end stands for all past it.
fn moved(picture: &LanePicture, layout: &FaceLayout, row: Rect, style: &Style) -> Vec<Shape> {
    let (colour, width) = (style.roles.assignment, style.canvas.controls.live_shape_line);
    let mut shapes = Vec::new();
    for &[x, y] in picture.live.iter().filter(|[x, _]| *x <= 1.0) {
        let x = layout.at(x, y).x;
        let ends = [Point::new(x, row.y), Point::new(x, row.y + row.height)];
        let wide = width + 2.0 * style.faces.handle.gap;
        let gap = Rect::new(Point::new(x - wide * 0.5, row.y), Size::new(wide, row.height));
        shapes.push(Shape::new(gap, 0.0, style.surfaces.well, Color::TRANSPARENT, 0.0));
        let dashes = crate::controls::live_dashes(&ends, style).into_iter();
        shapes.extend(dashes.map(|(from, to)| capsule(from, to, width, colour)));
    }
    if picture.live.iter().any(|[x, _]| *x > 1.0) {
        let middle = Point::new(row.x + row.width, row.y + row.height * 0.5);
        super::number_line::head(middle, 1.0, colour, &mut shapes);
    }
    shapes
}

/// The words in the upper row: how long the gate that came in was, beside
/// its box or in it, and "next" after the gate expected next, or before it
/// where there is no room after. Each only where it has room, with the point
/// its left end stands on. A face with one row has none.
pub(crate) fn upper_words<'a>(layout: &FaceLayout, live: &'a LaneLive, style: &Style) -> Vec<(&'a str, Point)> {
    if live.came.is_empty() {
        return Vec::new();
    }
    let both = rows(layout, LaneLayout::Two, style);
    let upper = both[0];
    let middle = upper.y + upper.height * 0.5;
    let width = |text: &str| text_width(text, LABEL_SIZE);
    let gap = style.faces.lane.words;
    let found = |look: LaneLook| {
        let mark = live.marks.iter().find(|mark| mark.look == look)?;
        place(mark, LaneLayout::Two, both, style)
    };
    let end = layout.area.x + layout.area.width - WELL_PADDING;
    let next = found(LaneLook::Next);
    let mut words: Vec<(&str, Point)> = Vec::new();
    let came = found(LaneLook::In);
    let (left, inside) = came.map_or((upper.x, 0.0), |came| (came.x, came.width));
    let after = if came.is_some() { left + inside + gap } else { left };
    let room = next.map_or(end, |next| next.x - gap);
    let wanted = width(&live.came);
    if after + wanted <= room {
        words.push((&live.came, Point::new(after, middle)));
    } else if wanted + 2.0 * gap <= inside {
        words.push((&live.came, Point::new(left + gap, middle)));
    }
    if let Some(next) = next {
        // Where the length that came in ends, beside its box or in it.
        let taken = words.first().map_or(after, |(_, at)| (at.x + wanted + gap).max(after));
        let (behind, before) = (next.x + next.width + gap, next.x - gap - width(NEXT));
        if behind + width(NEXT) <= end {
            words.push((NEXT, Point::new(behind, middle)));
        } else if before >= taken {
            words.push((NEXT, Point::new(before, middle)));
        }
    }
    words
}

/// The plot of a lane face: it starts at the well's own padding, since every
/// handle stands on the lower row.
pub(super) fn plot(layout: &FaceLayout) -> Rect {
    let plot = layout.plot;
    let rise = (plot.y - layout.area.y - WELL_PADDING).max(0.0);
    Rect::new(
        Point::new(plot.x, plot.y - rise),
        Size::new(plot.width, plot.height + rise),
    )
}

#[cfg(test)]
mod tests;
