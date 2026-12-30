//! A Scene list's words (panel-widgets.md, Scene list): the name and the value
//! of each control, the letters, Store, and the row that says which scene is
//! there or comes.

use super::{CanvasModel, one_line};
use crate::controls::PanelValues;
use crate::scene::{ModuleView, WidgetViewKind, fit_label};
use crate::scene_list::{
    SceneListValue, ScenePart, SceneTrack, line_name, line_rooms, mark_letters, part_rect, scene_letter, well,
    word_room, words_rect,
};
use kudelma_ui::paint::{Align, TextPainter};
use kudelma_ui_core::{Color, Point, Rect, Size};

/// What the lines say while the list has no control.
const EMPTY: [&str; 2] = ["Press Pick, then the", "controls that change."];

/// What a line says when this build does not have its module.
const MISSING: &str = "missing";

/// Paints one run of text in a room: its size, its side, and its colour.
type Write<'a> = dyn FnMut(&str, f32, Rect, Align, Color) + 'a;

impl CanvasModel<'_> {
    /// Paints the words of each Scene list on `module`.
    pub(super) fn paint_scene_words(
        &self,
        (module, values): (&ModuleView, &PanelValues),
        (zoom, clip): (f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        for (index, widget) in module.panel.widgets.iter().enumerate() {
            if !matches!(widget.kind, WidgetViewKind::Scenes) {
                continue;
            }
            let (Some(rect), Some(value)) = (
                module.widget_bounds(index),
                values.get(module.id, index).and_then(|v| v.scenes.as_ref()),
            ) else {
                continue;
            };
            let mut write = |text: &str, size: f32, room: Rect, align: Align, colour: Color| {
                let x = match align {
                    Align::Left => room.x,
                    Align::Center => room.center_x(),
                    Align::Right => room.x + room.width,
                };
                let at = to_screen(Point::new(x, room.center_y()));
                painter.text(&one_line(text, size * zoom, room.width * zoom, align, at, colour, clip));
            };
            if !value.still.on_surface {
                self.write_scene_lines(rect, value, &mut write);
            }
            self.write_scene_row(rect, value, &mut write);
            self.paint_curve_icons(rect, value, (zoom, clip), to_screen, painter);
        }
    }

    /// The name, the two words, and the value of each line that shows.
    fn write_scene_lines(&self, rect: Rect, value: &SceneListValue, write: &mut Write<'_>) {
        let style = self.style;
        let (small, body) = (style.type_scale.small, style.type_scale.body);
        let (ink, dim) = (style.surfaces.text, style.surfaces.text_dim);
        if value.still.lines.is_empty() {
            let room = well(rect, style);
            let height = style.canvas.scene_list.line_height;
            for (text, up) in EMPTY.into_iter().zip([0.5, -0.5]) {
                let top = Point::new(room.x, room.center_y() - (up + 0.5) * height);
                write(
                    text,
                    body,
                    Rect::new(top, Size::new(room.width, height)),
                    Align::Center,
                    dim,
                );
            }
            return;
        }
        for line in value.shown() {
            let Some(area) = part_rect(rect, value, ScenePart::Line(line), style) else {
                continue;
            };
            let [name, track, _, right] = line_rooms(area, style);
            let still = &value.still.lines[line];
            let missing = still.track == SceneTrack::Missing;
            write(
                &line_name(still, name.width, body),
                body,
                name,
                Align::Left,
                if missing { dim } else { ink },
            );
            match &still.track {
                SceneTrack::Travel { from, to } => {
                    let dot = value.live.get(line).filter(|_| value.still.coming.is_none());
                    for (mark, room, left) in mark_letters(track, *from, *to, dot.map(|live| live.at), style) {
                        // The mark of "Now" has no letter.
                        let Some(scene) = mark.scene else {
                            continue;
                        };
                        let align = if left { Align::Right } else { Align::Left };
                        write(&scene_letter(scene).to_string(), small, room, align, dim);
                    }
                }
                // The value that is there is bright, and the one that comes
                // is dim.
                SceneTrack::Words { from, to } => {
                    let most = word_room(track, style);
                    write(&fit_label(from, most, body), body, track, Align::Left, ink);
                    write(&fit_label(to, most, body), body, track, Align::Right, dim);
                }
                SceneTrack::Rest => {}
                SceneTrack::Missing => write(MISSING, body, track, Align::Center, dim),
            }
            if let Some(live) = value.live.get(line).filter(|_| !missing) {
                write(
                    &fit_label(&live.text, right.width, body),
                    body,
                    right,
                    Align::Right,
                    ink,
                );
            }
        }
    }

    /// The icon of each line's curve: dim while it follows the Scene, and in
    /// the text colour, in the box that the shapes draw, when it is its own.
    fn paint_curve_icons(
        &self,
        rect: Rect,
        value: &SceneListValue,
        (zoom, clip): (f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let (style, side) = (self.style, self.style.icons.row);
        for line in value.shown() {
            let Some(choice) = value.curve(line) else { continue };
            let Some(area) = part_rect(rect, value, ScenePart::Curve(line), style) else {
                continue;
            };
            let Some(&icon) = value.still.curves.icons.get(choice) else {
                continue;
            };
            let corner = Point::new(area.center_x() - side / 2.0, area.center_y() - side / 2.0);
            let place = Rect::new(to_screen(corner), Size::new(side, side) * zoom);
            let ink = if choice == 0 {
                style.surfaces.text_dim
            } else {
                style.surfaces.text
            };
            painter.icon(&self.choice_icon_run(icon, place, ink, clip));
        }
    }

    /// The letters, Store, and the words under them.
    fn write_scene_row(&self, rect: Rect, value: &SceneListValue, write: &mut Write<'_>) {
        let style = self.style;
        let body = style.type_scale.body;
        for part in value.row() {
            let Some(area) = part_rect(rect, value, part, style) else {
                continue;
            };
            let ink = if value.enabled(part) {
                style.surfaces.text
            } else {
                style.surfaces.text_dim
            };
            match part {
                ScenePart::Letter(scene) => {
                    let ink = if scene == value.still.there {
                        style.surfaces.canvas
                    } else {
                        ink
                    };
                    // A button on a surface has the scene's name, cut to it.
                    let name = value.still.names.get(scene).filter(|_| value.still.on_surface);
                    let room = area.width - 2.0 * style.canvas.scene_list.letter_gap;
                    let text = name.map_or_else(
                        || scene_letter(scene).to_string(),
                        |name| fit_label(name, room, body).into_owned(),
                    );
                    write(&text, body, area, Align::Center, ink);
                }
                ScenePart::Pick => {
                    let ink = if value.still.picking {
                        style.buttons.lit.normal.text
                    } else {
                        ink
                    };
                    write("Pick", body, area, Align::Center, ink);
                }
                ScenePart::Store => write("Store", body, area, Align::Center, ink),
                ScenePart::Line(_) | ScenePart::Curve(_) | ScenePart::Add => {}
            }
        }
        let room = words_rect(rect, style);
        let words = value.words(room.width, body);
        write(&words, body, room, Align::Left, style.surfaces.text);
    }
}
