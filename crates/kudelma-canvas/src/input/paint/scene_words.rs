//! A Scene list's words (panel-widgets.md, Scene list): the name and the value
//! of each control, the letters, Store, and the row that says which scene is
//! there or comes.

use super::{CanvasModel, one_line};
use crate::controls::PanelValues;
use crate::scene::{ModuleView, WidgetViewKind, fit_label, text_width};
use crate::scene_list::{
    SceneListValue, ScenePart, SceneTrack, line_name, line_rooms, mark_letters, part_rect, scene_letter, well,
    word_room, words_rect,
};
use kudelma_ui::paint::{Align, TextPainter};
use kudelma_ui_core::{Color, Point, Rect, Size};

/// What the lines say while the list has no control.
const EMPTY: [&str; 2] = [
    "No controls yet. Right-click a control",
    "on another tile, and choose Add to Scene.",
];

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
            self.write_scene_lines(rect, value, &mut write);
            self.write_scene_row(rect, value, &mut write);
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
            let [name, track, right] = line_rooms(area, style);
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
                    for (mark, room, left) in mark_letters(track, *from, *to, style) {
                        let align = if left { Align::Right } else { Align::Left };
                        write(&scene_letter(mark.scene).to_string(), small, room, align, dim);
                    }
                }
                SceneTrack::Words { from, to } => {
                    let most = word_room(track, style);
                    // The value that is there is bright: the first one while a
                    // scene comes, and the last one at rest.
                    let coming = value.still.coming.is_some();
                    if let Some(from) = from {
                        let ink = if coming { ink } else { dim };
                        write(&fit_label(from, most, body), body, track, Align::Left, ink);
                    }
                    let ink = if coming && from.is_some() { dim } else { ink };
                    write(&fit_label(to, most, body), body, track, Align::Right, ink);
                }
                SceneTrack::Missing => write(MISSING, body, track, Align::Center, dim),
            }
            if let Some(live) = value.live.get(line).filter(|_| !missing) {
                write(&live.text, body, right, Align::Right, ink);
            }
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
                    write(&scene_letter(scene).to_string(), body, area, Align::Center, ink);
                }
                ScenePart::Store => write("Store", body, area, Align::Center, ink),
                ScenePart::Line(_) | ScenePart::Add => {}
            }
        }
        // The name is cut and the time never is, so the time takes its room
        // first (scene.md, The tile).
        let room = words_rect(rect, style);
        let end = value.end();
        let left = room.width - text_width(&end, body);
        let words = format!("{}{end}", fit_label(&value.name, left, body));
        write(&words, body, room, Align::Left, style.surfaces.text);
    }
}
