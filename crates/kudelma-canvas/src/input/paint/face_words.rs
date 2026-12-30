//! The words some faces write over their pictures: a waveform's notes,
//! a ring's ratio, a bar's place, and a key column's names (module-faces.md, The Waveform
//! face, The bar form, The lamp column).

use super::{CanvasInput, CanvasModel, PanelValues, one_line};
use kudelma_ui::paint::{Align, TextPainter};
use kudelma_ui_core::{Point, Rect};

impl CanvasModel<'_> {
    /// The words that move with what a face measures: a circle face's size as
    /// a number, and "Mono" on a stereo field face's band (module-faces.md,
    /// The circle face, The stereo field face).
    pub(super) fn paint_measured_words(
        &self,
        (state, values): (&CanvasInput, &PanelValues),
        face: (u32, usize),
        (layout, value): (&crate::face::FaceLayout, &crate::face::FaceValue),
        (label_px, room, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let dim = self.style.surfaces.text_dim;
        if let crate::face::FacePicture::Circle(names) = &value.picture {
            let live = state.faces.circle(face).or_else(|| values.circle_live(face.0, face.1));
            let (text, at) = crate::face::circle::size_words(layout, *names, live);
            painter.text(&one_line(&text, label_px, room, Align::Left, to_screen(at), dim, clip));
        }
        if let crate::face::FacePicture::Field(picture) = &value.picture {
            let live = state.faces.field(face).or_else(|| values.field_live(face.0, face.1));
            if let Some((text, at)) = live.and_then(|live| crate::face::field::mono_word(layout, picture, live)) {
                painter.text(&one_line(text, label_px, room, Align::Left, to_screen(at), dim, clip));
            }
        }
    }

    /// A transfer face's words beside its plot: the first fact in the text
    /// colour, the rest dim (module-faces.md, G8).
    pub(super) fn paint_transfer_words(
        &self,
        picture: &crate::face::transfer::TransferPicture,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let room = layout.words.map_or(0.0, |column| column.width) * zoom;
        let lines = crate::face::transfer::word_lines(layout, picture);
        for (n, (text, at)) in lines.into_iter().enumerate() {
            let colour = [self.style.surfaces.text, self.style.surfaces.text_dim][usize::from(n > 0)];
            painter.text(&one_line(
                text,
                label_px,
                room,
                Align::Left,
                to_screen(at),
                colour,
                clip,
            ));
        }
    }

    /// A waveform face's words, dim, in the row under the picture: where a
    /// slow cycle is now or the module's own readout at the left, and its
    /// voices' notes or its table at the right (module-faces.md, The Waveform face, The row of words).
    /// Over bars its own words stand at the left of the band between the
    /// two, where neither runs (The Additive's picture).
    pub(super) fn paint_wave_words(
        &self,
        (picture, over_bars): (&crate::face::wave::WavePicture, bool),
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        if let Some(stack) = &picture.stack {
            self.paint_stack_words(stack, layout, (label_px, zoom, clip), to_screen, painter);
            return;
        }
        let band = || {
            let plot = layout.plot;
            let size = kudelma_ui_core::Size::new(plot.width, self.style.faces.levels.words);
            Rect::new(Point::new(plot.x, plot.y + plot.height), size)
        };
        let Some(row) = layout.readouts.or_else(|| over_bars.then(band)) else {
            return;
        };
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
            let left = picture.words_left || layout.readouts.is_none();
            let align = if left { Align::Left } else { Align::Right };
            run(&picture.notes, align);
        }
    }

    /// A number line's labels, each centred at its place (module-faces.md, The
    /// number line).
    pub(super) fn paint_line_labels<'a>(
        &self,
        labels: impl Iterator<Item = (&'a str, Point)>,
        (label_px, room, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        for (text, anchor) in labels {
            let (at, dim) = (to_screen(anchor), self.style.surfaces.text_dim);
            painter.text(&one_line(text, label_px, room, Align::Center, at, dim, clip));
        }
    }

    /// The words of a table's waves, in the row under them: which wave plays
    /// at the left, and the table's name at the right (module-faces.md, A
    /// table's waves).
    fn paint_stack_words(
        &self,
        stack: &crate::face::wave::stack::StackPicture,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let Some([left, right]) = crate::face::wave::stack::words_at(layout) else {
            return;
        };
        let width = right.x - left.x;
        let lines = [(&stack.words, Align::Left, left), (&stack.name, Align::Right, right)];
        for (text, align, at) in lines.into_iter().filter(|(text, ..)| !text.is_empty()) {
            painter.text(&one_line(
                text,
                label_px,
                width * zoom,
                align,
                to_screen(at),
                self.style.surfaces.text_dim,
                clip,
            ));
        }
    }

    /// A note picture's words: what it shows at the left of the row under
    /// it and how long it is at the right, and "in" after the key where the
    /// key has a row of its own (module-faces.md, The note picture).
    pub(super) fn paint_note_words(
        &self,
        picture: &crate::face::notes::NotesPicture,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        for (text, anchor, side) in crate::face::notes::labels(layout, picture, self.style) {
            let align = match side {
                crate::face::taps::Side::Start => Align::Left,
                crate::face::taps::Side::Centre => Align::Center,
                crate::face::taps::Side::End => Align::Right,
            };
            painter.text(&one_line(
                text,
                label_px,
                layout.area.width * zoom,
                align,
                to_screen(anchor),
                self.style.surfaces.text_dim,
                clip,
            ));
        }
    }

    /// A voice fan's words: each voice's number under its dot, and the readout
    /// (module-faces.md, The voice fan).
    pub(super) fn paint_fan_words(
        &self,
        picture: &crate::face::fan::FanPicture,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        for (text, anchor, side) in crate::face::fan::labels(layout, picture) {
            let align = match side {
                crate::face::taps::Side::Start => Align::Left,
                crate::face::taps::Side::Centre => Align::Center,
                crate::face::taps::Side::End => Align::Right,
            };
            painter.text(&one_line(
                &text,
                label_px,
                layout.area.width * zoom,
                align,
                to_screen(anchor),
                self.style.surfaces.text_dim,
                clip,
            ));
        }
    }

    /// The names of a phrase picture's highest and lowest note, left of them, or
    /// why it has no notes, in the middle (module-faces.md, The phrase picture).
    pub(super) fn paint_phrase_words(
        &self,
        picture: &crate::face::phrase::PhrasePicture,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        for (name, at) in crate::face::phrase::labels(layout, picture) {
            painter.text(&one_line(
                name,
                label_px,
                self.style.faces.phrase.names * zoom,
                Align::Left,
                to_screen(at),
                self.style.surfaces.text_dim,
                clip,
            ));
        }
        if let Some((words, middle)) = crate::face::phrase::empty(layout, picture) {
            painter.text(&one_line(
                words,
                label_px,
                layout.area.width * zoom,
                Align::Center,
                to_screen(middle),
                self.style.surfaces.text_dim,
                clip,
            ));
        }
    }

    /// A phase ring's words: in its middle at the readout's size, and the
    /// rest dim (module-faces.md, The phase ring as built).
    pub(super) fn paint_ring_words(
        &self,
        picture: &crate::phase_ring::RingPicture,
        live: &crate::phase_ring::RingLive,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        for words in crate::phase_ring::words(layout, picture, live) {
            let (size, colour) = if words.main {
                // Quantised as the label's is.
                let size = (crate::tile_text::READOUT_SIZE * zoom * 2.0).round() / 2.0;
                (size, self.style.surfaces.text)
            } else {
                (label_px, self.style.surfaces.text_dim)
            };
            painter.text(&one_line(
                &words.text,
                size,
                layout.area.width * zoom,
                Align::Center,
                to_screen(words.at),
                colour,
                clip,
            ));
        }
    }

    /// Words at the right end of the readout row, so they keep their place
    /// while the readout at its left changes: what a slice face does, and
    /// what sets a stems face's pitch (module-faces.md, The slice form, The
    /// response curve's stems form).
    pub(super) fn paint_beside_readout(
        &self,
        words: &str,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let Some(row) = layout.readouts else { return };
        painter.text(&one_line(
            words,
            label_px,
            row.width * zoom,
            Align::Right,
            to_screen(Point::new(row.x + row.width, row.center_y())),
            self.style.canvas.port_label,
            clip,
        ));
    }

    /// A lane face's words: the settings under its rows, and beside the gates
    /// in the upper row how long the last one was, and which comes next
    /// (module-faces.md, The lane form).
    pub(super) fn paint_lane_words(
        &self,
        live: &crate::LaneLive,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let room = layout.plot.width * zoom;
        let dim = self.style.surfaces.text_dim;
        // Under the boxes' left edge, where the words over them stand too.
        let row = layout.readouts.map(|row| Point::new(layout.plot.x, row.center_y()));
        let words = row.map(|at| (live.words.as_str(), at, self.style.surfaces.text));
        let words = words.filter(|(text, ..)| !text.is_empty());
        let upper = crate::face::lane::upper_words(layout, live, self.style);
        for (text, at, colour) in words
            .into_iter()
            .chain(upper.into_iter().map(|(text, at)| (text, at, dim)))
        {
            painter.text(&one_line(
                text,
                label_px,
                room,
                Align::Left,
                to_screen(at),
                colour,
                clip,
            ));
        }
    }

    /// The gap between two clocks, under the lane, where the trace follows
    /// one (module-faces.md, A clock's gap).
    pub(super) fn paint_gap_words(
        &self,
        gap: &crate::time_trace::Gap,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let Some(row) = layout.readouts else {
            return;
        };
        painter.text(&one_line(
            &gap.words(),
            label_px,
            layout.plot.width * zoom,
            Align::Left,
            to_screen(Point::new(layout.plot.x, row.center_y())),
            self.style.surfaces.text,
            clip,
        ));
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
        // The left words have the whole row where none stand at the right.
        let room = layout.plot.width * if beat.is_empty() { 1.0 } else { 0.5 } * zoom;
        painter.text(&one_line(
            &bar,
            label_px,
            room,
            Align::Left,
            to_screen(left),
            self.style.surfaces.text,
            clip,
        ));
        if beat.is_empty() {
            return;
        }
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

    /// Each held note's name, centred in its part's cell, dark on the
    /// pitch colour (module-faces.md, The part cells).
    pub(super) fn paint_part_names(
        &self,
        live: &crate::face::parts::PartsLive,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let room = self.style.faces.parts.width * zoom;
        for (name, middle, colour) in crate::face::parts::names(layout, live, self.style) {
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

    /// The number of the voice in each lamp that carries one
    /// (module-faces.md, Voice numbers in the lamps).
    pub(super) fn paint_lamp_voices(
        &self,
        picture: &crate::face::lamps::LampPicture,
        live: Option<&crate::face::lamps::LampsLive>,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let room = self.style.faces.lamp.cell * zoom;
        for (number, middle, colour) in crate::face::lamps::voice_numbers(layout, picture, live, self.style) {
            painter.text(&one_line(
                &number,
                label_px,
                room,
                Align::Center,
                to_screen(middle),
                colour,
                clip,
            ));
        }
    }

    /// The word beside a lamp column's arrow (module-faces.md, The arrow in
    /// a lamp column).
    pub(super) fn paint_lamp_arrow(
        &self,
        picture: &crate::face::lamps::LampPicture,
        live: Option<&crate::face::lamps::LampsLive>,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        if let Some((word, at)) = crate::face::lamps::arrow_word(layout, picture, live, self.style) {
            let room = crate::text_width(word, self.style.canvas.text.label) * 2.0 * zoom;
            let dim = self.style.surfaces.text_dim;
            painter.text(&one_line(word, label_px, room, Align::Right, to_screen(at), dim, clip));
        }
    }

    /// The voice cells' words: each voice's number in its cell, and what
    /// goes to the output at the bottom right (module-faces.md, The voice
    /// cells).
    pub(super) fn paint_voice_words(
        &self,
        picture: &crate::face::voices::VoicesPicture,
        live: Option<&crate::face::voices::VoicesLive>,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let room = layout.plot.width * zoom;
        for (number, at, centred, colour) in crate::face::voices::numbers(layout, picture, live, self.style) {
            let align = if centred { Align::Center } else { Align::Left };
            painter.text(&one_line(&number, label_px, room, align, to_screen(at), colour, clip));
        }
        for (name, at, colour) in crate::face::voices::names(layout, picture, live, self.style) {
            painter.text(&one_line(
                &name,
                label_px,
                room,
                Align::Right,
                to_screen(at),
                colour,
                clip,
            ));
        }
        if let (Some(live), Some(row)) = (live, layout.readouts) {
            let right = Point::new(layout.plot.x + layout.plot.width, row.center_y());
            painter.text(&one_line(
                &live.words,
                label_px,
                room,
                Align::Right,
                to_screen(right),
                self.style.surfaces.text_dim,
                clip,
            ));
        }
    }

    /// The words under a picture with time across, dim: its two ends at the
    /// ends of the row, and now under its line (module-faces.md, The shape
    /// form, Time across).
    pub(super) fn paint_time_marks(
        &self,
        marks: &[(String, f32)],
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let Some(row) = layout.readouts else {
            return;
        };
        for (text, place) in marks {
            let align = match *place {
                ..=0.0 => Align::Left,
                1.0.. => Align::Right,
                _ => Align::Center,
            };
            let x = layout.plot.x + place * layout.plot.width;
            painter.text(&one_line(
                text,
                label_px,
                row.width * zoom,
                align,
                to_screen(Point::new(x, row.center_y())),
                self.style.surfaces.text_dim,
                clip,
            ));
        }
    }

    /// A contour's words: how many voices it does not show, in the middle of
    /// its title band, and the name of the level it falls to, left of that
    /// level's line (module-faces.md, The contour form).
    pub(super) fn paint_contour_words(
        &self,
        (picture, words): (&crate::face::contour::ContourPicture, Option<String>),
        layout: &crate::face::FaceLayout,
        (label_px, room, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let corner = words.map(|words| (words, crate::face::contour::words_place(layout), Align::Center));
        let named = crate::face::contour::label(layout, picture);
        let named = named.into_iter().map(|(name, at)| (name.to_string(), at, Align::Right));
        for (text, at, align) in corner.into_iter().chain(named) {
            painter.text(&one_line(
                &text,
                label_px,
                room,
                align,
                to_screen(at),
                self.style.surfaces.text_dim,
                clip,
            ));
        }
    }

    /// The numbers of slide rows and the words under them (module-faces.md,
    /// The slide rows).
    pub(super) fn paint_slides_words(
        &self,
        (picture, live): (
            &crate::face::slides::SlidesPicture,
            Option<&crate::face::slides::SlidesLive>,
        ),
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        for word in crate::face::slides::labels(layout, picture, live) {
            let align = match word.side {
                crate::face::taps::Side::Start => Align::Left,
                crate::face::taps::Side::Centre => Align::Center,
                crate::face::taps::Side::End => Align::Right,
            };
            let surfaces = &self.style.surfaces;
            painter.text(&one_line(
                &word.text,
                label_px,
                layout.area.width * zoom,
                align,
                to_screen(word.at),
                if word.value { surfaces.text } else { surfaces.text_dim },
                clip,
            ));
        }
    }

    /// The numbers under a copies strip, and "voice 1" at the left where the
    /// module has more than one (module-faces.md, The copies strip).
    pub(super) fn paint_copies_words(
        &self,
        many: bool,
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let (numbers, left) = crate::face::copies::numbers(layout);
        let room = layout.plot.width * zoom;
        let dim = self.style.surfaces.text_dim;
        for (number, at) in numbers {
            painter.text(&one_line(
                &number,
                label_px,
                room,
                Align::Center,
                to_screen(at),
                dim,
                clip,
            ));
        }
        if many {
            painter.text(&one_line(
                "voice 1",
                label_px,
                room,
                Align::Left,
                to_screen(left),
                dim,
                clip,
            ));
        }
    }

    /// One line of words at the left of the row under a picture, dim: what a
    /// function curve reads and gives now. Any other face writes none
    /// (module-faces.md, The function curve).
    pub(super) fn paint_row_now(
        &self,
        (state, module, widget): (&super::CanvasInput, u32, usize),
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let live = state.faces.function((module, widget));
        let live = live.or_else(|| self.values?.function_live(module, widget));
        let (Some(row), Some(live)) = (layout.readouts, live) else {
            return;
        };
        painter.text(&one_line(
            &live.words,
            label_px,
            row.width * zoom,
            Align::Left,
            to_screen(Point::new(row.x, row.center_y())),
            self.style.surfaces.text,
            clip,
        ));
    }

    /// The two words in the row under value bars, at its ends, dim
    /// (module-faces.md, The value bars).
    pub(super) fn paint_bar_ends(
        &self,
        (state, module, widget): (&super::CanvasInput, u32, usize),
        layout: &crate::face::FaceLayout,
        (label_px, zoom, clip): (f32, f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let live = state.faces.value_bars((module, widget));
        let Some(live) = live.or_else(|| self.values?.value_bars_live(module, widget)) else {
            return;
        };
        for (text, at, side) in crate::face::value_bars::labels(layout, live) {
            let (align, colour) = match side {
                crate::face::taps::Side::End => (Align::Right, self.style.surfaces.text_dim),
                _ => (Align::Left, self.style.surfaces.text),
            };
            let room = layout.area.width * zoom;
            painter.text(&one_line(text, label_px, room, align, to_screen(at), colour, clip));
        }
    }
}
