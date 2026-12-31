//! Where a control's focus ring and its armed mark may stand.

use super::*;
use kudelma_canvas::{TextKind, WidgetViewKind as K};
use kudelma_ui_core::Rect;

/// The width of the widest text a number box shows, over 200 steps of its
/// parameter's range, its ends included.
fn widest_number(d: &kudelma_core::ModuleDescriptor, widget: usize, values: &[f32], size: f32) -> f32 {
    let param = d
        .control_param(&d.panel.widgets[widget], values)
        .expect("a number's parameter");
    let spec = d.spec_at(param, values).expect("a number's spec");
    (0..=200u8)
        .map(|step| spec.clamp(spec.denormalize(f32::from(step) / 200.0)))
        .map(|value| kudelma_canvas::text_width(&crate::param::format(&spec, value), size))
        .fold(0.0, f32::max)
}

/// A control's own words on a tile, or its value, and the room their letters take.
struct Letters {
    /// The control.
    of: usize,
    /// The text of a list's or a number's box, not a caption.
    is_value: bool,
    /// The text.
    text: String,
    /// The room its letters take.
    room: Rect,
}

/// The letters of every value and caption of a tile. A list's choice can be any of its
/// names, and a number any value of its parameter, cut to the room it has.
fn letters_of(d: &'static ModuleDescriptor, values: &[f32], tile: &ModuleView) -> Vec<Letters> {
    let mut letters = Vec::new();
    kudelma_canvas::for_each_tile_text(tile, &kudelma_style::DARK, |item| {
        let (of, is_value) = match item.kind {
            TextKind::Value(of) => (of, true),
            TextKind::Caption(of) => (of, false),
            _ => return,
        };
        let kind = &tile.panel.widgets[of].kind;
        let width = match kind {
            K::Select { .. } if is_value => item.width,
            K::Number { .. } if is_value => widest_number(d, of, values, item.size).min(item.width),
            _ => item.bounds().width,
        };
        let x = match item.align {
            kudelma_ui::paint::Align::Left => item.anchor.x,
            kudelma_ui::paint::Align::Center => item.anchor.x - width * 0.5,
            kudelma_ui::paint::Align::Right => item.anchor.x - width,
        };
        let top = item.anchor.y - LETTERS.0 * item.size;
        // A list's value can be any of its names. A number's text is digits and its
        // unit, and a caption is the one it shows, so both are read for a letter that
        // hangs below the line.
        let low =
            (is_value && !matches!(kind, K::Number { .. })) || item.content.contains(['g', 'j', 'p', 'q', 'y', 'Q']);
        let height = (LETTERS.0 + if low { LETTERS.1 } else { LETTERS.2 }) * item.size;
        letters.push(Letters {
            of,
            is_value,
            text: item.content.to_string(),
            room: Rect::new(Point::new(x, top), kudelma_ui_core::Size::new(width, height)),
        });
    });
    letters
}

/// Checks that the text in each list's or number's box stays inside the box's edge, and
/// a value under a symbol clear of the ring stroke's inner edge. Gives how many it read.
fn check_boxed_values(d: &ModuleDescriptor, tile: &ModuleView, letters: &[Letters]) -> usize {
    let style = &kudelma_style::DARK;
    let controls = &style.canvas.controls;
    let mut read = 0;
    for Letters { of, text, room, .. } in letters.iter().filter(|letters| letters.is_value) {
        let kind = &tile.panel.widgets[*of].kind;
        if !matches!(kind, K::Select { .. } | K::Number { .. }) {
            continue;
        }
        let (ring, _) = kudelma_canvas::focus_ring(kind, tile.widget_bounds(*of).unwrap(), style);
        // A five-digit number in a cell as wide as a knob, such as EQ's 10000, may
        // stand a pixel into the gap.
        let mut inside = ring.expand(1.0 - (controls.focus_box.gap + controls.body_edge));
        // A value under a symbol may run into the gap, but stays a little clear of the
        // stroke's inner edge (designer, 2026-12-21).
        if matches!(kind, K::Number { symbol: Some(_), .. }) {
            let side = style.chrome.focus.width + controls.symbol_clear;
            inside.x = ring.x + side;
            inside.width = ring.width - 2.0 * side;
        }
        read += 1;
        assert!(
            room.x >= inside.x
                && room.y >= inside.y
                && room.x + room.width <= inside.x + inside.width
                && room.y + room.height <= inside.y + inside.height,
            "{}: `{text}` {room:?} reaches the edge of its box, which leaves {inside:?}",
            d.id
        );
    }
    read
}

/// Checks that the focus ring of `widget` in `cell`, and the armed mark inside it, cover
/// none of `letters` at zoom `zoom`.
fn check_ring(d: &ModuleDescriptor, widget: &WidgetView, cell: Rect, letters: &[Letters], zoom: f32) {
    let style = &kudelma_style::DARK;
    let (ring, radius) = kudelma_canvas::focus_ring(&widget.kind, cell, style);
    let width = style.chrome.focus.width / zoom;
    let armed = style.canvas.learn_armed_width / zoom;
    let mark = kudelma_canvas::armed_in_focus(&widget.kind, cell, style, 1.0 / zoom);
    for Letters { text, room, .. } in letters {
        assert!(
            !band_meets(ring, radius, width, *room),
            "{} at {zoom}x: the ring of `{}` {ring:?} covers `{text}` {room:?}",
            d.id,
            widget.label
        );
        let covers = match mark {
            kudelma_canvas::ArmedInFocus::Ring(ring, radius) => band_meets(ring, radius, armed, *room),
            kudelma_canvas::ArmedInFocus::Ends(bars) => bars.iter().any(|bar| bar.intersects(*room)),
        };
        assert!(
            !covers,
            "{} at {zoom}x: the armed mark of `{}` {mark:?} covers `{text}` {room:?}",
            d.id, widget.label
        );
    }
}

/// The keyboard focus ring of a list, a number, or a knob covers no letter
/// of the control's own words, and none of a list or a number near it, on
/// every built-in panel, at one voice and at eight, at 100% and at 200%
/// (panels.md, Acceptance criteria: panel layout). So does the armed mark
/// inside it in MIDI learn. The ring may cover a
/// box's outline. It covers no letter of another control's caption. The text
/// in a list's or a number's box
/// stays inside the box's edge; a value under a symbol stays clear of the
/// ring stroke's inner edge.
#[test]
fn no_focus_ring_covers_a_letter() {
    let mut rings = 0;
    let mut boxed_values = 0;
    for (d, values, tile) in tiles(built_in(), default_and_eight_voices) {
        let letters = letters_of(d, &values, &tile);
        boxed_values += check_boxed_values(d, &tile, &letters);
        for (index, widget) in tile.panel.widgets.iter().enumerate() {
            if widget.hidden || !matches!(widget.kind, K::Select { .. } | K::Number { .. } | K::Knob { .. }) {
                continue;
            }
            let Some(cell) = tile.widget_bounds(index) else {
                continue;
            };
            rings += 1;
            for zoom in [1.0, 2.0] {
                check_ring(d, widget, cell, &letters, zoom);
            }
        }
    }
    assert!(rings > 100, "{rings} rings");
    assert!(boxed_values > 40, "{boxed_values} values in boxes");
}

/// A control on a face's title band keeps its focus ring inside the face,
/// above the top of a handle at full level, so the ring never covers the
/// plot, and clear of every other control on the band (module-faces.md, The
/// contour form).
#[test]
fn a_band_controls_ring_clears_the_plot_and_its_neighbours() {
    let style = &kudelma_style::DARK;
    let overlap = |a: kudelma_ui_core::Rect, b: kudelma_ui_core::Rect| {
        a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
    };
    let mut checked = 0;
    for (d, _, tile) in tiles(built_in(), default_and_eight_voices) {
        let widgets = &tile.panel.widgets;
        let band: Vec<(usize, kudelma_ui_core::Rect)> = widgets
            .iter()
            .enumerate()
            .filter(|(_, w)| !w.hidden && w.kind.name_side() == kudelma_canvas::NameSide::OnFace)
            .filter_map(|(i, _)| tile.widget_bounds(i).map(|cell| (i, cell)))
            .collect();
        for &(index, cell) in &band {
            let (ring, _) = kudelma_canvas::focus_ring(&widgets[index].kind, cell, style);
            let name = &widgets[index].label;
            let (face, layout) = widgets
                .iter()
                .enumerate()
                .find_map(|(i, w)| match &w.kind {
                    K::Face(view) => tile
                        .widget_bounds(i)
                        .filter(|f| f.x <= cell.x && f.y <= cell.y && f.x + f.width >= cell.x + cell.width)
                        .map(|f| (f, kudelma_canvas::FaceLayout::new(f, view))),
                    _ => None,
                })
                .expect("a band control stands on a face");
            assert!(
                ring.x >= face.x
                    && ring.y >= face.y
                    && ring.x + ring.width <= face.x + face.width
                    && ring.y + ring.height <= face.y + face.height,
                "{} {name}: {ring:?} in the face {face:?}",
                d.id
            );
            let full = layout.at(0.0, 1.0).y - style.faces.handle.part * 0.5;
            assert!(
                ring.y + ring.height <= full,
                "{} {name}: {ring:?} reaches a line at full level at {full}",
                d.id,
            );
            for &(other, other_cell) in band.iter().filter(|(i, _)| *i != index) {
                let (other_ring, _) = kudelma_canvas::focus_ring(&widgets[other].kind, other_cell, style);
                assert!(
                    !overlap(ring, other_ring),
                    "{} {name}: {ring:?} meets {}'s {other_ring:?}",
                    d.id,
                    widgets[other].label
                );
            }
            checked += 1;
        }
    }
    assert!(checked >= 2, "the Envelope's mode and Loop: {checked}");
}

/// The ring of a list and of a number stays inside its own cell, so it
/// covers no neighbour and not the edge of a selected tile, whose white edge
/// is 2 px inside the tile (ui-layer.md, section 6, rule 15). A control on
/// a face's title band keeps its ring inside the face (module-faces.md, The
/// contour form).
#[test]
fn a_box_ring_stays_in_its_cell_and_off_the_tiles_edge() {
    let style = &kudelma_style::DARK;
    for (d, _, tile) in tiles(built_in(), default_and_eight_voices) {
        for (index, widget) in tile.panel.widgets.iter().enumerate() {
            if widget.hidden || !matches!(widget.kind, K::Select { .. } | K::Number { .. }) {
                continue;
            }
            let Some(cell) = tile.widget_bounds(index) else {
                continue;
            };
            let (ring, _) = kudelma_canvas::focus_ring(&widget.kind, cell, style);
            let inside = |outer: kudelma_ui_core::Rect| {
                ring.x >= outer.x
                    && ring.y >= outer.y
                    && ring.x + ring.width <= outer.x + outer.width
                    && ring.y + ring.height <= outer.y + outer.height
            };
            // A control on a face's title band stands in the face's well,
            // inset from its edges, so its ring keeps inside the face: it
            // may reach into the band's clearance below the band's cell.
            let within = if widget.kind.name_side() == kudelma_canvas::NameSide::OnFace {
                tile.panel
                    .widgets
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| matches!(w.kind, K::Face(_)))
                    .filter_map(|(i, _)| tile.widget_bounds(i))
                    .find(|face| face.x <= cell.x && face.y <= cell.y && face.x + face.width >= cell.x + cell.width)
                    .expect("a band control stands on a face")
            } else if let kudelma_canvas::NameSide::InPortRow(row) = widget.kind.name_side() {
                // In a port row with no output, so its ring may reach
                // into the room of the jack that is not there.
                tile.port_row(true, row)
            } else {
                cell
            };
            assert!(inside(within), "{} {}: {ring:?} in {within:?}", d.id, widget.label);
            assert!(
                inside(tile.bounds().expand(-2.0)),
                "{} {}: {ring:?} off the tile's edge",
                d.id,
                widget.label
            );
        }
    }
}
