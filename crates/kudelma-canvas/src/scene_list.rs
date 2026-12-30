//! The Scene list's look (panel-widgets.md, Scene list): a line for each
//! control that the scenes hold, under the lines a letter for each scene, "+",
//! and Store, and under those the words.
//!
//! What it shows comes in two parts. [`SceneListStill`] changes when the list
//! or the scene does, and [`SceneListValue::live`] while a scene comes, so a
//! morph builds no name and no mark again.

use crate::controls::dashes::dashes;
use crate::scene::fit_label;
use kudelma_style::text::text_width;
use kudelma_style::{Icon, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};
use std::sync::Arc;

/// What the words say last when a control differs from its scene.
const CHANGED: &str = ", changed";

/// Width and height in grid units, as the panel description gives them.
pub const SCENE_LIST_SIZE: (u8, u8) = (25, 12);

/// How many lines show at once.
pub const SCENE_LINES: usize = 5;

/// How many buttons of scenes stand in one row on a panel. More scenes than
/// this make two rows (scene.md, On the front panel).
pub const PANEL_ROW: usize = 4;

/// How many scenes one list holds at the most: then "+" is not there.
pub const MOST_SCENES: usize = 8;

/// A mark on a line's track: a scene's letter, and its place from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneMark {
    /// The scene, counted from 0. `None` is "Now", whose mark has no letter.
    pub scene: Option<usize>,
    /// Where it stored the control, on the travel of its knob.
    pub at: f32,
}

/// What stands between a line's name and its value.
#[derive(Debug, Clone, PartialEq)]
pub enum SceneTrack {
    /// The travel of a knob, with the marks of the two ends of the bar. With one
    /// scene only its own mark is there.
    Travel {
        /// The left end.
        from: Option<SceneMark>,
        /// The right end.
        to: SceneMark,
    },
    /// The names of the two values of a control that has no way between them,
    /// while a scene comes.
    Words {
        /// The value that is left.
        from: String,
        /// The value that comes.
        to: String,
    },
    /// Nothing: a control that has no way between two values, at rest. Its
    /// value stands at the right.
    Rest,
    /// Nothing: the control's module is missing in this build.
    Missing,
}

/// One control, as its line shows it at rest.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneLine {
    /// The module's name and the control's: "Filter Cutoff".
    pub name: String,
    /// The end of the name that is always whole: the control's part of it.
    pub control: String,
    /// The tile that a press on the line shows.
    pub tile: Option<u32>,
    /// Its marks or its words.
    pub track: SceneTrack,
    /// The choice of [`SceneCurves`] that it is at: 0 follows the Scene, and
    /// any other is a curve of its own. `None` for a control that has no way
    /// between two values, or whose module is missing.
    pub curve: Option<usize>,
}

/// The choices of the list that the icon on a line opens, the first of which
/// follows the Scene. All lines have the same ones.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneCurves {
    /// The name of each choice: "As the Scene", then each curve.
    pub names: Vec<String>,
    /// The icon of each choice. The first has the one of the Scene's curve.
    pub icons: Vec<Icon>,
    /// The words beside the choices from the first: the name of the Scene's
    /// curve, beside "As the Scene".
    pub notes: Vec<&'static str>,
}

impl SceneCurves {
    /// What a line at `choice` says: "Even, as the Scene" or "Slow start".
    pub fn words(&self, choice: usize) -> String {
        if choice == 0 {
            format!("{}, as the Scene", self.notes.first().copied().unwrap_or_default())
        } else {
            self.names.get(choice).cloned().unwrap_or_default()
        }
    }
}

/// The part of the list that changes only with what the scenes hold, or with
/// the scene that is there or comes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneListStill {
    /// The controls, in the order they were picked.
    pub lines: Vec<SceneLine>,
    /// The name of each scene. One with no name is "Scene A" here.
    pub names: Vec<String>,
    /// What the list on a line's icon offers.
    pub curves: SceneCurves,
    /// The scene that is there, counted from 0.
    pub there: usize,
    /// The scene that comes, or the one at the other end while the bar is
    /// between two.
    pub coming: Option<usize>,
    /// True while "+" adds a scene: not in a timed change.
    pub adds: bool,
    /// True while Pick is on for this Scene.
    pub picking: bool,
    /// True on the panel of a sub-patch or on the front panel. The list is then
    /// only a button with its name for each scene, and the words.
    pub on_surface: bool,
}

/// The part of a line that moves.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneLive {
    /// Where the control is on its knob's travel, from 0 to 1.
    pub at: f32,
    /// The value as its knob says it.
    pub text: String,
}

/// A bar that a hand or a cable holds between two scenes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneBetween {
    /// The place as its control says it, never cut: "0.40".
    pub place: String,
    /// The names of the two ends.
    pub ends: [String; 2],
}

impl SceneBetween {
    /// "0.40 from Quiet verse to Loud chorus", with these names.
    fn words(&self, [from, to]: [&str; 2]) -> String {
        format!("{} from {from} to {to}", self.place)
    }

    /// The words cut to `width` at `size`. A name takes at most half of the
    /// room, and more only where the other leaves some.
    fn fitted(&self, width: f32, size: f32) -> String {
        let [from, to] = &self.ends;
        let room = (width - text_width(&self.words(["", ""]), size)).max(0.0);
        let wide = [from, to].map(|name| text_width(name, size));
        let most = [0, 1].map(|end: usize| (room - wide[1 - end]).max(room / 2.0));
        self.words([&fit_label(from, most[0], size), &fit_label(to, most[1], size)])
    }
}

/// All that a Scene list shows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneListValue {
    /// What stands still while a scene comes.
    pub still: Arc<SceneListStill>,
    /// Each line's dot and value.
    pub live: Vec<SceneLive>,
    /// The scene that the words under the letters name: "Loud chorus". This
    /// part is cut when they are too long.
    pub name: String,
    /// The bar between two scenes, which the words say in place of the name.
    pub between: Option<SceneBetween>,
    /// What the words say after the name, never cut: " in 2 bars".
    pub when: String,
    /// True when a control differs from what the scene that is there stored.
    pub changed: bool,
    /// The first line that shows.
    pub first: usize,
}

/// A part of the list that the pointer and the keys can be on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenePart {
    /// The line of a control.
    Line(usize),
    /// The icon of a control's curve, on its line.
    Curve(usize),
    /// The letter of a scene.
    Letter(usize),
    /// "+".
    Add,
    /// Pick, which starts and ends the mode that picks controls.
    Pick,
    /// Store.
    Store,
}

impl SceneListValue {
    /// The parts under the lines, from the left: the letters, "+", Pick, and
    /// Store, in the order of the work. "+" is left out when there is
    /// no room for one more scene.
    /// On a surface there are only the scenes.
    pub fn row(&self) -> Vec<ScenePart> {
        let scenes = self.still.names.len();
        if self.still.on_surface {
            return (0..scenes).map(ScenePart::Letter).collect();
        }
        let add = (scenes < MOST_SCENES).then_some(ScenePart::Add);
        (0..scenes)
            .map(ScenePart::Letter)
            .chain(add)
            .chain([ScenePart::Pick, ScenePart::Store])
            .collect()
    }

    /// True while a press on `part` does something. Store waits until the bar is
    /// at an end, because the values are half way before that, and it needs a
    /// control.
    pub fn enabled(&self, part: ScenePart) -> bool {
        match part {
            ScenePart::Line(line) => self.still.lines.get(line).is_some_and(|line| line.tile.is_some()),
            ScenePart::Curve(line) => self.curve(line).is_some(),
            ScenePart::Letter(scene) => scene < self.still.names.len(),
            ScenePart::Add => self.still.adds,
            ScenePart::Pick => true,
            ScenePart::Store => self.still.coming.is_none() && !self.still.lines.is_empty(),
        }
    }

    /// The scene that is one row over or under `scene` on a surface, where the
    /// scenes can stand in two rows. A place with no scene gives the last one.
    pub fn across(&self, scene: usize, down: bool) -> Option<usize> {
        let last = self
            .still
            .names
            .len()
            .checked_sub(1)
            .filter(|_| self.still.on_surface)?;
        match (scene / PANEL_ROW, down) {
            (0, true) if last >= PANEL_ROW => Some((scene + PANEL_ROW).min(last)),
            (row, false) if row > 0 => Some(scene - PANEL_ROW),
            _ => None,
        }
    }

    /// The choice of [`SceneCurves`] that `line` is at, if it has a curve.
    pub fn curve(&self, line: usize) -> Option<usize> {
        self.still.lines.get(line)?.curve
    }

    /// The words under the letters, cut to `width` at `size`. The name is cut
    /// and the time never is, so the time takes its room first (scene.md, The
    /// tile).
    pub fn words(&self, width: f32, size: f32) -> String {
        if let Some(between) = &self.between {
            return between.fitted(width, size);
        }
        let end = self.end();
        format!("{}{end}", fit_label(&self.name, width - text_width(&end, size), size))
    }

    /// The words after the scene's name. They are never cut.
    pub fn end(&self) -> String {
        format!("{}{}", self.when, if self.changed { CHANGED } else { "" })
    }

    /// The part that the cell (`lane`, `step`) stands for: lane 0 is the row
    /// of the letters, "+", and Store, lane 1 is the lines, and lane 2 is the
    /// icons on them.
    pub fn part(&self, (lane, step): (usize, usize)) -> Option<ScenePart> {
        match lane {
            0 => self.row().get(step).copied(),
            1 => (step < self.still.lines.len()).then_some(ScenePart::Line(step)),
            2 => self.curve(step).map(|_| ScenePart::Curve(step)),
            _ => None,
        }
    }

    /// The cell that stands for `part`, as (lane, step).
    pub fn cell(&self, part: ScenePart) -> Option<(usize, usize)> {
        match part {
            ScenePart::Line(line) => Some((1, line)),
            ScenePart::Curve(line) => Some((2, line)),
            part => self.row().iter().position(|&one| one == part).map(|at| (0, at)),
        }
    }

    /// The furthest that the lines scroll.
    pub fn last_first(&self) -> usize {
        self.still.lines.len().saturating_sub(SCENE_LINES)
    }

    /// The lines that show, by their place in the list.
    pub fn shown(&self) -> std::ops::Range<usize> {
        let first = self.first.min(self.last_first());
        first..(first + SCENE_LINES).min(self.still.lines.len())
    }
}

/// The letter of a scene: A for the first.
pub fn scene_letter(scene: usize) -> char {
    char::from(b'A' + u8::try_from(scene.min(25)).unwrap_or(0))
}

/// What a scene with no name of its own is called: "Scene A".
pub fn unnamed_scene(scene: usize) -> String {
    format!("Scene {}", scene_letter(scene))
}

/// A line's name in `room`. One that is too long loses the end of the module's
/// name, but not the number after it, and never the control's part. So two
/// controls of one module still differ, and so do two modules of one kind.
pub fn line_name(line: &SceneLine, room: f32, size: f32) -> String {
    if text_width(&line.name, size) <= room {
        return line.name.clone();
    }
    let control = format!(" {}", line.control);
    // The control of a missing module has no part of its own to keep.
    let Some(module) = line.name.strip_suffix(&control).filter(|_| !line.control.is_empty()) else {
        return fit_label(&line.name, room, size).into_owned();
    };
    let numbered = module
        .rsplit_once(' ')
        .filter(|(_, number)| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()));
    let (module, end) = match numbered {
        Some((kind, number)) => (kind, format!(" {number}{control}")),
        None => (module, control),
    };
    let module = fit_label(module, room - text_width(&end, size), size);
    fit_label(&format!("{module}{end}"), room, size).into_owned()
}

/// The well that the lines stand in, in a list drawn in `rect`.
pub fn well(rect: Rect, style: &Style) -> Rect {
    Rect::new(
        rect.position(),
        Size::new(rect.width, rect.height - style.canvas.scene_list.rows_height),
    )
}

/// The whole of a line, `place` lines from the top of the well.
fn line_rect(rect: Rect, place: usize, style: &Style) -> Rect {
    let (well, list) = (well(rect, style), &style.canvas.scene_list);
    let top = well.y + (well.height - SCENE_LINES as f32 * list.line_height) / 2.0;
    Rect::new(
        Point::new(well.x, top + place as f32 * list.line_height),
        Size::new(well.width, list.line_height),
    )
}

/// The room of a line's name, of its track, of its curve's icon, and of its
/// value.
pub fn line_rooms(line: Rect, style: &Style) -> [Rect; 4] {
    let list = &style.canvas.scene_list;
    let part = |x: f32, width: f32| Rect::new(Point::new(x, line.y), Size::new(width, line.height));
    let right = line.x + line.width - list.pad;
    let track = line.x + list.pad + list.name_width;
    let value = right - list.value_width;
    let [before, after] = list.curve_gaps;
    let icon = value - after - list.curve;
    [
        part(line.x + list.pad, list.name_width - list.pad),
        part(track, icon - before - track),
        Rect::new(
            Point::new(icon, line.center_y() - list.curve / 2.0),
            Size::new(list.curve, list.curve),
        ),
        part(value, list.value_width),
    ]
}

/// Where the button of `scene` is on a surface, when there are `scenes`. The
/// buttons fill the item, so one row of them is tall and two rows are low.
fn panel_button(rect: Rect, scenes: usize, scene: usize, style: &Style) -> Rect {
    let list = &style.canvas.scene_list;
    let (rows, columns) = if scenes > PANEL_ROW {
        (2, PANEL_ROW)
    } else {
        (1, scenes)
    };
    let side = |room: f32, count: usize| (room - (count - 1) as f32 * list.letter_gap) / count as f32;
    let size = Size::new(side(rect.width, columns), side(rect.height - list.words_height, rows));
    let x = rect.x + (scene % PANEL_ROW) as f32 * (size.width + list.letter_gap);
    let y = rect.y + (scene / PANEL_ROW) as f32 * (size.height + list.letter_gap);
    Rect::new(Point::new(x, y), size)
}

/// Where `part` of a list drawn in `rect` is, or `None` when it does not show.
pub fn part_rect(rect: Rect, value: &SceneListValue, part: ScenePart, style: &Style) -> Option<Rect> {
    let list = &style.canvas.scene_list;
    let [width, height] = list.letter;
    let top = rect.y + rect.height - list.words_height - height;
    let letter = |place: usize| {
        let x = rect.x + place as f32 * (width + list.letter_gap);
        Rect::new(Point::new(x, top), Size::new(width, height))
    };
    let scenes = value.still.names.len();
    match part {
        ScenePart::Line(line) => {
            let shown = value.shown();
            shown
                .contains(&line)
                .then(|| line_rect(rect, line - shown.start, style))
        }
        ScenePart::Curve(line) => {
            value.curve(line)?;
            let line = part_rect(rect, value, ScenePart::Line(line), style)?;
            Some(line_rooms(line, style)[2])
        }
        ScenePart::Letter(scene) if value.still.on_surface => {
            (scene < scenes).then(|| panel_button(rect, scenes, scene, style))
        }
        ScenePart::Letter(scene) => (scene < scenes).then(|| letter(scene)),
        ScenePart::Add => (scenes < MOST_SCENES).then(|| letter(scenes)),
        ScenePart::Pick | ScenePart::Store => {
            let from_right = if part == ScenePart::Pick {
                list.store_width + list.letter_gap + list.pick_width
            } else {
                list.store_width
            };
            let wide = if part == ScenePart::Pick {
                list.pick_width
            } else {
                list.store_width
            };
            Some(Rect::new(
                Point::new(rect.x + rect.width - from_right, top),
                Size::new(wide, height),
            ))
        }
    }
}

/// The room of the words, a row of their own under the letters.
pub fn words_rect(rect: Rect, style: &Style) -> Rect {
    let height = style.canvas.scene_list.words_height;
    Rect::new(
        Point::new(rect.x, rect.y + rect.height - height),
        Size::new(rect.width, height),
    )
}

/// The part under `point`, if any.
pub fn part_at(rect: Rect, value: &SceneListValue, point: Point, style: &Style) -> Option<ScenePart> {
    // The icon stands on its line, so it comes first.
    let icons = value.shown().map(ScenePart::Curve);
    icons
        .chain(value.shown().map(ScenePart::Line))
        .chain(value.row())
        .find(|&part| part_rect(rect, value, part, style).is_some_and(|area| area.contains(point)))
}

/// The shapes of a list drawn in `rect`. Its words are text in the paint list.
pub fn shapes(rect: Rect, value: Option<&SceneListValue>, style: &Style) -> Vec<Shape> {
    let controls = &style.canvas.controls;
    let on_surface = value.is_some_and(|value| value.still.on_surface);
    let mut shapes = Vec::new();
    if !on_surface {
        shapes.push(crate::controls::sunk(well(rect, style), controls.display_radius, style));
    }
    let Some(value) = value else {
        return shapes;
    };
    for (place, line) in value.shown().enumerate() {
        let [_, room, icon, _] = line_rooms(line_rect(rect, place, style), style);
        let coming = value.still.coming.is_some();
        shapes.extend(track_shapes(
            room,
            &value.still.lines[line].track,
            value.live.get(line),
            coming,
            style,
        ));
        // A box, and not the colour alone, says that the curve is its own.
        if value.curve(line).is_some_and(|choice| choice > 0) {
            shapes.push(Shape::new(
                icon,
                controls.cell_radius,
                style.surfaces.control_body,
                style.surfaces.control_edge,
                style.canvas.scene_list.curve_edge,
            ));
        }
    }
    shapes.extend(thumb_shape(rect, value, style));
    for part in value.row() {
        if let Some(area) = part_rect(rect, value, part, style) {
            shapes.extend(button_shapes(area, part, value, style));
        }
    }
    shapes
}

/// A box with no edge.
fn fill(x: f32, y: f32, width: f32, height: f32, radius: f32, colour: Color) -> Shape {
    Shape::new(
        Rect::new(Point::new(x, y), Size::new(width, height)),
        radius,
        colour,
        Color::TRANSPARENT,
        0.0,
    )
}

/// The bar at the right edge of the well that says which of the lines show. It
/// is there only when some do not, and it cannot be held.
fn thumb_shape(rect: Rect, value: &SceneListValue, style: &Style) -> Option<Shape> {
    let (lines, shown) = (value.still.lines.len(), value.shown());
    if lines <= SCENE_LINES {
        return None;
    }
    let (well, wide) = (well(rect, style), style.canvas.scene_list.thumb);
    let inset = style.chrome.scroll.inset;
    let room = well.height - 2.0 * inset;
    let share = |count: usize| count as f32 / lines as f32 * room;
    Some(fill(
        well.x + well.width - inset - wide,
        well.y + inset + share(shown.start),
        wide,
        share(shown.len()),
        wide / 2.0,
        style.chrome.quiet,
    ))
}

/// A level or upright line, `width` thick.
fn line(from: (f32, f32), to: (f32, f32), width: f32, colour: Color) -> Shape {
    let (left, top) = (from.0.min(to.0), from.1.min(to.1));
    let half = width / 2.0;
    let across = (from.0 - to.0).abs() + width;
    let down = (from.1 - to.1).abs() + width;
    fill(left - half, top - half, across, down, 0.0, colour)
}

/// The dashed ring round `area`, of the scene that comes.
fn ring(area: Rect, style: &Style) -> Vec<Shape> {
    let (right, bottom) = (area.x + area.width, area.y + area.height);
    let corners = [
        (area.x, area.y),
        (right, area.y),
        (right, bottom),
        (area.x, bottom),
        (area.x, area.y),
    ]
    .map(|(x, y)| Point::new(x, y));
    dashes(&corners, style.canvas.controls.crossing_dash)
        .into_iter()
        .map(|(from, to)| {
            let width = style.canvas.scene_list.ring;
            line((from.x, from.y), (to.x, to.y), width, style.roles.light_on)
        })
        .collect()
}

/// Where a place from 0 to 1 on a line's travel is, in the track's `room`.
fn mark_x(room: Rect, at: f32) -> f32 {
    room.x + at.clamp(0.0, 1.0) * room.width
}

/// The room of each mark's letter, with true where the letter stands left of
/// its mark. The letters stand outside the two marks, so the part between
/// them, where the dot moves, is free. `dot` is where the control is at rest:
/// the letter of the scene that is there stands on the other side of its mark,
/// where there is room for it.
pub fn mark_letters(
    room: Rect,
    from: Option<SceneMark>,
    to: SceneMark,
    dot: Option<f32>,
    style: &Style,
) -> Vec<(SceneMark, Rect, bool)> {
    let list = &style.canvas.scene_list;
    let left_of = |mark: SceneMark, other: Option<SceneMark>| match other {
        // Two marks at one place still have a side each.
        Some(other) if other.at == mark.at => mark.scene < other.scene,
        Some(other) => mark.at < other.at,
        None => false,
    };
    let size = style.type_scale.small;
    let width = text_width("W", size);
    let place = |mark: SceneMark, left: bool| {
        let x = mark_x(room, mark.at) + if left { -list.mark_gap - width } else { list.mark_gap };
        let top = room.center_y() - list.mark[1] / 2.0 - size / 2.0 - list.mark_rise;
        (mark, Rect::new(Point::new(x, top), Size::new(width, size)), left)
    };
    // Room for both letters between the marks, or no second mark.
    let free = from.is_none_or(|from| (from.at - to.at).abs() * room.width > 2.0 * (width + 2.0 * list.mark_gap));
    let away = dot.filter(|&dot| free && dot != to.at).map(|dot| dot > to.at);
    from.map(|from| place(from, left_of(from, Some(to))))
        .into_iter()
        .chain([place(to, away.unwrap_or_else(|| left_of(to, from)))])
        .collect()
}

/// The dashes between the two values of a control that has no way between
/// them.
fn word_dashes(room: Rect, from: &str, to: &str, style: &Style) -> Vec<Shape> {
    let list = &style.canvas.scene_list;
    let size = style.type_scale.body;
    let wide = |word: &str| text_width(word, size).min(word_room(room, style)) + list.letter_gap;
    let (start, end) = (room.x + wide(from), room.x + room.width - wide(to));
    if end <= start {
        return Vec::new();
    }
    let ends = [start, end].map(|x| Point::new(x, room.center_y()));
    dashes(&ends, style.canvas.controls.crossing_dash)
        .into_iter()
        .map(|(from, to)| {
            line(
                (from.x, from.y),
                (to.x, to.y),
                list.track / 2.0,
                style.surfaces.text_dim,
            )
        })
        .collect()
}

/// How wide one of the two words in a track's `room` may be.
pub fn word_room(room: Rect, style: &Style) -> f32 {
    (room.width - style.canvas.scene_list.letter_gap) / 2.0
}

/// The track of one line in `room`: the travel, the part that the change
/// moves over, the marks, and the dot. A line with words has only
/// dashes between them.
fn track_shapes(room: Rect, track: &SceneTrack, live: Option<&SceneLive>, coming: bool, style: &Style) -> Vec<Shape> {
    let list = &style.canvas.scene_list;
    let (middle, thick) = (room.center_y(), list.track);
    let bar = |from: f32, to: f32, colour| fill(from, middle - thick / 2.0, to - from, thick, thick / 2.0, colour);
    let (from, to) = match track {
        SceneTrack::Travel { from, to } => (from, to),
        SceneTrack::Words { from, to } => return word_dashes(room, from, to, style),
        SceneTrack::Rest | SceneTrack::Missing => return Vec::new(),
    };
    let x = |at: f32| mark_x(room, at);
    let mut shapes = vec![bar(room.x, room.x + room.width, style.surfaces.control_edge)];
    if let (true, Some(from)) = (coming, from) {
        let (low, high) = (x(from.at.min(to.at)), x(from.at.max(to.at)));
        shapes.push(bar(low, high, style.roles.light_on));
    }
    for mark in from.iter().chain([to]) {
        let [wide, high] = list.mark;
        shapes.push(fill(
            x(mark.at) - wide / 2.0,
            middle - high / 2.0,
            wide,
            high,
            0.0,
            style.surfaces.text_dim,
        ));
    }
    if let Some(live) = live {
        let side = list.dot;
        shapes.push(fill(
            x(live.at) - side / 2.0,
            middle - side / 2.0,
            side,
            side,
            side / 2.0,
            style.surfaces.text,
        ));
    }
    shapes
}

/// The body of a letter, "+", or Store, with the ring of the scene that comes,
/// the dot of one that is changed, and the strokes of "+".
fn button_shapes(area: Rect, part: ScenePart, value: &SceneListValue, style: &Style) -> Vec<Shape> {
    let (controls, list) = (&style.canvas.controls, &style.canvas.scene_list);
    let there = part == ScenePart::Letter(value.still.there);
    let lit = part == ScenePart::Pick && value.still.picking;
    let body = if lit {
        style.buttons.lit.normal.fill
    } else if there {
        style.roles.light_on
    } else {
        style.surfaces.control_body
    };
    let mut shapes = vec![Shape::new(area, controls.cell_radius, body, Color::TRANSPARENT, 0.0)];
    if part == ScenePart::Add {
        let (centre, arm) = (area.center(), list.plus / 2.0);
        let ink = if value.enabled(part) {
            style.surfaces.text
        } else {
            style.surfaces.text_dim
        };
        shapes.push(line(
            (centre.x - arm, centre.y),
            (centre.x + arm, centre.y),
            list.ring,
            ink,
        ));
        shapes.push(line(
            (centre.x, centre.y - arm),
            (centre.x, centre.y + arm),
            list.ring,
            ink,
        ));
    }
    if let ScenePart::Letter(scene) = part
        && value.still.coming == Some(scene)
    {
        shapes.extend(ring(area.expand(list.ring_gap), style));
    }
    if there && value.changed {
        let side = list.changed_dot;
        shapes.push(fill(
            area.x + area.width - side / 2.0,
            area.y - side / 2.0,
            side,
            side,
            side / 2.0,
            style.roles.value,
        ));
    }
    shapes
}

#[cfg(test)]
mod tests;
