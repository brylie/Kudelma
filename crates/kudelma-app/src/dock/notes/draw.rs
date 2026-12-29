//! The note editor's picture (note-editor.md, What it shows).

use super::layout::{Layout, cut};
use super::strip::Strip;
use super::{Phrase, SEMITONES, View};
use crate::{App, style};
use kudelma_core::Note;
use kudelma_style::DARK;
use kudelma_ui::paint::{Align, Quad, TextPainter, TextRun, Vertical};
use kudelma_ui_core::{Color, Point, Rect, Size};

/// A box with no border.
fn fill(rect: Rect, colour: Color, radius: f32) -> Quad {
    Quad {
        rect,
        fill: colour,
        border: Color::TRANSPARENT,
        border_width: 0.0,
        radius,
        angle: 0.0,
        relief: Default::default(),
    }
}

/// Paints the phrase the dock shows, in `bounds`.
pub(super) fn paint(app: &App, bounds: Rect, over: Option<Point>, boxed: Option<Rect>, painter: &mut dyn TextPainter) {
    let Some(phrase) = app.phrase() else { return };
    let view = &app.session.dock.notes;
    let layout = Layout::new(view, &phrase.rows, bounds);
    let now = app.phrase_now();
    rows(&layout, painter);
    lines(&phrase, view, &layout, painter);
    past_the_end(&phrase, &layout, painter);
    // The selected notes go over the others, so a ring is never half hidden.
    for chosen in [false, true] {
        for (at, note) in phrase.notes().iter().enumerate() {
            if view.selected.contains(&at) == chosen {
                let focused = view.at == Some(at) && !view.below && app.dock_has_focus() && app.focus_by_key;
                let state = Shown {
                    sounds: now.sounds(at),
                    silent: note.start >= phrase.end(),
                    chosen,
                    focused,
                    held: focused && view.held,
                };
                note_bar(&layout, note, state, painter);
            }
        }
    }
    let sounding = |row: usize| {
        let mut notes = phrase.notes().iter().enumerate();
        notes.any(|(at, note)| now.sounds(at) && layout.ladder.nearest(note.pitch * SEMITONES) == row)
    };
    out_of_view(&phrase, &layout, |at| now.sounds(at), painter);
    let noted = || Some(phrase.notes().get(view.at?)?.pitch);
    let named = over.map(|at| layout.semitone(at.y) / SEMITONES).or_else(noted);
    keys(&layout, sounding, named, painter);
    let on = view
        .at
        .filter(|_| view.below && app.dock_has_focus() && app.focus_by_key);
    if let Some(area) = boxed {
        selection_box(area, painter);
    }
    below_bars(&phrase, view, &layout, |at| now.sounds(at), on, painter);
    ruler(&phrase, &layout, bounds, painter);
    let place = (app.phrase_runs() || now.place > 0.0).then(|| {
        if app.motion_reduced() {
            (now.place / phrase.beat()).floor() * phrase.beat()
        } else {
            now.place
        }
    });
    if let Some(loop_strip) = Strip::new(&phrase, &layout, view) {
        strip(&phrase, &loop_strip, |at| now.sounds(at), painter);
        if let Some(line) = place.and_then(|place| loop_strip.now(place)) {
            painter.quad(fill(line, DARK.faces.now, 0.0));
        }
    }
    end_grip(&phrase, &layout, painter);
    if let Some(place) = place {
        upright(&layout, place, DARK.faces.now, style::DOCK.ring, true, painter);
        let tip = Point::new(
            (layout.x(place) + style::DOCK.ring * 0.5).round(),
            layout.ruler.y + style::DOCK.mark[1],
        );
        if layout.notes.x <= tip.x {
            arrow(tip, Way::Down, style::DOCK.mark, DARK.faces.now, layout.ruler, painter);
        }
    }
}

/// The box that a drag draws to select notes: the canvas's own marquee.
fn selection_box(area: Rect, painter: &mut dyn TextPainter) {
    let canvas = &DARK.canvas;
    painter.quad(fill(area, canvas.marquee, 0.0));
    let wide = canvas.marquee_edge_width;
    let [on, off] = canvas.marquee_dash;
    let (right, bottom) = (area.x + area.width, area.y + area.height);
    for across in [true, false] {
        let long = if across { area.width } else { area.height };
        let mut at = 0.0;
        while at < long {
            let dash = on.min(long - at);
            let ends = if across {
                [(area.x + at, area.y), (area.x + at, bottom - wide)]
            } else {
                [(area.x, area.y + at), (right - wide, area.y + at)]
            };
            let size = if across {
                Size::new(dash, wide)
            } else {
                Size::new(wide, dash)
            };
            for (x, y) in ends {
                painter.quad(fill(Rect::new(Point::new(x, y), size), canvas.marquee_edge, 0.0));
            }
            at += on + off;
        }
    }
}

/// The strip of the whole loop, a sunk well as the patch map is, with a line
/// round what is in view.
fn strip(phrase: &Phrase, strip: &Strip, sounds: impl Fn(usize) -> bool, painter: &mut dyn TextPainter) {
    painter.quad(fill(strip.rect, DARK.surfaces.face_well, 0.0));
    for (at, bar) in strip.notes(phrase) {
        let colour = if sounds(at) {
            DARK.roles.light_on
        } else {
            DARK.roles.pitch
        };
        painter.quad(fill(bar, colour, 0.0));
    }
    painter.quad(Quad {
        border: style::TEXT,
        border_width: DARK.canvas.map.view_edge,
        ..fill(strip.window(), Color::TRANSPARENT, DARK.canvas.map.radius)
    });
}

/// The rows, those outside the scale darker, or those of the black keys where
/// the scale has every note.
fn rows(layout: &Layout, painter: &mut dyn TextPainter) {
    let surfaces = DARK.surfaces;
    painter.quad(fill(layout.notes, surfaces.face_well, 0.0));
    for at in layout.rows() {
        let row = layout.ladder.row(at);
        let Some(area) = layout.row(at, layout.notes.x, layout.notes.width) else {
            continue;
        };
        if row.dark {
            painter.quad(fill(area, surfaces.slot, 0.0));
        }
        // A line under each root, as an octave is what the eye counts in. Where
        // no darker rows tell the others apart, each has a line, and that of the
        // root is the stronger.
        let few = layout.ladder.few;
        if row.root || few {
            let y = layout.y(row.semitone) + layout.row_height * 0.5;
            let line = Rect::new(
                Point::new(layout.notes.x, y),
                Size::new(layout.notes.width, style::RULE),
            );
            if let Some(line) = cut(line, layout.notes) {
                let colour = if row.root && few { style::EDGE } else { DARK.faces.grid };
                painter.quad(fill(line, colour, 0.0));
            }
        }
    }
}

/// A line over the notes at `time`, and through the ruler too with `ruler`.
fn upright(layout: &Layout, time: f32, colour: Color, width: f32, ruler: bool, painter: &mut dyn TextPainter) {
    let (top, height) = if ruler {
        (layout.ruler.y, layout.ruler.height + layout.notes.height)
    } else {
        (layout.notes.y, layout.notes.height)
    };
    let x = layout.x(time);
    if x >= layout.notes.x && x < layout.notes.x + layout.notes.width {
        let rect = Rect::new(Point::new(x.round(), top), Size::new(width, height));
        painter.quad(fill(rect, colour, 0.0));
    }
}

/// Every `step` that is in view, by its number from the start.
fn every(layout: &Layout, step: f32) -> impl Iterator<Item = u32> + use<> {
    let first = (layout.time(layout.notes.x) / step).ceil().max(0.0) as u32;
    let last = (layout.time(layout.notes.x + layout.notes.width) / step)
        .floor()
        .max(0.0) as u32;
    first..=last
}

/// The lines of the bars, of the beats, and of Snap where it is finer, each
/// kind while there is room for it.
fn lines(phrase: &Phrase, view: &View, layout: &Layout, painter: &mut dyn TextPainter) {
    let (bar, beat) = (phrase.bar(), phrase.beat());
    let grid = DARK.faces.grid;
    let faint = grid.faded(style::DOCK.fine);
    let snap = view.snap.step(bar, beat).filter(|step| *step < beat);
    let fits = |step: &f32| step * layout.per_quarter() >= style::DOCK.line_apart;
    let kinds = [(snap, faint), (Some(beat), grid), (Some(bar), style::EDGE)];
    for (step, colour) in kinds {
        if let Some(step) = step.filter(fits) {
            for at in every(layout, step) {
                upright(layout, at as f32 * step, colour, style::RULE, false, painter);
            }
        }
    }
}

/// The plain ground of the dock after `end`, over `area`.
fn shade_past(end: f32, layout: &Layout, area: Rect, painter: &mut dyn TextPainter) {
    let x = layout.x(end);
    let right = area.x + area.width;
    let shade = Rect::new(Point::new(x, area.y), Size::new((right - x).max(0.0), area.height));
    if let Some(shade) = cut(shade, area) {
        painter.quad(fill(shade, style::DOCK_FILL, 0.0));
    }
}

/// The end of the loop. After it is the plain ground of the dock, with no
/// rows and no lines.
fn past_the_end(phrase: &Phrase, layout: &Layout, painter: &mut dyn TextPainter) {
    shade_past(phrase.end(), layout, layout.notes, painter);
    upright(layout, phrase.end(), style::TEXT_DIM, style::RULE, true, painter);
}

/// The grip of the loop's end in the ruler, with two lines across it, so it
/// looks like a thing to take hold of and not like the now line.
fn end_grip(phrase: &Phrase, layout: &Layout, painter: &mut dyn TextPainter) {
    let Some(grip) = layout.end_grip(phrase.end()) else {
        return;
    };
    let Some(grip) = cut(grip, layout.ruler) else { return };
    painter.quad(fill(grip, style::TEXT_DIM, 0.0));
    let (middle, half) = (grip.center(), grip.height * 0.2);
    for x in [middle.x - style::RULE * 1.5, middle.x + style::RULE * 0.5] {
        let line = Rect::new(
            Point::new(x.round(), middle.y - half),
            Size::new(style::RULE, half * 2.0),
        );
        if let Some(line) = cut(line, grip) {
            painter.quad(fill(line, style::DOCK_FILL, 0.0));
        }
    }
}

/// The bars under the notes: a stem as high as the note is loud, or as its
/// chance is, with a head. A selected note's head has a ring, as the note has, and the one the
/// keys are `on` the ring of the focus.
fn below_bars(
    phrase: &Phrase,
    view: &View,
    layout: &Layout,
    sounds: impl Fn(usize) -> bool,
    on: Option<usize>,
    painter: &mut dyn TextPainter,
) {
    let below = layout.below;
    if below.height <= 0.0 {
        return;
    }
    painter.quad(fill(below, DARK.surfaces.face_well, 0.0));
    shade_past(phrase.end(), layout, below, painter);
    let end = Rect::new(
        Point::new(layout.x(phrase.end()).round(), below.y),
        Size::new(style::RULE, below.height),
    );
    if let Some(end) = cut(end, below) {
        painter.quad(fill(end, style::TEXT_DIM, 0.0));
    }
    let rule = Rect::new(below.position(), Size::new(below.width, style::RULE));
    painter.quad(fill(rule, style::EDGE, 0.0));
    let left = Rect::new(
        Point::new(layout.keys.x, below.y),
        Size::new(layout.keys.width, below.height),
    );
    painter.quad(fill(left, style::DOCK_FILL, 0.0));
    for (words, share) in [("100", 1.0), ("0", 0.0)] {
        let y = layout.share_y(share);
        let half = style::SMALL_TEXT.size * 0.5;
        let y = y.clamp(below.y + half, below.y + below.height - half);
        let at = Point::new(left.x + left.width - style::SPACE_SMALL, y);
        text(painter, words, at, Align::Right, style::TEXT_DIM, left);
    }
    let ([wide, high], stem) = (style::DOCK.head, style::DOCK.stem);
    let xs = layout.bars(phrase.notes(), phrase.end());
    for chosen in [false, true] {
        for (at, (note, x)) in phrase.notes().iter().zip(&xs).enumerate() {
            if view.selected.contains(&at) != chosen {
                continue;
            }
            let colour = if sounds(at) {
                DARK.roles.light_on
            } else {
                DARK.roles.pitch
            };
            let silent = note.start >= phrase.end();
            let colour = if silent { colour.faded(style::DOCK.past) } else { colour };
            let (x, y) = (x.round(), layout.share_y(view.shows.of(note)).round());
            let body = Rect::new(
                Point::new(x - stem * 0.5, y),
                Size::new(stem, below.y + below.height - y),
            );
            let head = Rect::new(Point::new(x - wide * 0.5, y - high * 0.5), Size::new(wide, high));
            if let Some(body) = cut(body, below) {
                painter.quad(fill(body, colour, 0.0));
            }
            let (colour_of_ring, ring) = if on == Some(at) {
                (DARK.roles.focus, style::DOCK.ring_focus)
            } else {
                (DARK.roles.selection, style::DOCK.ring)
            };
            let out = ring + style::DOCK.ring_gap;
            if let Some(rect) = cut(around(head, out), below).filter(|_| chosen) {
                painter.quad(Quad {
                    border: colour_of_ring,
                    border_width: ring,
                    ..fill(rect, DARK.surfaces.slot, high * 0.5 + out)
                });
            }
            if let Some(head) = cut(head, below) {
                painter.quad(fill(head, colour, high * 0.5));
            }
        }
    }
}

/// How a note is drawn.
#[derive(Debug, Clone, Copy)]
struct Shown {
    sounds: bool,
    silent: bool,
    chosen: bool,
    focused: bool,
    held: bool,
}

/// The way an arrowhead points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Left,
    Right,
    Up,
    Down,
}

/// An arrowhead with its tip at `tip`, as wide across and as long as `size`,
/// inside `clip`.
fn arrow(tip: Point, way: Way, size: [f32; 2], colour: Color, clip: Rect, painter: &mut dyn TextPainter) {
    let [wide, long] = size;
    for step in 0..long as u32 {
        let from = step as f32;
        let half = ((from + 1.0) / long * wide * 0.5).round();
        let slice = match way {
            Way::Left => Rect::new(Point::new(tip.x + from, tip.y - half), Size::new(1.0, half * 2.0)),
            Way::Right => Rect::new(Point::new(tip.x - from - 1.0, tip.y - half), Size::new(1.0, half * 2.0)),
            Way::Up => Rect::new(Point::new(tip.x - half, tip.y + from), Size::new(half * 2.0, 1.0)),
            Way::Down => Rect::new(Point::new(tip.x - half, tip.y - from - 1.0), Size::new(half * 2.0, 1.0)),
        };
        if let Some(slice) = cut(slice, clip) {
            painter.quad(fill(slice, colour, 0.0));
        }
    }
}

/// `rect` with `by` more on every side.
fn around(rect: Rect, by: f32) -> Rect {
    Rect::new(
        Point::new(rect.x - by, rect.y - by),
        Size::new(rect.width + by * 2.0, rect.height + by * 2.0),
    )
}

/// Where the marks for notes out of view are, along the top or the bottom,
/// from the left, each with whether one of its notes sounds. Marks that would
/// be too near each other are one.
pub(super) fn marks(phrase: &Phrase, layout: &Layout, sounds: impl Fn(usize) -> bool, above: bool) -> Vec<(f32, bool)> {
    let notes = layout.notes;
    let out = |bar: Rect| layout.out_of_view(bar) == Some(above);
    let edge = notes.x + style::DOCK.mark[0] * 0.5;
    let mut all: Vec<(f32, bool)> = phrase
        .notes()
        .iter()
        .enumerate()
        .map(|(at, note)| (at, layout.note(note)))
        .filter(|(_, bar)| out(*bar) && bar.x < notes.x + notes.width && bar.x + bar.width > notes.x)
        .map(|(at, bar)| (bar.x.max(edge).round(), sounds(at)))
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.dedup_by(|next, kept| {
        let near = next.0 - kept.0 < style::DOCK.mark_apart;
        kept.1 |= near && next.1;
        near
    });
    all
}

/// Draws the marks for the notes above and below the rows in view.
fn out_of_view(phrase: &Phrase, layout: &Layout, sounds: impl Fn(usize) -> bool, painter: &mut dyn TextPainter) {
    let notes = layout.notes;
    let ends = [
        (true, notes.y + 1.0, Way::Up),
        (false, notes.y + notes.height - 1.0, Way::Down),
    ];
    for (above, y, way) in ends {
        for (x, sounds) in marks(phrase, layout, &sounds, above) {
            let colour = if sounds { DARK.roles.light_on } else { DARK.roles.pitch };
            // A dark edge, so the mark shows on a note at the edge too.
            let [wide, long] = style::DOCK.mark;
            let edge = style::RULE;
            let tip = if above { y - edge } else { y + edge };
            let size = [wide + edge * 4.0, long + edge * 2.0];
            arrow(Point::new(x, tip), way, size, DARK.surfaces.slot, notes, painter);
            arrow(Point::new(x, y), way, style::DOCK.mark, colour, notes, painter);
        }
    }
}

/// One note, with its name where that fits.
fn note_bar(layout: &Layout, note: &Note, shown: Shown, painter: &mut dyn TextPainter) {
    let whole = layout.note(note);
    // Less than half of a note would be a line that means nothing: its mark is
    // there instead.
    let shows = layout.out_of_view(whole).is_none();
    let Some(rect) = cut(whole, layout.notes).filter(|_| shows) else {
        return;
    };
    let roles = DARK.roles;
    let radius = DARK.faces.notes.radius;
    let colour = if shown.sounds { roles.light_on } else { roles.pitch };
    let colour = if shown.silent {
        colour.faded(style::DOCK.past)
    } else {
        colour
    };
    if shown.chosen || shown.focused {
        let (ring, wide) = if shown.focused {
            (roles.focus, style::DOCK.ring_focus)
        } else {
            (roles.selection, style::DOCK.ring)
        };
        let out = wide + style::DOCK.ring_gap;
        if let Some(outer) = cut(around(rect, out), layout.notes) {
            painter.quad(Quad {
                border: ring,
                border_width: wide,
                ..fill(outer, DARK.surfaces.slot, radius + out)
            });
        }
        if shown.held {
            let (middle, apart) = (rect.center(), out + style::DOCK.arrow + 1.0);
            let (right, size) = (rect.x + rect.width, [style::DOCK.arrow * 2.0, style::DOCK.arrow]);
            for (tip, way) in [
                (Point::new(rect.x - apart, middle.y), Way::Left),
                (Point::new(right + apart, middle.y), Way::Right),
            ] {
                arrow(tip, way, size, ring, layout.notes, painter);
            }
        }
    }
    if note.chance < 1.0 {
        // Filled up to its chance, so half full plays half the time.
        painter.quad(Quad {
            border: colour,
            border_width: style::RULE,
            ..fill(rect, DARK.surfaces.slot, radius)
        });
        // Inside its edge, so a low chance does not go behind the edge.
        let up = (whole.height - style::RULE * 2.0) * note.chance;
        let filled = Rect::new(
            Point::new(rect.x, whole.y + whole.height - style::RULE - up),
            Size::new(rect.width, up),
        );
        if let Some(filled) = cut(filled, rect) {
            painter.quad(fill(filled, colour, radius.min(up * 0.5)));
        }
        // Its name would stand half on the fill and half beside it.
        return;
    }
    painter.quad(fill(rect, colour, radius));
    let name = kudelma_core::note_text(note.pitch);
    let room = rect.width - style::SPACE_SMALL * 2.0;
    let fits = layout.row_height >= style::DOCK.row_named;
    if !shown.silent && fits && painter.measure(&name, style::SMALL_TEXT, None).width <= room {
        text(
            painter,
            &name,
            Point::new(rect.x + style::SPACE_SMALL, rect.center_y()),
            Align::Left,
            DARK.surfaces.slot,
            rect,
        );
    }
}

/// One line of small text, `at` its middle in height.
fn text(painter: &mut dyn TextPainter, words: &str, at: Point, align: Align, colour: Color, clip: Rect) {
    painter.text(&TextRun {
        text: words,
        anchor: at,
        bounds: Size::new(f32::INFINITY, f32::INFINITY),
        align,
        vertical: Vertical::Center,
        style: style::SMALL_TEXT,
        wrap: false,
        colour,
        clip,
    });
}

/// The name beside a key at `semitone`: that of the nearest note, since cents
/// have no room there.
fn key_name(semitone: f32) -> String {
    kudelma_core::note_text(semitone.round() / SEMITONES)
}

/// The column of keys, a sounding one green, with the name of each root beside
/// its key: on the panel, so no edge of a key goes through it. Where the rows are
/// too low for names, the name of the pitch `named` is there instead. A white
/// edge marks the root of a scale that leaves notes out.
fn keys(layout: &Layout, sounding: impl Fn(usize) -> bool, named: Option<f32>, painter: &mut dyn TextPainter) {
    let surfaces = DARK.surfaces;
    let names = style::DOCK.key_names;
    painter.quad(fill(layout.keys, style::DOCK_FILL, 0.0));
    let named = named
        .filter(|_| layout.row_height < style::DOCK.row_named)
        .map(|pitch| (pitch, layout.y(pitch * SEMITONES)));
    let line = style::SMALL_TEXT.size;
    // A name is whole or not there.
    let (top, bottom) = (
        layout.keys.y + line * 0.5,
        layout.keys.y + layout.keys.height - line * 0.5,
    );
    let fits = |y: f32| (top..=bottom).contains(&y);
    let is_clear = |y: f32| fits(y) && named.is_none_or(|(_, at)| (y - at).abs() >= line);
    for at in layout.rows() {
        let left = layout.keys.x + names;
        let key = layout.ladder.row(at);
        let Some(row) = layout.row(at, left, layout.keys.width - names) else {
            continue;
        };
        let colour = match (sounding(at), key.dark) {
            (true, _) => DARK.roles.light_on,
            (false, true) => surfaces.slot,
            (false, false) => DARK.faces.keys.natural,
        };
        let face = Rect::new(
            row.position(),
            Size::new(row.width, (row.height - style::RULE).max(0.0)),
        );
        painter.quad(fill(row, surfaces.slot, 0.0));
        painter.quad(fill(face, colour, 0.0));
        if key.root && layout.ladder.scaled {
            let mark = Rect::new(face.position(), Size::new(style::DOCK.root, face.height));
            painter.quad(fill(mark, style::TEXT, 0.0));
        }
        if key.root && is_clear(layout.y(key.semitone)) {
            let name = key_name(key.semitone);
            let at = Point::new(left - style::SPACE_SMALL, layout.y(key.semitone));
            text(painter, &name, at, Align::Right, style::TEXT_DIM, layout.keys);
        }
    }
    if let Some((pitch, y)) = named.filter(|(_, y)| fits(*y)) {
        let at = Point::new(layout.keys.x + names - style::SPACE_SMALL, y);
        let name = key_name(pitch * SEMITONES);
        text(painter, &name, at, Align::Right, style::TEXT, layout.keys);
    }
}

/// The ruler: a number at each bar, and at each beat where there is room.
fn ruler(phrase: &Phrase, layout: &Layout, bounds: Rect, painter: &mut dyn TextPainter) {
    let whole = Rect::new(
        Point::new(bounds.x, layout.ruler.y),
        Size::new(bounds.width, layout.ruler.height),
    );
    painter.quad(fill(whole, style::DOCK_FILL, 0.0));
    let (bar, beat) = (phrase.bar(), phrase.beat());
    let room = style::DOCK.number_apart;
    let beats = (beat * layout.per_quarter() >= room).then_some(beat);
    let step = beats.unwrap_or_else(|| {
        // Every bar, or every 2nd, 4th, 8th.
        let mut bars = bar;
        while bars * layout.per_quarter() < room {
            bars *= 2.0;
        }
        bars
    });
    let grip = layout.end_grip(phrase.end());
    for at in every(layout, step) {
        let time = at as f32 * step;
        let bars = (time / bar + 1e-3).floor();
        let beat = ((time - bars * bar) / beat).round();
        let words = if beat == 0.0 {
            format!("{}", bars + 1.0)
        } else {
            format!("{}.{}", bars + 1.0, beat + 1.0)
        };
        let colour = if beat == 0.0 { style::TEXT } else { style::TEXT_DIM };
        let x = layout.x(time);
        let height = if beat == 0.0 {
            layout.ruler.height
        } else {
            layout.ruler.height * 0.4
        };
        let tick = Rect::new(
            Point::new(x.round(), layout.ruler.y + layout.ruler.height - height),
            Size::new(style::RULE, height),
        );
        painter.quad(fill(tick, style::EDGE, 0.0));
        // The end line's grip stands where the number of its bar would.
        if grip.is_some_and(|grip| (grip.x - x).abs() < grip.width) {
            continue;
        }
        let at = Point::new(x + style::SPACE_SMALL, layout.ruler.center_y());
        text(painter, &words, at, Align::Left, colour, layout.ruler);
    }
}
