//! The note editor's pointer (note-editor.md, With a pointer). Every edit of a
//! drag is worked out from the notes as its first move found them, so a drag that
//! comes back undoes itself.

use super::layout::{Layout, cut};
use super::strip::Strip;
use super::{Message, Phrase, edits, send};
use crate::{App, style};
use kudelma_core::{Note, Notes};
use kudelma_ui::{CustomEvent, Moment, Out, Used};
use kudelma_ui_core::{Cursor, Key, KeyEvent, Point, PointerButton, PointerEvent, Rect, ScrollDelta, Size};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

/// The most time between the presses of a double-click, as on the canvas.
const DOUBLE_CLICK: Duration = Duration::from_millis(400);

/// Rows that one step of a wheel scrolls.
const WHEEL_ROWS: f32 = 3.0;
/// The share of the time in view that one step of a wheel scrolls.
const WHEEL_TIME: f32 = 0.125;
/// How much one step of a wheel, or a zoom key, zooms.
pub(super) const ZOOM: f32 = 1.2;
/// How much a pixel of a touch pad zooms.
const PAD_ZOOM: f32 = 0.01;

/// What a drag does.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Doing {
    /// Draws a new note, the last in the list, from its cell.
    Draw,
    /// Moves the selected notes by the pressed one.
    Move,
    /// Changes how long they are by the pressed one's end.
    Resize,
    /// Changes their velocities, or their chances, by the pressed one's bar.
    Bar,
    /// Draws a straight line of them.
    Ramp,
    /// Moves the end of the loop. It has this many bars now, and had the
    /// second number.
    End(u32, u32),
    /// Moves the view by the strip's window, taken hold of this much time after
    /// the left edge of the view.
    Look(f32),
    /// Selects the notes in a box, along with those that were selected.
    Box,
}

/// A drag in flight.
#[derive(Debug, Clone)]
struct Drag {
    doing: Doing,
    /// Where it began.
    start: Point,
    /// What its edits are worked out from, once it has gone far enough to be a
    /// drag.
    found: Option<Found>,
    /// It has made an edit, so its undo step is open.
    edited: bool,
}

/// The phrase as the first move of a drag finds it, and not as the press did:
/// a value that is typed in a number field is set when the press takes the
/// focus from it.
#[derive(Debug, Clone)]
struct Found {
    /// The notes, with the one the press drew.
    notes: Vec<Note>,
    /// The note that was pressed or drawn. A line of velocities has none.
    note: Option<usize>,
    /// The notes it changes.
    chosen: BTreeSet<usize>,
    /// The last notes it sent.
    sent: Vec<Note>,
}

/// The pointer's state.
#[derive(Debug, Default)]
pub(super) struct Pointer {
    drag: Option<Drag>,
    /// The note last clicked, and when, for a double-click.
    clicked: Option<(usize, Instant)>,
    /// Where it is over the notes.
    over: Option<Point>,
    /// The box of [`Doing::Box`], from where its drag began.
    boxed: Option<Rect>,
}

/// The box between two corners.
fn between(a: Point, b: Point) -> Rect {
    Rect::new(
        Point::new(a.x.min(b.x), a.y.min(b.y)),
        Size::new((a.x - b.x).abs(), (a.y - b.y).abs()),
    )
}

/// The notes that `area` touches, of those in view.
fn touched(phrase: &Phrase, layout: &Layout, area: Rect) -> impl Iterator<Item = usize> {
    let notes = phrase.notes().iter().enumerate();
    notes.filter_map(move |(at, note)| {
        let bar = layout.note(note);
        let shows = layout.out_of_view(bar).is_none();
        (shows && cut(bar, area).is_some()).then_some(at)
    })
}

/// What is under `at`: a note and whether its end is, the last drawn first, so
/// a selected one before the others.
fn under(phrase: &Phrase, view: &super::View, layout: &Layout, at: Point) -> Option<(usize, bool)> {
    let hit = |note: &Note| {
        let rect = layout.note(note);
        let shows = layout.out_of_view(rect).is_none();
        (shows && rect.contains(at)).then(|| {
            // A short note keeps half of itself to be moved by.
            let end = style::DOCK.end.min(rect.width * 0.5);
            at.x > rect.x + rect.width - end
        })
    };
    let of = |chosen: bool| {
        let notes = phrase.notes().iter().enumerate().rev();
        notes.filter(move |(index, _)| view.selected.contains(index) == chosen)
    };
    of(true)
        .chain(of(false))
        .filter(|_| layout.notes.contains(at))
        .find_map(|(index, note)| Some((index, hit(note)?)))
}

/// True on the grip of the loop's end.
fn at_end(phrase: &Phrase, layout: &Layout, at: Point) -> bool {
    layout.end_grip(phrase.end()).is_some_and(|grip| grip.contains(at))
}

/// The note whose bar is under `at`: the nearest one.
fn bar_under(phrase: &Phrase, layout: &Layout, at: Point) -> Option<usize> {
    let far = layout
        .bars(phrase.notes(), phrase.end())
        .into_iter()
        .map(|x| (x - at.x).abs());
    let near = far.enumerate().filter(|(_, far)| *far <= style::DOCK.head[0] * 0.5);
    near.filter(|_| layout.below.contains(at))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(note, _)| note)
}

impl Pointer {
    /// Where the pointer is over the notes.
    pub(super) fn over(&self) -> Option<Point> {
        self.over
    }

    /// The box that a drag draws, to select what is in it.
    pub(super) fn boxed(&self) -> Option<Rect> {
        self.boxed
    }

    /// True while a drag is on.
    pub(super) fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// A key during a drag: Escape gives it up, and every other key waits.
    pub(super) fn key(&mut self, key: &KeyEvent, out: &mut Out<'_, crate::Message>) -> Used {
        match key {
            KeyEvent::Pressed { key: Key::Escape, .. } => {
                self.give_up(out);
                Used::Yes
            }
            KeyEvent::Pressed { .. } => Used::Yes,
            _ => Used::No,
        }
    }

    /// Forgets the last click: a key after it means the next one is a first.
    pub(super) fn forget_click(&mut self) {
        self.clicked = None;
    }

    /// Ends the drag with the notes as the press found them.
    fn give_up(&mut self, out: &mut Out<'_, crate::Message>) {
        self.boxed = None;
        let Some(drag) = self.drag.take() else { return };
        if drag.doing == Doing::Box {
            out.redraw();
            if let Some(found) = drag.found {
                let (notes, of) = (found.chosen, found.notes);
                send(out, Message::Boxed { notes, of });
            }
            return;
        }
        if !drag.edited {
            return;
        }
        if let Doing::End(_, was) = drag.doing {
            send(
                out,
                Message::Bars {
                    bars: was,
                    first: false,
                },
            );
            send(out, Message::BarsDone);
        } else {
            send(out, Message::Cancel);
        }
    }

    /// Ends the drag, and what it changed stays.
    fn let_go(&mut self, out: &mut Out<'_, crate::Message>) {
        if let Some(drag) = self.drag.take().filter(|drag| drag.edited) {
            let ends = matches!(drag.doing, Doing::End(..));
            send(out, if ends { Message::BarsDone } else { Message::Release });
        }
    }

    /// The pointer's shape.
    pub(super) fn cursor(&self, app: &App, moment: &Moment) -> Cursor {
        if let Some(drag) = &self.drag {
            return match drag.doing {
                Doing::Move | Doing::Look(_) => Cursor::Grabbing,
                Doing::Draw | Doing::Resize | Doing::End(..) => Cursor::ResizeHorizontal,
                Doing::Bar | Doing::Ramp => Cursor::ResizeVertical,
                Doing::Box => Cursor::Crosshair,
            };
        }
        let (Some(phrase), Some(at)) = (app.phrase(), moment.pointer) else {
            return Cursor::Default;
        };
        let layout = Layout::new(&app.session.dock.notes, &phrase.rows, moment.bounds);
        match under(&phrase, &app.session.dock.notes, &layout, at) {
            Some((_, true)) => Cursor::ResizeHorizontal,
            Some((_, false)) => Cursor::Grab,
            None if at_end(&phrase, &layout, at) => Cursor::ResizeHorizontal,
            None if bar_under(&phrase, &layout, at).is_some() => Cursor::ResizeVertical,
            None if layout.notes.contains(at) => Cursor::Crosshair,
            None if layout.strip.contains(at) => Cursor::Grab,
            None => Cursor::Default,
        }
    }

    /// One pointer event.
    pub(super) fn event(
        &mut self,
        app: &App,
        event: &CustomEvent,
        moment: &Moment,
        out: &mut Out<'_, crate::Message>,
    ) -> Used {
        let Some(phrase) = app.phrase() else { return Used::No };
        let layout = Layout::new(&app.session.dock.notes, &phrase.rows, moment.bounds);
        let left = matches!(event, CustomEvent::PointerLeft);
        let over = moment.pointer.filter(|at| !left && layout.notes.contains(*at));
        let row = |at: Option<Point>| at.map(|at| layout.semitone(at.y));
        if row(over) != row(self.over) {
            out.redraw();
        }
        self.over = over;
        match (event, moment.pointer) {
            (CustomEvent::Pointer(PointerEvent::Pressed(PointerButton::Left)), Some(at)) => {
                self.press(app, &phrase, &layout, at, moment, out)
            }
            (CustomEvent::Pointer(PointerEvent::Moved), Some(at)) if self.drag.is_some() => {
                self.go_on(app, &phrase, &layout, at, moment, out);
                Used::Yes
            }
            (CustomEvent::Pointer(PointerEvent::Released(PointerButton::Left)), _) => {
                if self.boxed.take().is_some() {
                    out.redraw();
                }
                self.let_go(out);
                Used::Yes
            }
            (CustomEvent::Pointer(PointerEvent::Scrolled(delta)), Some(at)) => {
                scroll(app, &layout, *delta, at, moment, out);
                Used::Yes
            }
            (CustomEvent::CaptureLost, _) => {
                self.give_up(out);
                Used::Yes
            }
            _ => Used::No,
        }
    }

    /// A press: on a note it selects it, and a second one removes it. On an
    /// empty place it draws a note.
    fn press(
        &mut self,
        app: &App,
        phrase: &Phrase,
        layout: &Layout,
        at: Point,
        moment: &Moment,
        out: &mut Out<'_, crate::Message>,
    ) -> Used {
        let selected = &app.session.dock.notes.selected;
        if under(phrase, &app.session.dock.notes, layout, at).is_none() && at_end(phrase, layout, at) {
            self.clicked = None;
            self.drag = Some(Drag::new(Doing::End(phrase.bars, phrase.bars), at));
            return Used::Capture;
        }
        if let Some(strip) = Strip::new(phrase, layout, &app.session.dock.notes).filter(|strip| strip.rect.contains(at))
        {
            self.clicked = None;
            let grab = strip.grab(at.x);
            self.drag = Some(Drag::new(Doing::Look(grab), at));
            send(out, Message::Look(strip.time(at.x) - grab));
            return Used::Capture;
        }
        if layout.below.contains(at) {
            return self.press_below(selected, phrase, layout, at, moment, out);
        }
        if !layout.notes.contains(at) {
            return Used::Yes;
        }
        send(out, Message::Below(false));
        let hit = under(phrase, &app.session.dock.notes, layout, at);
        let before = self.clicked.take();
        let doing = match hit {
            Some((note, _)) if moment.modifiers.shift => {
                let mut notes = selected.clone();
                if !notes.remove(&note) {
                    notes.insert(note);
                }
                let at = notes.contains(&note).then_some(note).or(notes.first().copied());
                let hear = notes.contains(&note);
                send(out, Message::Select { notes, at, hear });
                return Used::Yes;
            }
            Some((note, _)) if before.is_some_and(|(last, when)| last == note && moment.now - when < DOUBLE_CLICK) => {
                let notes = BTreeSet::from([note]);
                send(
                    out,
                    Message::Select {
                        notes,
                        at: Some(note),
                        hear: false,
                    },
                );
                send(out, Message::Remove);
                return Used::Yes;
            }
            Some((note, end)) => {
                self.clicked = Some((note, moment.now));
                send(
                    out,
                    Message::Select {
                        notes: with(selected, note),
                        at: Some(note),
                        hear: true,
                    },
                );
                if end { Doing::Resize } else { Doing::Move }
            }
            None if moment.modifiers.shift => {
                self.drag = Some(Drag::new(Doing::Box, at));
                return Used::Capture;
            }
            None if app.session.learn.is_on() => {
                send(out, Message::Kept);
                return Used::Yes;
            }
            None => {
                let step = step(app, phrase, moment);
                let time = layout.time(at.x).max(0.0);
                let start = step.map_or(time, |step| (time / step + 1e-4).floor() * step);
                let length = step.unwrap_or(phrase.beat());
                let note = edits::drawn(layout.semitone(at.y), start, length);
                send(out, Message::Draw(note));
                // A full phrase says so, and there is nothing to drag.
                if phrase.notes().len() >= Notes::MAX_NOTES {
                    return Used::Yes;
                }
                Doing::Draw
            }
        };
        self.drag = Some(Drag {
            edited: doing == Doing::Draw,
            ..Drag::new(doing, at)
        });
        Used::Capture
    }

    /// A press among the bars: on one it takes hold of it, and with Alt
    /// anywhere it begins a line of them.
    fn press_below(
        &mut self,
        selected: &BTreeSet<usize>,
        phrase: &Phrase,
        layout: &Layout,
        at: Point,
        moment: &Moment,
        out: &mut Out<'_, crate::Message>,
    ) -> Used {
        self.clicked = None;
        send(out, Message::Below(true));
        let doing = if moment.modifiers.alt {
            Doing::Ramp
        } else if let Some(note) = bar_under(phrase, layout, at) {
            send(
                out,
                Message::Select {
                    notes: with(selected, note),
                    at: Some(note),
                    hear: false,
                },
            );
            Doing::Bar
        } else {
            return Used::Yes;
        };
        self.drag = Some(Drag::new(doing, at));
        Used::Capture
    }

    /// The drag goes on to `at`.
    fn go_on(
        &mut self,
        app: &App,
        phrase: &Phrase,
        layout: &Layout,
        at: Point,
        moment: &Moment,
        out: &mut Out<'_, crate::Message>,
    ) {
        let Some(drag) = &mut self.drag else { return };
        // In learn mode a drag changes nothing, and one that was on its way
        // ends where it is. The strip and the box change only the view.
        if app.session.learn.is_on() && !matches!(drag.doing, Doing::Look(_) | Doing::Box) {
            if drag.edited || at.distance(drag.start) > style::DOCK.still {
                self.let_go(out);
                send(out, Message::Kept);
            }
            return;
        }
        if drag.found.is_none() {
            if at.distance(drag.start) <= style::DOCK.still {
                return;
            }
            drag.found = Some(Found::now(app, phrase));
            self.clicked = None;
        } else if let Some(found) = drag.found.as_mut().filter(|_| !drag.edited) {
            found.go_with(phrase);
        }
        let step = step(app, phrase, moment);
        let snapped = |time: f32| step.map_or(time, |step| (time / step).round() * step);
        let time = layout.time(at.x) - layout.time(drag.start.x);
        if let Doing::End(now, was) = drag.doing {
            let bars = (layout.time(at.x) / phrase.bar()).round().max(1.0) as u32;
            if bars != now {
                drag.doing = Doing::End(bars, was);
                let first = !std::mem::replace(&mut drag.edited, true);
                send(out, Message::Bars { bars, first });
            }
            return;
        }
        if let Doing::Look(grab) = drag.doing {
            if let Some(strip) = Strip::new(phrase, layout, &app.session.dock.notes) {
                send(out, Message::Look(strip.time(at.x) - grab));
            }
            return;
        }
        let Some(found) = &mut drag.found else { return };
        if drag.doing == Doing::Box {
            let area = cut(between(drag.start, at), layout.notes);
            self.boxed = area;
            out.redraw();
            let mut notes = found.chosen.clone();
            notes.extend(area.into_iter().flat_map(|area| touched(phrase, layout, area)));
            if notes != app.session.dock.notes.selected {
                let of = phrase.notes().to_vec();
                send(out, Message::Boxed { notes, of });
            }
            return;
        }
        // The pressed note. When a change from outside took it, nothing moves.
        let pressed = found.note.and_then(|note| Some((note, *found.notes.get(note)?)));
        let next = match (drag.doing, pressed) {
            (Doing::Draw, Some((last, Note { start, .. }))) => {
                // The cell under the pointer is part of the note.
                let end = layout.time(at.x);
                let end = step.map_or(end, |step| (end / step - 1e-4).ceil() * step);
                let mut notes = found.notes.clone();
                notes[last].length = (end - start).max(step.unwrap_or(edits::SHORTEST)).min(edits::LATEST);
                notes
            }
            (Doing::Move, Some((_, Note { start, .. }))) => {
                // A drag straight up keeps the time, on the grid or not.
                let by = if time.abs() * layout.per_quarter() > style::DOCK.still {
                    snapped(start + time) - start
                } else {
                    0.0
                };
                let rows = (layout.place(at.y) - layout.place(drag.start.y)).round();
                let moved = edits::moved(&found.notes, &found.chosen, by, 0.0);
                layout.ladder.climbed(&moved, &found.chosen, rows)
            }
            (Doing::Resize, Some((_, was))) => {
                let end = was.start + was.length;
                let to = snapped(end + time).max(was.start + step.unwrap_or(edits::SHORTEST).min(was.length));
                edits::resized(&found.notes, &found.chosen, to - end)
            }
            (Doing::Bar, Some((_, was))) => {
                // The bar goes to the pointer, and the others by as much.
                let shows = app.session.dock.notes.shows;
                let by = layout.share(at.y) - shows.of(&was);
                edits::raised(&found.notes, &found.chosen, shows, by)
            }
            (Doing::Ramp, _) => {
                let place = |at: Point| (at.x, layout.share(at.y));
                let xs = layout.bars(&found.notes, phrase.end());
                let shows = app.session.dock.notes.shows;
                edits::ramped(&found.notes, &xs, shows, place(drag.start), place(at))
            }
            _ => return,
        };
        if next == found.sent {
            return;
        }
        found.sent.clone_from(&next);
        let first = !std::mem::replace(&mut drag.edited, true);
        let select = found.chosen.clone();
        send(
            out,
            Message::Put {
                notes: next,
                first,
                select,
            },
        );
    }
}

impl Drag {
    /// A drag from `start` that has changed nothing yet.
    fn new(doing: Doing, start: Point) -> Self {
        Self {
            doing,
            start,
            found: None,
            edited: false,
        }
    }
}

impl Found {
    /// The phrase as it is now, with what the press chose.
    fn now(app: &App, phrase: &Phrase) -> Self {
        let view = &app.session.dock.notes;
        Self {
            notes: phrase.notes().to_vec(),
            note: view.at,
            chosen: view.selected.clone(),
            sent: phrase.notes().to_vec(),
        }
    }

    /// Goes with a change from elsewhere, such as a cut that the clipboard took
    /// late, while the drag has changed nothing itself.
    fn go_with(&mut self, phrase: &Phrase) {
        if self.notes == phrase.notes() {
            return;
        }
        let places = |of: &BTreeSet<usize>| edits::still_there(&self.notes, phrase.notes(), of);
        let (note, chosen) = (places(&self.note.into_iter().collect()), places(&self.chosen));
        *self = Self {
            notes: phrase.notes().to_vec(),
            note: note.first().copied(),
            chosen,
            sent: phrase.notes().to_vec(),
        };
    }
}

/// The notes that a press on `note` leaves selected: all of them where it is
/// one, and else it alone.
fn with(selected: &BTreeSet<usize>, note: usize) -> BTreeSet<usize> {
    if selected.contains(&note) {
        selected.clone()
    } else {
        BTreeSet::from([note])
    }
}

/// The step that edits go by: Snap's, or with Ctrl held (Cmd on a Mac) the
/// other way round, a beat's where Snap is off.
fn step(app: &App, phrase: &Phrase, moment: &Moment) -> Option<f32> {
    let step = app.session.dock.notes.snap.step(phrase.bar(), phrase.beat());
    match (step, moment.modifiers.shortcut()) {
        (step, false) => step,
        (Some(_), true) => None,
        (None, true) => Some(phrase.beat()),
    }
}

/// The wheel scrolls the rows, with Shift time, and with Ctrl (Cmd on a Mac)
/// zooms time around the pointer. A touch pad scrolls both ways.
fn scroll(
    app: &App,
    layout: &Layout,
    delta: ScrollDelta,
    at: Point,
    moment: &Moment,
    out: &mut Out<'_, crate::Message>,
) {
    let zooms = moment.modifiers.shortcut() || moment.modifiers.control;
    let message = match delta {
        ScrollDelta::Lines { y, .. } if zooms => Message::Zoom(layout.time(at.x), ZOOM.powf(-y)),
        ScrollDelta::Pixels { y, .. } if zooms => Message::Zoom(layout.time(at.x), (-y * PAD_ZOOM).exp()),
        ScrollDelta::Lines { x, y } => {
            let (x, y) = if moment.modifiers.shift { (x + y, 0.0) } else { (x, y) };
            Message::Scroll(-x * WHEEL_TIME * app.session.dock.notes.span, y * WHEEL_ROWS)
        }
        ScrollDelta::Pixels { x, y } => {
            let (x, y) = if moment.modifiers.shift { (x + y, 0.0) } else { (x, y) };
            Message::Scroll(-x / layout.per_quarter(), y / layout.row_height)
        }
    };
    send(out, message);
}
