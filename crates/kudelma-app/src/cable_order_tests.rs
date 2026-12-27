//! Lit cables and assignments' lines lie behind the tiles, in pixels
//! (`docs/design/visual-system.md`, rule 11 of Signal colours and shapes, and
//! `docs/design/modulation.md`, Lines).

use crate::ui_test::Ui;
use kudelma_modules::{note, osc};
use kudelma_style::DARK;
use kudelma_ui_core::{Key, Modifiers, Point, Rect, Size};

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
    // With an adapter, a capture that fails is a fault and never a skip.
    let ((width, _), rgba) = ui.capture_window().expect("the GPU gives the picture back");
    Some((width, rgba))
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

/// Three tiles in a row with no cables: a Chord Sequencer, an oscillator,
/// and an Arpeggiator that takes the sequencer's notes.
fn row() -> String {
    let tiles = [
        (&note::CHORD_SEQUENCER, 0.0),
        (&osc::OSCILLATOR, 1200.0),
        (&note::ARPEGGIATOR, 1700.0),
    ];
    let mut modules = String::new();
    for (index, (module, x)) in tiles.iter().enumerate() {
        let (id, kind) = (index + 1, module.kind());
        modules += &format!("PatchModule(id: {id}, kind: \"{kind}\", position: Some(({x:?}, 0.0))),");
    }
    format!("Patch(version: 1, modules: [{modules}], cables: [])")
}

/// How many pixels inside the middle tile of [`row`] a gesture changes, or
/// `None` with no GPU. `before` runs ahead of the first capture.
fn drawn_over_the_middle(before: impl Fn(&mut Ui), gesture: impl Fn(&mut Ui)) -> Option<usize> {
    let mut ui = Ui::with_app(crate::tests::app_with_text(&row()));
    ui.resize(1600.0, 1000.0);
    ui.zoom_canvas(0.6);
    ui.centre_on(2);
    before(&mut ui);
    ui.redraw();
    let rest = capture(&mut ui)?;
    gesture(&mut ui);
    ui.redraw();
    let held = capture(&mut ui).expect("the same GPU");
    let middle = tile(&ui, 2).expand(-EDGE);
    let middle = in_window(&mut ui, middle);
    Some(changed(&rest, &held, middle))
}

/// How many pixels inside the middle tile change while a cable dragged from
/// the port at `from` moves over it. Both captures hold the cable, over the
/// empty canvas between tiles `left` and `right`, so the marks a drag puts on
/// the ports are the same in both and only the cable moves.
fn drawn_by_a_drag(from: impl Fn(&mut Ui) -> Point, left: u32, right: u32) -> Option<usize> {
    let between = |ui: &mut Ui, down: f32| {
        let (left, right) = (tile(ui, left), tile(ui, right));
        let world = Point::new((left.x + left.width + right.x) * 0.5, right.y + down);
        let at = ui.canvas().to_window(world);
        ui.move_to(at);
    };
    drawn_over_the_middle(
        |ui| {
            let from = from(ui);
            ui.move_to(from);
            ui.press();
            between(ui, 40.0);
        },
        |ui| between(ui, 120.0),
    )
}

/// A cable dragged from an output lies in front of the tile it crosses. The
/// window draws it, over the canvas and the panels.
#[test]
fn a_cable_dragged_from_an_output_lies_in_front() {
    let drawn = drawn_by_a_drag(|ui| ui.output(1, "pitch"), 2, 3);
    assert!(drawn.is_none_or(|pixels| pixels > 0), "over the oscillator");
}

/// A cable dragged from an input lies in front of the tile it crosses. The
/// canvas draws it, with the cables of a gesture.
#[test]
fn a_cable_dragged_from_an_input_lies_in_front() {
    let drawn = drawn_by_a_drag(|ui| ui.input(3, "pitch"), 1, 2);
    assert!(drawn.is_none_or(|pixels| pixels > 0), "over the oscillator");
}

/// The dashed cables that Join offers lie in front of the tile they cross.
#[test]
fn joins_cables_lie_in_front() {
    let drawn = drawn_over_the_middle(
        |ui| ui.app_mut().session.selection.extend([1, 3]),
        |ui| {
            ui.tap(Key::Character('j'), Modifiers::NONE);
            assert!(ui.app().join.shown.is_some(), "a suggestion shows");
        },
    );
    assert!(drawn.is_none_or(|pixels| pixels > 0), "over the oscillator");
}
