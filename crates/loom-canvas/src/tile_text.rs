//! Where text goes on a tile: the title, port labels, and panel captions
//! (`docs/design/panels.md`, Level of detail).
//!
//! One list serves three uses: the text drawn close up, the faint bars that
//! stand in for it further out, and hover on port labels. Keeping them in
//! one place means a bar always sits exactly where its text would be.
//!
//! Positions are anchors, as the text painter reads them: centred text is
//! centred on its anchor, and right-aligned text ends at it.

use crate::controls::{
    control_box, fader_drawn, knob_drawn, letter_button, radio_centre, readout_box, symbol_value_centre,
};
use crate::scene::{GRID, HEADER, ModuleView, NameSide, PortRef, WidgetViewKind, fit_label, text_width};
use loom_style::{DARK, Style};
use loom_ui::paint::Align;
use loom_ui_core::{Point, Rect, Size};
use std::borrow::Cow;

/// Title size in world units: `CONTROL` at 100% zoom.
pub const TITLE_SIZE: f32 = DARK.canvas.text.title;
/// Port label and caption size in world units: `SMALL` at 100% zoom.
pub const LABEL_SIZE: f32 = DARK.canvas.text.label;
/// A readout's text size in world units: what a module says, not a part of
/// its panel to press.
pub const READOUT_SIZE: f32 = DARK.canvas.text.readout;
/// A header badge's size in world units: `SMALL` at 100% zoom.
pub const BADGE_SIZE: f32 = DARK.canvas.text.badge;
/// The header badge a module that runs as more than one voice shows.
pub const POLY: &str = "POLY";

/// What a piece of tile text is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextKind {
    /// The module title, in the header.
    Title,
    /// The header's POLY badge.
    Badge,
    /// A placeholder's text marker.
    Unknown,
    /// A port's label.
    Port(PortRef),
    /// The caption of a panel widget, by index.
    Caption(usize),
    /// Option `.1` of the radio group or segmented switch at widget index
    /// `.0`, or the name of lane `.1` of the step grid there.
    Option(usize, usize),
    /// The live text in the box of the widget at this index: a number, or a
    /// select list's choice. The content is only a stand-in for the bar drawn
    /// at the Reduced step, because the text lives in the panel values.
    Value(usize),
    /// The status line under the readout at this widget index. Its text
    /// lives in the panel values, as a box's does.
    Status(usize),
    /// The mark between the joined box at this widget index and the box
    /// to its right, such as "/" in "4 / 4" (panel-widgets.md, Joined
    /// boxes).
    Joiner(usize),
    /// A label of a designed panel, by index.
    Label(usize),
    /// The title of a designed panel's frame, by index.
    FrameTitle(usize),
}

/// One piece of text on a tile.
#[derive(Debug, Clone, PartialEq)]
pub struct TextItem<'a> {
    /// What it is.
    pub kind: TextKind,
    /// The text, already cut with "…" to fit where needed.
    pub content: Cow<'a, str>,
    /// World point the text is aligned to, at its vertical centre.
    pub anchor: Point,
    /// How the text sits on the anchor.
    pub align: Align,
    /// Font size in world units.
    pub size: f32,
    /// Room for the text in world units. Longer text is clipped.
    pub width: f32,
}

impl TextItem<'_> {
    /// The estimated box of the text, in world units.
    pub fn bounds(&self) -> Rect {
        let width = text_width(&self.content, self.size).min(self.width);
        let x = match self.align {
            Align::Left => self.anchor.x,
            Align::Center => self.anchor.x - width * 0.5,
            Align::Right => self.anchor.x - width,
        };
        let height = self.size * 1.2;
        Rect::new(Point::new(x, self.anchor.y - height * 0.5), Size::new(width, height))
    }

    /// The faint bar that stands in for the text when it is too small to
    /// draw: as wide as the text, and half as tall as its font size, about
    /// the height of its lower-case letters.
    pub fn bar(&self) -> Rect {
        let text = self.bounds();
        let height = self.size * 0.5;
        Rect::new(
            Point::new(text.x, self.anchor.y - height * 0.5),
            Size::new(text.width, height),
        )
    }
}

/// Where a tile's header icon goes, in world units: before the module
/// name, centred on the header, `icons.header` across at 100% zoom. `None`
/// for a tile with no icon (visual-system.md, Family icons).
pub fn header_icon(module: &ModuleView, style: &Style) -> Option<Rect> {
    module.icon?;
    let tile = module.bounds();
    let side = style.icons.header;
    Some(Rect::new(
        Point::new(tile.x + style.canvas.header_pad, tile.y + (HEADER - side) * 0.5),
        Size::new(side, side),
    ))
}

/// Calls `f` with every piece of text on a module's tile, in drawing order:
/// title, the header's badge, port labels, then panel text.
///
/// The header is the icon, the name, and POLY at the right (round G, G3).
/// When room is short, POLY goes first: it shows only while the whole name,
/// the gap, and the badge fit. Then the name is cut with "…".
pub fn for_each<'a>(module: &'a ModuleView, style: &Style, mut f: impl FnMut(TextItem<'a>)) {
    let tile = module.bounds();
    let pad = style.canvas.header_pad;
    // The name follows the header's icon, when the tile has one.
    let before = header_icon(module, style).map_or(0.0, |icon| icon.width + style.canvas.header_icon_gap);
    let room = module.width() - 2.0 * pad - before;
    let badge = text_width(POLY, BADGE_SIZE);
    let poly = module.is_poly() && text_width(&module.title, TITLE_SIZE) + pad + badge <= room;
    let width = if poly { room - pad - badge } else { room };
    f(TextItem {
        kind: TextKind::Title,
        content: fit_label(&module.title, width, TITLE_SIZE),
        anchor: Point::new(tile.x + pad + before, tile.y + HEADER * 0.5),
        align: Align::Left,
        size: TITLE_SIZE,
        width,
    });
    if poly {
        f(TextItem {
            kind: TextKind::Badge,
            content: Cow::Borrowed(POLY),
            anchor: Point::new(tile.x + module.width() - pad, tile.y + HEADER * 0.5),
            align: Align::Right,
            size: BADGE_SIZE,
            width: badge,
        });
    }

    if module.unknown {
        f(TextItem {
            kind: TextKind::Unknown,
            content: Cow::Borrowed("? Unknown module"),
            anchor: Point::new(
                tile.x + tile.width * 0.5,
                tile.y + HEADER + (tile.height - HEADER) * 0.5,
            ),
            align: Align::Center,
            size: LABEL_SIZE,
            width: tile.width * 0.5,
        });
    }

    // What the panel draws, so labels can grow only into empty space on
    // their line (panels.md, Labels and hover text; #455).
    let panel = panel_boxes(module, style);

    let ports = module
        .inputs
        .iter()
        .enumerate()
        .map(|(i, p)| (false, i, p))
        .chain(module.outputs.iter().enumerate().map(|(i, p)| (true, i, p)));
    let mut port_boxes = Vec::new();
    for (output, index, port) in ports {
        // A symbol stands in its place.
        if output && module.port_symbol(index).is_some() {
            continue;
        }
        // A label starts inside its row's focus ring, and runs inward to
        // the ring's inner edge, short of the tile's middle, where it is
        // cut (visual-system.md, Jacks). A clock mark moves it on.
        let start = module.label_start(output, index);
        let (x, y, align) = if output {
            let at = module.output_position(index);
            (at.x - start, at.y, Align::Right)
        } else {
            let at = module.input_position(index);
            (at.x + start, at.y, Align::Left)
        };
        let width = module.label_width(output, index);
        let item = TextItem {
            kind: TextKind::Port(PortRef {
                module: module.id,
                output,
                index,
            }),
            content: fit_label(&port.label, width, LABEL_SIZE),
            anchor: Point::new(x, y),
            align,
            size: LABEL_SIZE,
            width,
        };
        port_boxes.push(item.bounds());
        f(item);
    }

    for item in panel_text(module) {
        f(item);
    }

    let (inner_left, inner_right) = (tile.x + pad, tile.x + tile.width - pad);
    for (index, widget) in module.panel.widgets.iter().enumerate() {
        let Some(rect) = module.widget_bounds(index) else {
            continue;
        };
        let y = caption_y(&widget.kind, rect, style);
        // A switch on a face has its name to its left, on its line,
        // ending a small gap before the track.
        if let WidgetViewKind::Toggle {
            name: NameSide::OnFace, ..
        } = widget.kind
        {
            let end = crate::controls::toggle_track(rect, NameSide::OnFace, style).x - style.chrome.space.tight;
            let width = end - rect.x;
            f(TextItem {
                kind: TextKind::Caption(index),
                content: fit_label(&widget.label, width, LABEL_SIZE),
                anchor: Point::new(end, y),
                align: Align::Right,
                size: LABEL_SIZE,
                width,
            });
            continue;
        }
        // A symbol draws no caption. Its place, over the symbol, holds the
        // name at the focus, so it is the cell's width and centred.
        if matches!(widget.kind, WidgetViewKind::Number { symbol: Some(_), .. }) {
            let area = crate::controls::symbol_area(rect, style);
            f(TextItem {
                kind: TextKind::Caption(index),
                content: Cow::Borrowed(""),
                anchor: Point::new(area.center_x(), y),
                align: Align::Center,
                size: LABEL_SIZE,
                width: rect.width - 2.0 * style.canvas.controls.symbol_inset,
            });
            if let Some((anchor, align, width)) = value_text_place(&widget.kind, rect, style) {
                f(TextItem {
                    kind: TextKind::Value(index),
                    content: Cow::Borrowed(VALUE_STAND_IN),
                    anchor,
                    align,
                    size: LABEL_SIZE,
                    width,
                });
            }
            continue;
        }
        let line = line_box(tile.x, tile.width, y);
        // A joined box's caption spans it and the box to its right.
        let span = caption_span(module, index, widget, rect);
        let centre = span.center_x();
        let label = if unnamed(widget, rect) {
            ""
        } else {
            widget.label.as_str()
        };
        let natural = text_width(label, LABEL_SIZE);
        let own = natural.min(span.width) * 0.5;
        // How far the caption may reach on each side: past what other
        // widgets draw, halfway into a gap it shares with other text (less
        // half of `GAP`, so two captions never run together), and up to the
        // port labels and the port markers' inset.
        let (mut left, mut right) = (inner_left, inner_right);
        for o in panel
            .iter()
            .filter(|o| o.owner != index && overlaps_line(o.bounds, line))
        {
            let (b, text) = (o.bounds, o.text);
            let (near_left, near_right) = if text {
                (centre - own, centre + own)
            } else {
                (centre, centre)
            };
            if b.x + b.width <= near_left + 0.01 {
                left = left.max(if text {
                    (b.x + b.width + near_left + GAP) * 0.5
                } else {
                    b.x + b.width + GAP
                });
            } else if b.x >= near_right - 0.01 {
                right = right.min(if text {
                    (b.x + near_right - GAP) * 0.5
                } else {
                    b.x - GAP
                });
            } else {
                (left, right) = (left.max(centre - own), right.min(centre + own));
            }
        }
        for b in port_boxes.iter().filter(|b| overlaps_line(**b, line)) {
            if b.center_x() < centre {
                left = left.max(b.x + b.width + GAP);
            } else {
                right = right.min(b.x - GAP);
            }
        }
        // Centred when it fits. Otherwise moved the least it needs toward
        // the free side, as long as it stays over its widget. Otherwise cut.
        let half = (centre - left).min(right - centre);
        let (anchor, width) = if natural * 0.5 <= half + 0.01 {
            (centre, span.width.max(2.0 * half).max(natural))
        } else {
            let moved = if centre - left < right - centre {
                left + natural * 0.5
            } else {
                right - natural * 0.5
            };
            if natural <= right - left && (span.x..=span.x + span.width).contains(&moved) {
                (moved, natural)
            } else {
                (centre, span.width.max(2.0 * half))
            }
        };
        f(TextItem {
            kind: TextKind::Caption(index),
            content: fit_label(label, width, LABEL_SIZE),
            anchor: Point::new(anchor, y),
            align: Align::Center,
            size: LABEL_SIZE,
            width,
        });
        // The mark between joined boxes, in the gap, level with the boxes'
        // text (panel-widgets.md, Joined boxes).
        if let Some((mark, at)) = joiner_place(module, index, widget, rect, style) {
            f(TextItem {
                kind: TextKind::Joiner(index),
                content: Cow::Borrowed(mark),
                anchor: at,
                align: Align::Center,
                size: LABEL_SIZE,
                width: text_width(mark, LABEL_SIZE),
            });
        }
        if let Some((anchor, align, width)) = value_text_place(&widget.kind, rect, style) {
            f(TextItem {
                kind: TextKind::Value(index),
                content: Cow::Borrowed(VALUE_STAND_IN),
                anchor,
                align,
                size: match widget.kind {
                    WidgetViewKind::Readout { .. } => READOUT_SIZE,
                    _ => LABEL_SIZE,
                },
                width,
            });
        }
        if let WidgetViewKind::Readout { status: true, .. } = widget.kind {
            // The status line, centred in the row under the box.
            f(TextItem {
                kind: TextKind::Status(index),
                content: Cow::Borrowed(VALUE_STAND_IN),
                anchor: Point::new(rect.center_x(), rect.y + rect.height - GRID * 0.5),
                align: Align::Center,
                size: LABEL_SIZE,
                width: rect.width,
            });
        }
        if let WidgetViewKind::Segmented { options, .. } = &widget.kind {
            // Each name is centred in its segment, and cut to fit it.
            for (i, option) in options.iter().enumerate() {
                let segment = crate::controls::segment_rect(rect, i, options.len(), style);
                let width = segment.width - 4.0;
                f(TextItem {
                    kind: TextKind::Option(index, i),
                    content: fit_label(option, width, LABEL_SIZE),
                    anchor: segment.center(),
                    align: Align::Center,
                    size: LABEL_SIZE,
                    width,
                });
            }
        }
        if let WidgetViewKind::Grid(view) = &widget.kind {
            // Each lane's name, in the column left of its cells or in the
            // middle of its rings, cut with "…" to fit: the app gives the
            // whole name as hover text.
            let width = view.name_width();
            if width > 0.0 {
                for (block, lane) in (0..view.blocks()).flat_map(|b| (0..view.lanes.len()).map(move |l| (b, l))) {
                    let room = view.name_rect(rect.position(), lane, block);
                    let (align, x) = match view.layout {
                        crate::GridLayout::Rows | crate::GridLayout::Keys | crate::GridLayout::NoteRow => {
                            (Align::Left, room.x)
                        }
                        crate::GridLayout::Ring => (Align::Center, room.center_x()),
                    };
                    f(TextItem {
                        kind: TextKind::Option(index, lane),
                        content: view.lane_name(lane),
                        anchor: Point::new(x, room.center_y()),
                        align,
                        size: LABEL_SIZE,
                        width,
                    });
                }
            }
        }
        if let WidgetViewKind::Toggle {
            letter: Some(letter),
            name,
        } = widget.kind
        {
            f(TextItem {
                kind: TextKind::Option(index, 0),
                content: Cow::Borrowed(letter),
                anchor: letter_button(rect, name, style).center(),
                align: Align::Center,
                size: LABEL_SIZE,
                width: rect.width,
            });
        }
        if let WidgetViewKind::Radio { options } = &widget.kind {
            // Option text runs from just right of its button to the
            // widget's right edge. It is cut with "…" like a caption, never
            // wrapped (#394): a word split over two lines is hard to read,
            // and the second line runs into the next option.
            for (i, option) in options.iter().enumerate() {
                let centre = radio_centre(rect, i, style);
                let start = radio_text_start(centre, style);
                let option_width = rect.x + rect.width - start;
                f(TextItem {
                    kind: TextKind::Option(index, i),
                    content: fit_label(option, option_width, LABEL_SIZE),
                    anchor: Point::new(start, centre.y),
                    align: Align::Left,
                    size: LABEL_SIZE,
                    width: option_width,
                });
            }
        }
    }
}

impl TextItem<'_> {
    /// Fits the MIDI mapping or focused value that replaces this caption.
    /// A mapping shown in learn mode takes precedence over a value.
    pub fn caption_replacement<'text>(
        &self,
        module: &ModuleView,
        style: &Style,
        active: Option<(usize, &'text str)>,
        learn: Option<&'text crate::LearnView>,
    ) -> Option<Cow<'text, str>> {
        if let Some(label) = crate::input::learned_label(learn, module.id, self.kind) {
            return Some(fit_label(label, self.width, self.size));
        }
        let (index, value) = active?;
        if self.kind != TextKind::Caption(index) {
            return None;
        }
        let widget = &module.panel.widgets[index];
        if widget.value_replaces_caption() {
            return Some(self.fit_value(module, style, value));
        }
        // A symbol's name shows over it while it has the focus or is held,
        // so a touch, which has no hover, finds it too (panel-widgets.md,
        // Number, A symbol).
        if matches!(widget.kind, WidgetViewKind::Number { symbol: Some(_), .. }) {
            return Some(Cow::Owned(
                fit_label(widget.hover_title(), self.width, self.size).into_owned(),
            ));
        }
        None
    }

    /// Where the text that replaces this caption is aligned to: the caption's
    /// own place, moved in from the tile's side where the text would meet the
    /// tile's edge, also the thicker edge of a selected tile.
    pub fn replacement_anchor(&self, module: &ModuleView, style: &Style, text: &str) -> Point {
        let tile = module.bounds();
        let room = style.canvas.tile.edge * 2.0 + text_width(text, self.size) * 0.5;
        let (least, most) = (tile.x + room, tile.x + tile.width - room);
        if self.align != Align::Center || least > most {
            return self.anchor;
        }
        Point::new(self.anchor.x.clamp(least, most), self.anchor.y)
    }

    /// Fits a value to its caption's space, and at least to its control's own
    /// cell: a caption moved off its control's centre has only its own width.
    /// The final positions of other labels may differ from their panel cells,
    /// so use the drawn bounds.
    pub fn fit_value(&self, module: &ModuleView, style: &Style, text: &str) -> Cow<'static, str> {
        let caption = self.bounds();
        let cell = match self.kind {
            TextKind::Caption(index) => module.widget_bounds(index).map_or(0.0, |cell| cell.width),
            _ => 0.0,
        };
        let mut width = self.width.max(cell);
        for_each(module, style, |other| {
            if other.kind == self.kind {
                return;
            }
            let bounds = other.bounds();
            if caption.y < bounds.y + bounds.height && bounds.y < caption.y + caption.height {
                let gap = if bounds.center_x() < self.anchor.x {
                    self.anchor.x - bounds.x - bounds.width
                } else {
                    bounds.x - self.anchor.x
                };
                width = width.min((2.0 * (gap - 1.0)).max(caption.width));
            }
        });
        Cow::Owned(fit_label(&short_value(text, width, self.size), width, self.size).into_owned())
    }
}

/// What the bar for a [`TextKind::Value`] measures, at the Reduced step.
const VALUE_STAND_IN: &str = "00000";

/// Where a widget's live text goes, if it has any: the anchor, the alignment,
/// and the room.
fn value_text_place(kind: &WidgetViewKind, rect: Rect, style: &Style) -> Option<(Point, Align, f32)> {
    match kind {
        // Room before the text, and after it for the mark.
        WidgetViewKind::Select { .. } => {
            let box_rect = control_box(rect, kind.name_side(), style);
            Some((
                Point::new(
                    box_rect.x + style.canvas.controls.box_text[0],
                    box_rect.center_y() - style.canvas.controls.box_text_lift,
                ),
                Align::Left,
                box_rect.width - style.canvas.controls.box_text.iter().sum::<f32>(),
            ))
        }
        WidgetViewKind::Readout { status, .. } => {
            let box_rect = readout_box(rect, *status, style);
            let at = box_rect.center();
            Some((
                Point::new(at.x, at.y - style.canvas.controls.box_text_lift),
                Align::Center,
                box_rect.width - 4.0,
            ))
        }
        WidgetViewKind::Number { symbol: Some(_), .. } => {
            // Clear of the focus ring, which runs inside the cell.
            let controls = &style.canvas.controls;
            let side = controls.symbol_inset + controls.focus_box.gap + controls.body_edge;
            Some((symbol_value_centre(rect, style), Align::Center, rect.width - 2.0 * side))
        }
        WidgetViewKind::Number { .. } => {
            let controls = &style.canvas.controls;
            let box_rect = control_box(rect, kind.name_side(), style);
            // A box as narrow as a knob starts its text nearer its side.
            let before = if rect.width <= 3.0 * GRID {
                controls.box_text_narrow
            } else {
                controls.box_text[0]
            };
            Some((
                Point::new(box_rect.x + before, box_rect.center_y() - controls.box_text_lift),
                Align::Left,
                box_rect.width - before - 2.0 * controls.number_arrow_place[0] + controls.number_arrow[0] * 0.5,
            ))
        }
        WidgetViewKind::Meter { clips: true, .. } => {
            Some((crate::controls::meter_hold_centre(rect), Align::Center, rect.width))
        }
        _ => None,
    }
}

/// The owner of a panel's own text, which no widget has.
const NO_WIDGET: usize = usize::MAX;

/// Something a panel draws, as text beside it sees it.
struct PanelBox {
    /// The widget it belongs to, by index, or [`NO_WIDGET`].
    owner: usize,
    /// Its box in world units.
    bounds: Rect,
    /// True for text: a caption or a radio option, at the width it has
    /// before any label grows. Other text shares the gap between them;
    /// drawn parts keep [`GAP`] clear.
    text: bool,
}

/// The text a designed panel places itself: its labels, and the titles of
/// its frames, each cut to its room. A title sits in its frame's top row.
fn panel_text(module: &ModuleView) -> impl Iterator<Item = TextItem<'_>> {
    let line = |kind, text, row: Rect, inset: f32| {
        let width = row.width - 2.0 * inset;
        TextItem {
            kind,
            content: fit_label(text, width, LABEL_SIZE),
            anchor: Point::new(row.x + inset, row.y + GRID * 0.5),
            align: Align::Left,
            size: LABEL_SIZE,
            width,
        }
    };
    let labels = module.panel.labels.iter().enumerate().filter_map(move |(i, label)| {
        let room = module.label_bounds(i)?;
        // Inset as a frame title is, so a label at the panel's edge never
        // touches the tile's border.
        Some(line(TextKind::Label(i), label.text.as_str(), room, GAP))
    });
    let titles = module.panel.frames.iter().enumerate().filter_map(move |(i, frame)| {
        let room = module.frame_bounds(i).filter(|_| !frame.title.is_empty())?;
        Some(line(TextKind::FrameTitle(i), frame.title.as_str(), room, GAP))
    });
    labels.chain(titles)
}

/// What every widget on a module's panel draws: its control or display,
/// its caption, and its radio options. Then the panel's own text.
fn panel_boxes(module: &ModuleView, style: &Style) -> Vec<PanelBox> {
    let mut boxes: Vec<PanelBox> = panel_text(module)
        .map(|item| PanelBox {
            owner: NO_WIDGET,
            bounds: item.bounds(),
            text: true,
        })
        .collect();
    for (owner, widget) in module.panel.widgets.iter().enumerate() {
        let Some(rect) = module.widget_bounds(owner) else {
            continue;
        };
        let drawn = match &widget.kind {
            // A dial is round, so beside the names above and below it there
            // is room: only its middle half keeps text away.
            WidgetViewKind::Knob { .. } => {
                let dial = knob_drawn(rect, style);
                Rect::new(
                    Point::new(dial.x, dial.y + dial.height * 0.25),
                    Size::new(dial.width, dial.height * 0.5),
                )
            }
            WidgetViewKind::Fader { vertical, .. } => fader_drawn(rect, *vertical, style),
            WidgetViewKind::XyPad { .. } => fader_drawn(rect, true, style),
            WidgetViewKind::Range { vertical, .. } => fader_drawn(rect, *vertical, style),
            // The box, in the row below the caption.
            WidgetViewKind::Number { symbol: Some(_), .. } => rect,
            WidgetViewKind::Select { .. } | WidgetViewKind::Number { .. } => {
                control_box(rect, widget.kind.name_side(), style)
            }
            WidgetViewKind::Readout { status, .. } => readout_box(rect, *status, style),
            // The buttons, in a column below the caption row.
            WidgetViewKind::Radio { .. } => {
                let right = radio_text_start(radio_centre(rect, 0, style), style);
                Rect::new(
                    Point::new(rect.x, rect.y + GRID),
                    Size::new(right - rect.x, rect.height - GRID),
                )
            }
            // The segments, in the row below the caption.
            WidgetViewKind::Segmented { .. } => Rect::new(
                Point::new(rect.x, rect.y + GRID),
                Size::new(rect.width, rect.height - GRID),
            ),
            _ => rect,
        };
        boxes.push(PanelBox {
            owner,
            bounds: drawn,
            text: false,
        });
        let span = caption_span(module, owner, widget, rect);
        let caption = if unnamed(widget, rect) {
            0.0
        } else {
            text_width(&widget.label, LABEL_SIZE).min(span.width)
        };
        boxes.push(PanelBox {
            owner,
            bounds: line_box(
                span.center_x() - caption * 0.5,
                caption,
                caption_y(&widget.kind, rect, style),
            ),
            text: true,
        });
        if let WidgetViewKind::Radio { options } = &widget.kind {
            for (i, option) in options.iter().enumerate() {
                let start = radio_text_start(radio_centre(rect, i, style), style);
                let width = text_width(option, LABEL_SIZE).min(rect.x + rect.width - start);
                boxes.push(PanelBox {
                    owner,
                    bounds: line_box(start, width, centre_y(rect, i, style)),
                    text: true,
                });
            }
        }
    }
    boxes
}

/// Space kept between a label that grew and what is beside it.
pub(crate) const GAP: f32 = DARK.chrome.space.small;

/// Where a radio option's text starts: past its dot and a little room.
fn radio_text_start(centre: Point, style: &Style) -> f32 {
    centre.x + style.canvas.controls.radio_dot + style.chrome.space.tight
}

/// The middle of radio option `i`'s row.
fn centre_y(rect: Rect, i: usize, style: &Style) -> f32 {
    radio_centre(rect, i, style).y
}

/// True for a widget that draws no name: a shape, whose picture fills its
/// cell, and a box in a cell that holds the box alone.
fn unnamed(widget: &crate::WidgetView, rect: Rect) -> bool {
    match widget.kind {
        WidgetViewKind::Shape { .. } | WidgetViewKind::Curve(_) | WidgetViewKind::XyPad { .. } => true,
        // Its own text says what it is, and its status line what it lacks.
        WidgetViewKind::Readout { status: true, .. } => true,
        WidgetViewKind::Number { .. } | WidgetViewKind::Select { .. } | WidgetViewKind::Readout { .. } => {
            rect.height < 2.5 * GRID
        }
        _ => false,
    }
}

/// The room a widget's caption is centred over: its own rect, or for a
/// joined box, its rect and the box to its right together
/// (panel-widgets.md, Joined boxes).
fn caption_span(module: &ModuleView, index: usize, widget: &crate::WidgetView, rect: Rect) -> Rect {
    match (&widget.joined, module.widget_bounds(index + 1)) {
        (Some(_), Some(next)) => Rect::new(rect.position(), Size::new(next.x + next.width - rect.x, rect.height)),
        _ => rect,
    }
}

/// A joined box's mark and where it stands: centred in the gap between
/// the two boxes, level with the middle of their boxes.
fn joiner_place<'a>(
    module: &ModuleView,
    index: usize,
    widget: &'a crate::WidgetView,
    rect: Rect,
    style: &Style,
) -> Option<(&'a str, Point)> {
    let mark = widget.joined.as_deref()?;
    let next = module.widget_bounds(index + 1)?;
    let left = control_box(rect, widget.kind.name_side(), style);
    let right = control_box(next, widget.kind.name_side(), style);
    let x = (left.x + left.width + right.x) * 0.5;
    Some((mark, Point::new(x, left.center_y())))
}

/// Where a widget's caption sits, as the vertical centre of its text.
fn caption_y(kind: &WidgetViewKind, rect: Rect, style: &Style) -> f32 {
    match kind {
        // On one line with the switch, at its left.
        _ if kind.name_side() == NameSide::OnFace => {
            rect.y + style.chrome.space.row + style.canvas.controls.button_height / 2.0
        }
        WidgetViewKind::Knob { .. } => rect.y + style.canvas.knob.caption,
        // A symbol has no caption: its name, at the focus, stands where it is.
        WidgetViewKind::Number { symbol: Some(_), .. } => crate::controls::symbol_area(rect, style).center_y(),
        // Below it, level with the names of the knobs in its row.
        WidgetViewKind::Toggle { .. }
        | WidgetViewKind::Light { .. }
        | WidgetViewKind::Number { .. }
        | WidgetViewKind::Select { .. }
            if kind.name_side() == NameSide::Below =>
        {
            rect.y + style.canvas.knob.caption
        }
        WidgetViewKind::Fader { vertical: true, .. } | WidgetViewKind::Range { vertical: true, .. } => {
            rect.y + rect.height - GRID * 0.5
        }
        WidgetViewKind::Fader { vertical: false, .. } | WidgetViewKind::Range { vertical: false, .. } => {
            rect.y + GRID * 0.5
        }
        WidgetViewKind::Meter { .. }
        | WidgetViewKind::Scope { .. }
        | WidgetViewKind::LevelHistory
        | WidgetViewKind::Spectrum
        | WidgetViewKind::XyScope { .. }
        | WidgetViewKind::XyPad { .. } => rect.y + rect.height - GRID * 0.5,
        WidgetViewKind::Shape { .. } => rect.y + rect.height - GRID * 0.5,
        // A ring has no caption of its own: the row beside it names it.
        WidgetViewKind::Ring { .. } => rect.y + rect.height - GRID * 0.5,
        // On the face of the button.
        WidgetViewKind::Button => crate::controls::button_body(rect, style).center_y(),
        WidgetViewKind::Radio { .. } => rect.y + GRID * 0.5,
        WidgetViewKind::Segmented { .. } => rect.y + GRID * 0.5,
        WidgetViewKind::Toggle { .. }
        | WidgetViewKind::Light { .. }
        | WidgetViewKind::Number { .. }
        | WidgetViewKind::Readout { .. }
        | WidgetViewKind::Select { .. } => rect.y + GRID * 0.5 - style.canvas.controls.box_caption_lift,
        // A step grid of one lane has its lane's name as its caption, in its
        // last row; one of more lanes names them in a column and has none.
        WidgetViewKind::Grid(_) | WidgetViewKind::Curve(_) => rect.y + rect.height - GRID * 0.5,
        // A note's text is its caption, in its one row. A face has no
        // caption: its words are its own (module-faces.md).
        WidgetViewKind::Note { .. } | WidgetViewKind::Face(_) => rect.center_y(),
        // No caption: the name on the C key says where the keys are
        // (panel-widgets.md, Keys).
        WidgetViewKind::Keys => rect.y + rect.height - GRID * 0.5,
    }
}

/// The box of one line of label text from `x`, `width` wide, centred on
/// `y`. As tall as [`TextItem::bounds`] makes it.
fn line_box(x: f32, width: f32, y: f32) -> Rect {
    let height = LABEL_SIZE * 1.2;
    Rect::new(Point::new(x, y - height * 0.5), Size::new(width, height))
}

/// True when `b` reaches more than [`TOUCH`] into the line of text
/// `line`. The line's box is 1.2 times the font size, taller than its
/// letters, so a shape that only touches its edge does not meet the text.
fn overlaps_line(b: Rect, line: Rect) -> bool {
    b.y < line.y + line.height - TOUCH && b.y + b.height > line.y + TOUCH
}

/// How far a shape may reach into a line of text's box without meeting its
/// letters, in world units.
const TOUCH: f32 = 1.0;

/// The port whose label is under a world point. Text is drawn above every
/// tile, so a label can show over a tile that overlaps its own. Every tile
/// under the point is searched, topmost first.
pub fn port_label_at(scene: &crate::scene::Scene, style: &Style, point: Point) -> Option<PortRef> {
    scene
        .modules()
        .iter()
        .rev()
        .filter(|module| module.bounds().contains(point))
        .find_map(|module| {
            let mut found = None;
            for_each(module, style, |item| {
                if let TextKind::Port(port) = item.kind
                    && item.bounds().contains(point)
                {
                    found = Some(port);
                }
            });
            found
        })
}

/// `text` with the space between its number and its unit symbol taken
/// out, "300ms", as a value under a symbol shows it so a row of them reads
/// the same. Only a unit symbol closes up: a word such as "2 bars" keeps
/// its space, since "2bars" reads as one word.
pub fn closed_unit(text: &str) -> Cow<'_, str> {
    const SYMBOLS: [&str; 7] = ["ms", "s", "Hz", "kHz", "dB", "%", "st"];
    match text.split_once(' ') {
        Some((number, unit)) if number.ends_with(|c: char| c.is_ascii_digit()) && SYMBOLS.contains(&unit) => {
            format!("{number}{unit}").into()
        }
        _ => text.into(),
    }
}

/// `number` with as many of its decimals as fit with `unit` after it:
/// "10.3" in ms as "10ms". `None` when not even the whole number fits.
fn rounded_to(number: &str, unit: &str, fits: impl Fn(&str) -> bool) -> Option<String> {
    let value: f32 = number.parse().ok()?;
    let decimals = number.split_once('.').map_or(0, |(_, after)| after.len());
    (0..decimals)
        .rev()
        .map(|decimals| format!("{value:.decimals$}{unit}"))
        .find(|text| fits(text))
}

/// `text` as short as it must be for `width`: first its unit moves up to the
/// number ("300ms"), then a frequency in kHz keeps only its "k" ("1.0k", as
/// a player may type it), a time in ms gives up decimals ("10ms"), and any
/// other unit goes. A number a player can read
/// beats a unit cut to "…", and a "k" is never lost, since 1.0 would then
/// read as 1 Hz. The accessible value keeps the unit whole.
pub fn short_value(text: &str, width: f32, size: f32) -> Cow<'_, str> {
    let fits = |text: &str| text_width(text, size) <= width;
    if fits(text) {
        return text.into();
    }
    match text.split_once(' ') {
        Some((number, unit)) if number.ends_with(|c: char| c.is_ascii_digit()) && !unit.contains(' ') => {
            let closed = format!("{number}{unit}");
            if fits(&closed) {
                closed.into()
            } else if unit == "kHz" {
                format!("{number}k").into()
            } else if unit == "ms"
                && let Some(rounded) = rounded_to(number, unit, fits)
            {
                rounded.into()
            } else {
                number.into()
            }
        }
        // "Dark 100" reads as well as "Dark 100%".
        _ => text.strip_suffix('%').unwrap_or(text).into(),
    }
}

#[cfg(test)]
mod tests;
