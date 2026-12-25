//! The words some faces write over their pictures: a waveform's notes,
//! a bar's place, and a key column's names (module-faces.md, The Waveform
//! face, The bar form, The lamp column).

use super::{CanvasModel, one_line};
use kudelma_ui::paint::{Align, TextPainter};
use kudelma_ui_core::{Point, Rect};

impl CanvasModel<'_> {
    /// A waveform face's words, dim, in the row under the picture: where a
    /// slow cycle is now at the left, and its voices' notes or its table at
    /// the right (module-faces.md, The Waveform face, The row of words).
    pub(super) fn paint_wave_words(
        &self,
        picture: &crate::face::wave::WavePicture,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let Some(row) = layout.readouts else { return };
        let mut run = |text: &str, align: Align| {
            let x = if align == Align::Right {
                row.x + row.width
            } else {
                row.x
            };
            painter.text(&one_line(
                text,
                label_px,
                row.width * zoom,
                align,
                to_screen(Point::new(x, row.center_y())),
                self.style.surfaces.text_dim,
                clip,
            ));
        };
        if !picture.place.is_empty() {
            run(&picture.place, Align::Left);
        }
        if !picture.notes.is_empty() {
            run(&picture.notes, Align::Right);
        }
    }

    /// A bar face's words: the bar at the left, and the beat at the right
    /// at the badge's size (module-faces.md, The bar form).
    pub(super) fn paint_bar_words(
        &self,
        picture: &crate::face::bar::BarPicture,
        live: &crate::face::bar::BarLive,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let [(bar, left), (beat, right)] = crate::face::bar::words(layout, picture, live, self.style);
        let room = layout.plot.width * 0.5 * zoom;
        painter.text(&one_line(
            &bar,
            label_px,
            room,
            Align::Left,
            to_screen(left),
            self.style.surfaces.text,
            clip,
        ));
        painter.text(&one_line(
            &beat,
            // At the badge's size, as the label's is quantised.
            (crate::tile_text::BADGE_SIZE * zoom * 2.0).round() / 2.0,
            room,
            Align::Right,
            to_screen(right),
            self.style.surfaces.text_dim,
            clip,
        ));
    }

    /// A key column's note names, each centred in its key, light on an
    /// unlit key and dark on a lit one (module-faces.md, The lamp column,
    /// Keys).
    pub(super) fn paint_key_names(
        &self,
        picture: &crate::face::lamps::LampPicture,
        live: Option<&crate::face::lamps::LampsLive>,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let room = self.style.faces.keys.width * zoom;
        for (name, middle, colour) in crate::face::lamps::key_names(layout, picture, live, self.style) {
            painter.text(&one_line(
                name,
                label_px,
                room,
                Align::Center,
                to_screen(middle),
                colour,
                clip,
            ));
        }
    }
}
