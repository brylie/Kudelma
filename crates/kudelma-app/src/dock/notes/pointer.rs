//! The note editor's pointer (note-editor.md, With a pointer). Every edit of a
//! drag is worked out from the notes as the press found them, so a drag that
//! comes back undoes itself.

use super::layout::{Layout, cut};
use super::strip::Strip;
use super::{Message, Phrase, edits, send};
use crate::{App, style};
use kudelma_core::Note;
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
/// How much one step of a wheel zooms.
const WHEEL_ZOOM: f32 = 1.2;
/// How much a pixel of a touch pad zooms.
const PAD_ZOOM: f32 = 0.01;

/// What a drag does.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Doing {
    /// Draws a new note, the last in the list, from its cell.
    Draw,
    /// Moves the selected notes by this one.
    Move(usize),
    /// Changes how long they are by this one's end.
    Resize(usize),
    /// Changes their velocities, or their chances, by this one's bar.
    Bar(usize),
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
    /// The notes the press found, with the one it drew.
    found: Vec<Note>,
    /// The notes it changes.
    chosen: BTreeSet<usize>,
    /// It has gone far enough to be a drag.
    moved: bool,
    /// It has made an edit, so its undo step is open.
    edited: bool,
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

/// What is under `at`: a note and whether its end is, the last drawn first.
fn under(phrase: &Phrase, layout: &Layout, at: Point) -> Option<(usize, bool)> {
    let hit = |note: &Note| {
        let rect = layout.note(note);
        let shows = layout.out_of_view(rect).is_none();
        (shows && rect.contains(at)).then(|| {
            // A short note keeps half of itself to be moved by.
            let end = style::DOCK.end.min(rect.width * 0.5);
            at.x > rect.x + rect.width - end
        })
    };
    let notes = phrase.notes().iter().enumerate().rev();
    notes
        .filter(|_| layout.notes.contains(at))
        .find_map(|(index, note)| Some((index, hit(note)?)))
}

/// True on the grip of the loop's end.
fn at_end(phrase: &Phrase, layout: &Layout, at: Point) -> bool {
    layout.end_grip(phrase.end()).is_some_and(|grip| grip.contains(at))
}

/// The note whose bar is under `at`: the nearest one.
fn bar_under(phrase: &Phrase, layout: &Layout, at: Point) -> Option<usize> {
    let far = layout.bars(phrase.notes()).into_iter().map(|x| (x - at.x).abs());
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
            send(out, Message::Boxed(drag.chosen));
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

    /// The pointer's shape.
    pub(super) fn cursor(&self, app: &App, moment: &Moment) -> Cursor {
        if let Some(drag) = &self.drag {
            return match drag.doing {
                Doing::Move(_) | Doing::Look(_) => Cursor::Grabbing,
                Doing::Draw | Doing::Resize(_) | Doing::End(..) => Cursor::ResizeHorizontal,
                Doing::Bar(_) | Doing::Ramp => Cursor::ResizeVertical,
                Doing::Box => Cursor::Crosshair,
            };
        }
        let (Some(phrase), Some(at)) = (app.phrase(), moment.pointer) else {
            return Cursor::Default;
        };
        let layout = Layout::new(&app.session.dock.notes, &phrase.rows, moment.bounds);
        match under(&phrase, &layout, at) {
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
                if let Some(drag) = self.drag.take().filter(|drag| drag.edited) {
                    let ends = matches!(drag.doing, Doing::End(..));
                    send(out, if ends { Message::BarsDone } else { Message::Release });
                }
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
        if under(phrase, layout, at).is_none() && at_end(phrase, layout, at) {
            self.clicked = None;
            self.drag = Some(Drag::new(
                Doing::End(phrase.bars, phrase.bars),
                at,
                phrase,
                BTreeSet::new(),
            ));
            return Used::Capture;
        }
        if let Some(strip) = Strip::new(phrase, layout, &app.session.dock.notes).filter(|strip| strip.rect.contains(at))
        {
            self.clicked = None;
            let grab = strip.grab(at.x);
            self.drag = Some(Drag::new(Doing::Look(grab), at, phrase, BTreeSet::new()));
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
        let mut found = phrase.notes().to_vec();
        let hit = under(phrase, layout, at);
        let before = self.clicked.take();
        let (doing, chosen) = match hit {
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
                let chosen = if selected.contains(&note) {
                    selected.clone()
                } else {
                    BTreeSet::from([note])
                };
                let notes = chosen.clone();
                send(
                    out,
                    Message::Select {
                        notes,
                        at: Some(note),
                        hear: true,
                    },
                );
                (if end { Doing::Resize(note) } else { Doing::Move(note) }, chosen)
            }
            None if moment.modifiers.shift => {
                self.drag = Some(Drag::new(Doing::Box, at, phrase, selected.clone()));
                return Used::Capture;
            }
            None => {
                let step = step(app, phrase, moment);
                let time = layout.time(at.x).max(0.0);
                let start = step.map_or(time, |step| (time / step + 1e-4).floor() * step);
                let length = step.unwrap_or(phrase.beat());
                found.push(edits::drawn(layout.semitone(at.y), start, length));
                (Doing::Draw, BTreeSet::from([found.len() - 1]))
            }
        };
        let mut drag = Drag {
            found: found.clone(),
            ..Drag::new(doing, at, phrase, chosen)
        };
        if doing == Doing::Draw {
            drag.send(found, out);
        }
        self.drag = Some(drag);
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
        let (doing, chosen) = if moment.modifiers.alt {
            (Doing::Ramp, selected.clone())
        } else if let Some(note) = bar_under(phrase, layout, at) {
            let chosen = if selected.contains(&note) {
                selected.clone()
            } else {
                BTreeSet::from([note])
            };
            let notes = chosen.clone();
            send(
                out,
                Message::Select {
                    notes,
                    at: Some(note),
                    hear: false,
                },
            );
            (Doing::Bar(note), chosen)
        } else {
            return Used::Yes;
        };
        self.drag = Some(Drag::new(doing, at, phrase, chosen));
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
        drag.moved |= at.distance(drag.start) > style::DOCK.still;
        if !drag.moved {
            return;
        }
        self.clicked = None;
        let step = step(app, phrase, moment);
        let snapped = |time: f32| step.map_or(time, |step| (time / step).round() * step);
        let time = layout.time(at.x) - layout.time(drag.start.x);
        let next = match drag.doing {
            Doing::Draw => {
                let last = drag.found.len() - 1;
                let start = drag.found[last].start;
                // The cell under the pointer is part of the note.
                let end = layout.time(at.x);
                let end = step.map_or(end, |step| (end / step - 1e-4).ceil() * step);
                let mut notes = drag.found.clone();
                notes[last].length = (end - start).max(step.unwrap_or(edits::SHORTEST));
                notes
            }
            Doing::Move(note) => {
                let start = drag.found[note].start;
                // A drag straight up keeps the time, on the grid or not.
                let by = if time.abs() * layout.per_quarter() > style::DOCK.still {
                    snapped(start + time) - start
                } else {
                    0.0
                };
                let rows = (layout.place(at.y) - layout.place(drag.start.y)).round();
                let moved = edits::moved(&drag.found, &drag.chosen, by, 0.0);
                layout.ladder.climbed(&moved, &drag.chosen, rows)
            }
            Doing::Resize(note) => {
                let was = drag.found[note];
                let end = was.start + was.length;
                let to = snapped(end + time).max(was.start + step.unwrap_or(edits::SHORTEST).min(was.length));
                edits::resized(&drag.found, &drag.chosen, to - end)
            }
            Doing::Bar(note) => {
                // The bar goes to the pointer, and the others by as much.
                let shows = app.session.dock.notes.shows;
                let by = layout.share(at.y) - shows.of(&drag.found[note]);
                edits::raised(&drag.found, &drag.chosen, shows, by)
            }
            Doing::Ramp => {
                let place = |at: Point| (at.x, layout.share(at.y));
                let xs = layout.bars(&drag.found);
                edits::ramped(
                    &drag.found,
                    &xs,
                    app.session.dock.notes.shows,
                    place(drag.start),
                    place(at),
                )
            }
            Doing::Box => {
                let area = cut(between(drag.start, at), layout.notes);
                self.boxed = area;
                out.redraw();
                let mut notes = drag.chosen.clone();
                notes.extend(area.into_iter().flat_map(|area| touched(phrase, layout, area)));
                if notes != app.session.dock.notes.selected {
                    send(out, Message::Boxed(notes));
                }
                return;
            }
            Doing::Look(grab) => {
                if let Some(strip) = Strip::new(phrase, layout, &app.session.dock.notes) {
                    send(out, Message::Look(strip.time(at.x) - grab));
                }
                return;
            }
            Doing::End(now, was) => {
                let bars = (layout.time(at.x) / phrase.bar()).round().max(1.0) as u32;
                if bars != now {
                    drag.doing = Doing::End(bars, was);
                    let first = !std::mem::replace(&mut drag.edited, true);
                    send(out, Message::Bars { bars, first });
                }
                return;
            }
        };
        drag.send(next, out);
    }
}

impl Drag {
    /// A drag from `start` that has changed nothing yet.
    fn new(doing: Doing, start: Point, phrase: &Phrase, chosen: BTreeSet<usize>) -> Self {
        Self {
            doing,
            start,
            found: phrase.notes().to_vec(),
            chosen,
            moved: false,
            edited: false,
            sent: phrase.notes().to_vec(),
        }
    }

    /// Sends `notes` if they differ from the last ones.
    fn send(&mut self, notes: Vec<Note>, out: &mut Out<'_, crate::Message>) {
        if notes == self.sent {
            return;
        }
        self.sent.clone_from(&notes);
        let first = !std::mem::replace(&mut self.edited, true);
        let select = self.chosen.clone();
        send(out, Message::Put { notes, first, select });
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
        ScrollDelta::Lines { y, .. } if zooms => Message::Zoom(layout.time(at.x), WHEEL_ZOOM.powf(-y)),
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
