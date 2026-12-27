//! Lit cables and assignments' lines lie behind the tiles, in pixels
//! (`docs/design/visual-system.md`, rule 11 of Signal colours and shapes, and
//! `docs/design/modulation.md`, Lines).

use crate::ui_test::Ui;
use kudelma_style::DARK;
use kudelma_ui_core::{Point, Rect, Size};

/// The Multi-Lane Sequencer of `polymeter.ron`.
const SOURCE: u32 = 2;

/// A capture's width in pixels and its RGBA bytes.
type Image = (u32, Vec<u8>);

/// The window as drawn now, or `None` with no GPU adapter, unless one is
/// required.
fn capture(ui: &mut Ui) -> Option<Image> {
    if !ui.draws_the_canvas() {
        let required = std::env::var("KUDELMA_REQUIRE_GPU").is_ok_and(|value| value == "1");
        assert!(!required, "KUDELMA_REQUIRE_GPU=1, but no GPU adapter was found");
        return None;
    }
    ui.capture_window().map(|((width, _), rgba)| (width, rgba))
}

/// How many pixels in `area` of the window differ between `a` and `b`.
fn changed(a: &Image, b: &Image, area: Rect) -> usize {
    let mut count = 0;
    for y in area.y.ceil() as u32..(area.y + area.height).floor() as u32 {
        for x in area.x.ceil() as u32..(area.x + area.width).floor() as u32 {
            let at = ((y * a.0 + x) * 4) as usize;
            count += usize::from(a.1[at..at + 4] != b.1[at..at + 4]);
        }
    }
    count
}

/// Where `area` of the canvas, in world units, is in the window.
fn in_window(ui: &mut Ui, area: Rect) -> Rect {
    let canvas = ui.canvas();
    let corner = canvas.camera.to_screen(area.position());
    let zoom = canvas.camera.zoom;
    Rect::new(
        Point::new(canvas.bounds.x + corner.x, canvas.bounds.y + corner.y),
        Size::new(area.width * zoom, area.height * zoom),
    )
}

/// The tile of `module`, in world units.
fn tile(ui: &Ui, module: u32) -> Rect {
    ui.app().session.scene.module(module).expect("the tile").bounds()
}

/// Clear of the jacks on a tile's edges, which lie over the cables.
const EDGE: f32 = 14.0;

/// Selects the sequencer, from the default zoom to the farthest step, and
/// checks that a line it lights passes behind the tile `between`: no pixel
/// inside the tile changes, and pixels in the gap from it to the tile
/// `after` do. Then gives each pair of captures to `more`, with the harness.
fn passes_behind(between: u32, after: u32, more: impl Fn(&mut Ui, &Image, &Image, f32)) {
    for zoom in [0.82, 0.5, 0.3, 0.2] {
        let mut ui = Ui::open("polymeter.ron");
        ui.resize(1600.0, 1000.0);
        ui.centre_on(between);
        ui.zoom_canvas(zoom);
        ui.centre_on(between);
        let Some(rest) = capture(&mut ui) else { return };
        ui.app_mut().session.selection.insert(SOURCE);
        ui.redraw();
        let lit = capture(&mut ui).expect("the same GPU");

        let (middle, next) = (tile(&ui, between), tile(&ui, after));
        let inside = in_window(&mut ui, middle.expand(-EDGE));
        assert_eq!(changed(&rest, &lit, inside), 0, "on tile {between} at {zoom}");

        let right = middle.x + middle.width;
        let gap = Rect::new(
            Point::new(right + EDGE, middle.y),
            Size::new(next.x - right - 2.0 * EDGE, middle.height),
        );
        let gap = in_window(&mut ui, gap);
        assert!(changed(&rest, &lit, gap) > 0, "beside tile {between} at {zoom}");
        more(&mut ui, &rest, &lit, zoom);
    }
}

/// A lit cable lies behind the tiles it passes: the sequencer's second gate
/// runs behind an envelope on its way to an amplifier.
#[test]
fn a_lit_cable_lies_behind_the_tile_it_passes() {
    passes_behind(3, 6, |_, _, _, _| {});
}

/// An assignment's line lies behind the tiles it passes and over the one it
/// moves: the sequencer's third value runs behind an oscillator, and reaches
/// the filter's Cutoff over the filter's tile. It stops at the knob's edge,
/// so the knob's cap stays as it was.
#[test]
fn an_assignments_line_shows_on_its_target_up_to_the_knob() {
    const FILTER: u32 = 8;
    // The knob's cap, well inside its ring.
    const CAP: f32 = 8.0;
    passes_behind(7, FILTER, |ui, rest, lit, zoom| {
        let scene = &ui.app().session.scene;
        let line = scene.modulations().iter().find(|m| m.to == FILTER).expect("Cutoff's");
        let filter = scene.module(FILTER).expect("the filter");
        let knob = filter.widget_bounds(line.widget.expect("a knob")).expect("its place");
        let end = scene.modulation_end(line, None, &DARK).expect("the line's end");
        let edge = filter.bounds().x;
        // Between the tile's own edge and the knob's middle, at its height.
        let beside = Rect::new(
            Point::new(edge + 2.0, knob.y),
            Size::new(end.x - edge - 2.0, knob.height),
        );
        let cap = Rect::new(end, Size::ZERO).expand(CAP);
        let beside = in_window(ui, beside);
        assert!(changed(rest, lit, beside) > 0, "beside the knob at {zoom}");
        // The far steps draw no knobs.
        if zoom > 0.5 {
            let cap = in_window(ui, cap);
            assert_eq!(changed(rest, lit, cap), 0, "on the knob at {zoom}");
        }
    });
}
