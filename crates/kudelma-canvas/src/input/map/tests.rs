use super::draw::{curve, line_marks};
use super::*;

/// Long solid lines take one mark and dashes take one mark each.
#[test]
fn lines_use_one_mark_per_solid_line_or_dash() {
    let mut marks = Vec::new();
    let start = Point::new(1.0, 2.0);
    let end = Point::new(7.0, 10.0);
    let line = MapLine {
        from: 1,
        to: 2,
        kind: MapLineKind::Signal(kudelma_style::SignalRole::Audio),
    };
    line_marks(&mut marks, &[start, end], line, &kudelma_style::DARK);
    assert_eq!(
        marks,
        [Segment {
            from: start,
            to: end,
            width: kudelma_style::DARK.canvas.map.line,
            colour: kudelma_style::DARK.roles.audio
        }]
    );

    marks.clear();
    let assignment = MapLine {
        kind: MapLineKind::Assignment { enabled: true },
        ..line
    };
    line_marks(&mut marks, &[start, end], assignment, &kudelma_style::DARK);
    assert_eq!(marks.len(), 2);
    assert_eq!(marks[0].from, start);
    assert_eq!(marks[1].to, end);
}

/// What the map paints of `scene`, with an icon for each of `icons`.
fn painted(scene: &Scene, icons: &[u32], swaps: u64, state: &CanvasInput) -> Vec<kudelma_ui::paint::testing::Painted> {
    let selection = BTreeSet::new();
    let graph = MapGraph {
        icons: icons.iter().map(|&id| (id, ("M8 8H24", ""))).collect(),
        loops: BTreeSet::from([1]),
        swaps,
        ..MapGraph::default()
    };
    let model = CanvasModel::new(scene, &selection).overview(Some(MapView {
        graph: &graph,
        generation: 1,
        auto: false,
    }));
    let mut recorder = kudelma_ui::paint::testing::Recorder::default();
    let bounds = Rect::new(Point::ORIGIN, Size::new(1280.0, 720.0));
    model.paint_map(state, bounds, &mut recorder);
    recorder.painted
}

/// Tiles of the least size at `places`, with IDs from 1.
fn tiles(places: &[(f32, f32)]) -> Scene {
    let modules = places.iter().zip(1..).map(|(&(x, y), id)| crate::scene::ModuleView {
        size: None,
        unknown: false,
        voices: 1,
        id,
        title: format!("Module {id}"),
        hover: crate::scene::HoverText::default(),
        family: None,
        icon: None,
        position: Point::new(x, y),
        inputs: Vec::new(),
        outputs: Vec::new(),
        panel: crate::scene::PanelView::default(),
    });
    Scene::new(modules.collect(), Vec::new())
}

/// Each module is its icon on the middle of its tile's box, all at one size,
/// with no name, over the boxes (canvas-accessibility.md, rule 28).
#[test]
fn the_map_draws_icons_at_the_tiles_places() {
    use kudelma_ui::paint::testing::Painted;
    let scene = tiles(&[(0.0, 0.0), (900.0, 100.0), (2000.0, 1400.0)]);
    let painted = painted(&scene, &[1, 2, 3], 0, &CanvasInput::default());
    assert!(painted.iter().all(|piece| piece.as_text().is_none()), "no name");
    let icons: Vec<Rect> = painted
        .iter()
        .filter_map(|piece| match piece {
            Painted::Icon(run) => Some(run.rect),
            _ => None,
        })
        .collect();
    assert_eq!(icons.len(), 3);
    let boxes: Vec<Rect> = painted
        .iter()
        .filter_map(|piece| match piece {
            Painted::Quad(quad) if quad.fill == kudelma_style::DARK.surfaces.tile => Some(quad.rect),
            _ => None,
        })
        .collect();
    assert_eq!(boxes.len(), 3);
    for (icon, tile) in icons.iter().zip(&boxes) {
        assert!(icon.center().distance(tile.center()) < 1e-3, "{icon:?} on {tile:?}");
        assert_eq!(icon.size(), icons[0].size());
        assert!(icon.width <= kudelma_style::DARK.canvas.map.icon);
    }
}

/// A swapped icon draws the artwork again, and a pan does not
/// (canvas-accessibility.md, rule 32).
#[test]
fn a_swapped_icon_renews_the_artwork() {
    let scene = tiles(&[(0.0, 0.0), (900.0, 100.0)]);
    let mut state = CanvasInput::default();
    let key = |state: &CanvasInput| state.map_artwork.borrow().as_ref().map(|art| art.generation);
    painted(&scene, &[1, 2], 0, &state);
    let first = key(&state);
    state.camera.pan(Vector::new(40.0, 0.0));
    painted(&scene, &[1, 2], 0, &state);
    assert_eq!(key(&state), first);
    painted(&scene, &[1, 2], 1, &state);
    assert_ne!(key(&state), first);
}

/// `count` tiles in a row.
fn row(count: usize) -> Scene {
    let places: Vec<(f32, f32)> = (0..count).map(|at| (at as f32 * 300.0, 0.0)).collect();
    tiles(&places)
}

/// A level whose icons would be hard to tell apart takes the larger map, and
/// a level with room keeps the small one (canvas-accessibility.md, rule 28).
#[test]
fn a_crowded_level_takes_the_larger_map() {
    let tokens = &kudelma_style::DARK.canvas.map;
    let size = |count: usize, canvas: Size| {
        let scene = row(count);
        let map = MapView {
            graph: &MapGraph::default(),
            generation: 1,
            auto: false,
        };
        let canvas = Rect::new(Point::ORIGIN, canvas);
        map.bounds(&scene, Camera::default(), canvas).expect("a map").size()
    };
    let window = Size::new(1280.0, 960.0);
    assert_eq!(size(9, window), Size::new(tokens.width, tokens.height));
    assert_eq!(size(14, window), Size::new(tokens.wide_width, tokens.wide_height));
    let wide = Size::new(1440.0, 960.0);
    assert_eq!(size(17, wide), Size::new(tokens.widest_width, tokens.wide_height));
    assert_eq!(
        size(14, Size::new(800.0, 600.0)),
        Size::new(200.0, 150.0),
        "a quarter at most"
    );
}

/// A level with its map shown, and one module selected.
struct Shown {
    /// The level.
    scene: Scene,
    /// Its map's graph.
    graph: MapGraph,
    /// The selection.
    selection: BTreeSet<u32>,
}

/// The canvas in the window.
const BOUNDS: Rect = Rect::new(Point::ORIGIN, Size::new(1280.0, 720.0));

impl Shown {
    /// The level `scene`, with an icon for every module.
    fn new(scene: Scene) -> Self {
        let icons = scene.modules().iter().map(|tile| (tile.id, ("M8 8H24", ""))).collect();
        Self {
            scene,
            graph: MapGraph {
                icons,
                ..MapGraph::default()
            },
            selection: BTreeSet::new(),
        }
    }

    /// The canvas over it.
    fn model(&self) -> CanvasModel<'_> {
        CanvasModel::new(&self.scene, &self.selection).overview(Some(MapView {
            graph: &self.graph,
            generation: 1,
            auto: false,
        }))
    }

    /// The map in the window.
    fn on(&self, state: &CanvasInput) -> Projection {
        let map = self.model().map.expect("a map");
        map.project(&self.scene, state.camera, BOUNDS).expect("the map shows")
    }

    /// What the map paints.
    fn paint(&self, state: &CanvasInput) -> Vec<kudelma_ui::paint::testing::Painted> {
        let mut recorder = kudelma_ui::paint::testing::Recorder::default();
        self.model().paint_map(state, BOUNDS, &mut recorder);
        recorder.painted
    }

    /// Sends a pointer event at `at`.
    fn send(&self, state: &mut CanvasInput, event: PointerEvent, at: Point) {
        let mut out = Reaction::default();
        self.model()
            .map_event(state, &Event::Pointer(event), Some(at), BOUNDS, &mut out);
    }
}

/// A click on an icon centres its module exactly, whatever the curve does
/// there, and a click beside the icons goes where the curve says (rule 43).
#[test]
fn a_click_centres_the_module() {
    let shown = Shown::new(tiles(&[(0.0, 0.0), (900.0, 100.0), (2000.0, 1400.0), (0.0, 1500.0)]));
    let middle = |state: &CanvasInput| state.camera.visible(BOUNDS.size()).center();
    for tile in shown.scene.modules() {
        let mut state = CanvasInput::default();
        // Not on its middle: the module is centred, and not the place hit.
        let at = shown.on(&state).place(tile) + Vector::new(5.0, -5.0);
        shown.send(&mut state, PointerEvent::Pressed(PointerButton::Left), at);
        shown.send(&mut state, PointerEvent::Released(PointerButton::Left), at);
        assert!(middle(&state).distance(tile.bounds().center()) < 1e-2, "{}", tile.id);
    }
    let mut state = CanvasInput::default();
    let on = shown.on(&state);
    let (a, b) = (on.place(&shown.scene.modules()[0]), on.place(&shown.scene.modules()[2]));
    let at = a + (b - a) * 0.5;
    shown.send(&mut state, PointerEvent::Pressed(PointerButton::Left), at);
    shown.send(&mut state, PointerEvent::Released(PointerButton::Left), at);
    assert!(on.point(middle(&state)).distance(at) < 1e-2);
}

/// The view rectangle follows the pointer that drags it, though the map has
/// no one scale (rule 43).
#[test]
fn a_dragged_view_follows_the_pointer() {
    let shown = Shown::new(tiles(&[(0.0, 0.0), (900.0, 100.0), (2000.0, 1400.0), (6000.0, 1500.0)]));
    let mut state = CanvasInput::default();
    let on = shown.on(&state);
    let middle = |state: &CanvasInput| on.point(state.camera.visible(BOUNDS.size()).center());
    let from = middle(&state);
    shown.send(&mut state, PointerEvent::Pressed(PointerButton::Left), from);
    for step in 1..8 {
        let at = from + Vector::new(step as f32 * 9.0, step as f32 * 6.0);
        shown.send(&mut state, PointerEvent::Moved, at);
        assert!(middle(&state).distance(at) < 0.1, "{:?} and {at:?}", middle(&state));
    }
}

/// The icon of a module that the canvas shows is in the text colour, and
/// the others are grey. A pan changes only that (rules 28 and 32).
#[test]
fn icons_in_the_view_are_white() {
    use kudelma_ui::paint::testing::Painted;
    let shown = Shown::new(tiles(&[(0.0, 0.0), (4000.0, 0.0)]));
    let mut state = CanvasInput::default();
    let icons = |state: &CanvasInput| -> Vec<(Rect, Color)> {
        let painted = shown.paint(state).into_iter();
        painted
            .filter_map(|piece| match piece {
                Painted::Icon(run) => Some((run.rect, run.colour)),
                _ => None,
            })
            .collect()
    };
    let style = &kudelma_style::DARK;
    let (white, grey) = (style.surfaces.text, style.canvas.map.icon_away);
    let first = icons(&state);
    assert_eq!([first[0].1, first[1].1], [white, grey]);
    state.camera.pan(Vector::new(-4000.0 * state.camera.zoom, 0.0));
    let second = icons(&state);
    assert_eq!([second[0].1, second[1].1], [grey, white]);
    assert_eq!([first[0].0, first[1].0], [second[0].0, second[1].0], "no icon moves");
}

/// Each selected module has the white edge its tile has (rule 44).
#[test]
fn selected_modules_have_an_edge() {
    use kudelma_ui::paint::testing::Painted;
    let mut shown = Shown::new(tiles(&[(0.0, 0.0), (900.0, 0.0), (2000.0, 0.0)]));
    shown.selection = BTreeSet::from([1, 3]);
    let state = CanvasInput::default();
    let on = shown.on(&state);
    let style = &kudelma_style::DARK;
    let edges: Vec<Point> = shown
        .paint(&state)
        .into_iter()
        .filter_map(|piece| match piece {
            Painted::Quad(quad) if quad.border == style.roles.selection && quad.border_width > 0.0 => {
                assert_eq!(quad.border_width, style.canvas.selection.edge);
                Some(quad.rect.center())
            }
            _ => None,
        })
        .collect();
    let places = [0, 2].map(|at| on.place(&shown.scene.modules()[at]));
    assert_eq!(edges.len(), 2);
    assert!(edges.iter().zip(places).all(|(a, b)| a.distance(b) < 1e-2));
}

/// The places wait while a drag moves tiles, and are worked out once it
/// ends. A change that moves no tile keeps them (rule 32).
#[test]
fn the_places_wait_for_the_end_of_a_drag() {
    let places = MapPlaces::default();
    let canvas = BOUNDS.size();
    let before = places.get(&tiles(&[(0.0, 0.0), (900.0, 100.0)]), canvas);
    let same = places.get(&tiles(&[(0.0, 0.0), (900.0, 100.0)]), canvas);
    assert!(Arc::ptr_eq(&before, &same), "no tile moved");
    let moved = tiles(&[(0.0, 0.0), (900.0, 1500.0)]);
    places.hold(true);
    assert!(
        Arc::ptr_eq(&before, &places.get(&moved, canvas)),
        "the drag is on its way"
    );
    places.hold(false);
    assert_ne!(*before, *places.get(&moved, canvas));
}

/// A cable leaves to the right and arrives from the left, also when it goes
/// back, and a level one is a single straight piece (rule 45).
#[test]
fn a_cable_curves_as_on_the_canvas() {
    let start = Point::new(10.0, 10.0);
    for end in [Point::new(80.0, 60.0), Point::new(4.0, 60.0)] {
        let points = curve(start, end);
        let last = points.len() - 1;
        assert!(points[0].distance(start) < 1e-3 && points[last].distance(end) < 1e-3);
        assert!(points[1].x > start.x && points[last - 1].x < end.x);
    }
    assert_eq!(curve(start, Point::new(80.0, 10.0)).len(), 2);
}

/// The dashes of a curve go on from one piece to the next, so their marks
/// and gaps are as long as on one straight line (rule 45).
#[test]
fn dashes_go_on_along_a_curve() {
    let line = MapLine {
        from: 1,
        to: 2,
        kind: MapLineKind::Assignment { enabled: true },
    };
    let points: Vec<Point> = (0..=8).map(|at| Point::new(at as f32 * 3.0, 0.0)).collect();
    let mut marks = Vec::new();
    line_marks(&mut marks, &points, line, &kudelma_style::DARK);
    let drawn: f32 = marks.iter().map(|mark| mark.to.x - mark.from.x).sum();
    let dash = kudelma_style::DARK.canvas.map.dash;
    assert!((drawn - 3.0 * dash).abs() < 1e-3, "{drawn}");
    assert!(
        marks
            .iter()
            .all(|mark| ((mark.from.x / dash) as usize).is_multiple_of(2))
    );
}

/// Three modules in a row, the first two joined by a cable, and the first
/// joined to the third by another.
fn joined() -> Shown {
    let mut shown = Shown::new(tiles(&[
        (0.0, 0.0),
        (900.0, 0.0),
        (1800.0, 0.0),
        (2700.0, 0.0),
        (0.0, 900.0),
    ]));
    let kind = MapLineKind::Signal(kudelma_style::SignalRole::Audio);
    shown.graph.lines = [(1, 2), (1, 3), (3, 5)]
        .map(|(from, to)| MapLine { from, to, kind })
        .to_vec();
    shown
}

/// The module under the pointer stands large on a lighter tile, in front of
/// everything. The modules it is joined to are white and all others grey,
/// its own cables are lighter, and no icon moves (rule 46).
#[test]
fn a_pointed_module_shows_what_it_is_joined_to() {
    use kudelma_ui::paint::testing::Painted;
    let shown = joined();
    let tokens = &kudelma_style::DARK.canvas.map;
    let mut state = CanvasInput::default();
    let icons = |painted: &[Painted]| -> Vec<(Rect, Color)> {
        let icon = |piece: &Painted| match piece {
            Painted::Icon(run) => Some((run.rect, run.colour)),
            _ => None,
        };
        painted.iter().filter_map(icon).collect()
    };
    let rest = icons(&shown.paint(&state));
    let at = shown.on(&state).place(&shown.scene.modules()[0]);
    shown.send(&mut state, PointerEvent::Moved, at);
    assert_eq!(state.map_hover, Some(1));

    let painted = shown.paint(&state);
    let pointed = icons(&painted);
    let (white, grey) = (kudelma_style::DARK.surfaces.text, tokens.icon_away);
    let colours: Vec<Color> = pointed.iter().map(|(_, colour)| *colour).collect();
    assert_eq!(colours, [white, white, white, grey, grey, white]);
    assert!(rest.iter().zip(&pointed).all(|(a, b)| a.0 == b.0), "no icon moves");
    let large = pointed[5].0;
    assert!((large.width - tokens.point_icon).abs() < 1e-3);
    let area = shown.on(&state).area;
    assert!(area.contains(large.position()), "it stays on the map");

    let widths = |lit: f32| {
        let of = |piece: &&Painted| matches!(piece, Painted::Segment(mark) if mark.width == lit);
        painted.iter().filter(of).count()
    };
    assert!(widths(tokens.line_lit) >= 2 && widths(tokens.line) >= 1);

    // Off the map, all is as before.
    shown.send(&mut state, PointerEvent::Moved, Point::new(5.0, 5.0));
    assert_eq!(state.map_hover, None);
    assert_eq!(icons(&shown.paint(&state)), rest);
}

/// Every cable is behind every tile, a lit one too, and the edge of the part
/// in view is in front of them (rule 45).
#[test]
fn cables_are_behind_the_tiles() {
    use kudelma_ui::paint::testing::Painted;
    let shown = joined();
    let style = &kudelma_style::DARK;
    let mut state = CanvasInput::default();
    let at = shown.on(&state).place(&shown.scene.modules()[0]);
    for event in [None, Some(PointerEvent::Moved)] {
        if let Some(event) = event {
            shown.send(&mut state, event, at);
        }
        let painted = shown.paint(&state);
        let last = |of: fn(&Painted, &Style) -> bool| painted.iter().rposition(|piece| of(piece, style));
        let first = |of: fn(&Painted, &Style) -> bool| painted.iter().position(|piece| of(piece, style));
        let cable = last(|piece, _| matches!(piece, Painted::Segment(_)));
        let tile: fn(&Painted, &Style) -> bool =
            |piece, style| matches!(piece, Painted::Quad(quad) if quad.fill == style.surfaces.tile);
        let edge = first(
            |piece, style| matches!(piece, Painted::Quad(quad) if quad.border == style.surfaces.text_dim && quad.border_width > 0.0),
        );
        assert!(cable.is_some() && cable < first(tile));
        assert!(last(tile) < edge);
    }
}

/// The module under the pointer says its name, at its place on the map and
/// not at its tile on the canvas (rule 46).
#[test]
fn a_pointed_module_says_its_name() {
    let shown = joined();
    let mut state = CanvasInput::default();
    let at = shown.on(&state).place(&shown.scene.modules()[1]);
    shown.send(&mut state, PointerEvent::Moved, at);
    let model = shown.model();
    let target = model.hover_target(&state);
    assert_eq!(target, Some(HoverTarget::OnMap(2)));
    let (title, ..) = model.hover_content(&state, HoverTarget::OnMap(2)).expect("a name");
    assert_eq!(title, "Module 2");
    let anchor = model
        .hover_anchor(&state, HoverTarget::OnMap(2), BOUNDS)
        .expect("a place");
    assert!(anchor.contains(at));
}

/// While its name shows, a module keeps the pointer on its large tile, where
/// a press is on it, and on its name. A press on the name finds what is
/// under it (rule 46).
#[test]
fn a_shown_name_can_be_pointed_at() {
    let shown = joined();
    let mut state = CanvasInput::default();
    let on = shown.on(&state);
    let at = on.place(&shown.scene.modules()[1]);
    shown.send(&mut state, PointerEvent::Moved, at);
    let model = shown.model();
    let start = Instant::now();
    let mut out = Reaction::default();
    model.sync_hover_text(&mut state, start, &mut out);
    model.sync_hover_text(&mut state, start + std::time::Duration::from_secs(5), &mut out);
    assert_eq!(state.hover_text.shown(), Some(HoverTarget::OnMap(2)));
    let anchor = model
        .hover_anchor(&state, HoverTarget::OnMap(2), BOUNDS)
        .expect("a place");
    let text_box = Rect::new(anchor.position() - Vector::new(20.0, 40.0), Size::new(80.0, 30.0));
    state.hover_text.painted(crate::hover::Painted {
        target: HoverTarget::OnMap(2),
        text_box,
        anchor,
    });

    shown.send(&mut state, PointerEvent::Moved, text_box.center());
    assert_eq!(state.map_hover, Some(2), "on its name");
    let corner = anchor.position() + Vector::new(1.0, 1.0);
    shown.send(&mut state, PointerEvent::Moved, corner);
    assert_eq!(state.map_hover, Some(2), "on its large tile");
    shown.send(&mut state, PointerEvent::Pressed(PointerButton::Left), corner);
    assert_eq!(state.map_press.as_ref().and_then(|press| press.tile), Some(2));
}

/// The large tile takes a press on its border before the name shows, where
/// the module's own small tile does not reach (rule 46).
#[test]
fn a_large_tile_takes_a_press_at_once() {
    let shown = joined();
    let mut state = CanvasInput::default();
    let on = shown.on(&state);
    let module = &shown.scene.modules()[1];
    let large = on.pointed(on.mark(module).center());
    let border = Point::new(large.center_x(), large.y + 1.0);
    assert!(!on.mark(module).contains(border), "off the small tile");
    shown.send(&mut state, PointerEvent::Moved, on.place(module));
    assert_eq!(state.hover_text.shown(), None);
    shown.send(&mut state, PointerEvent::Moved, border);
    shown.send(&mut state, PointerEvent::Pressed(PointerButton::Left), border);
    assert_eq!(state.map_press.as_ref().and_then(|press| press.tile), Some(2));
}

/// The name of a module on the map goes with the map, and never moves to the
/// module's tile on the canvas (rule 46).
#[test]
fn a_name_goes_with_the_map() {
    let shown = joined();
    let mut state = CanvasInput::default();
    let at = shown.on(&state).place(&shown.scene.modules()[1]);
    shown.send(&mut state, PointerEvent::Moved, at);
    let start = Instant::now();
    let later = start + std::time::Duration::from_secs(5);
    let mut out = Reaction::default();
    let model = shown.model();
    model.sync_hover_text(&mut state, start, &mut out);
    model.sync_hover_text(&mut state, later, &mut out);
    assert_eq!(state.hover_text.shown(), Some(HoverTarget::OnMap(2)));

    let hidden = shown.model().overview(None);
    assert_eq!(hidden.hover_anchor(&state, HoverTarget::OnMap(2), BOUNDS), None);
    let moment = Moment {
        pointer: Some(at),
        bounds: BOUNDS,
        now: later,
    };
    let reaction = state.handle(&hidden, &Event::Redraw, moment);
    assert!(reaction.redraw);
    assert_eq!((state.map_hover, state.hover_text.shown()), (None, None));
}

/// A drag straight down does not move the view across, also where the view's
/// middle is in a column whose tiles have different widths (rule 43).
#[test]
fn a_drag_along_one_axis_keeps_the_other() {
    let shown = Shown::new(tiles(&[(0.0, 0.0), (900.0, 100.0), (2000.0, 1400.0), (6000.0, 1500.0)]));
    let on = shown.on(&CanvasInput::default());
    let bend = Bend::new(
        &[
            (1, Rect::new(Point::ORIGIN, Size::new(160.0, 200.0))),
            (2, Rect::new(Point::new(0.0, 400.0), Size::new(1000.0, 200.0))),
        ],
        BOUNDS.size(),
    );
    let on = Projection {
        bend: Arc::new(bend),
        ..on
    };
    let from = Point::new(120.0, 300.0);
    assert!(
        (on.world(on.point(from)).x - from.x).abs() > 100.0,
        "the column holds many places"
    );
    let on_map = on.point(from);
    let down = on.travel(on_map, Vector::new(0.0, 5.0));
    assert_eq!(down.x, 0.0);
    assert!(down.y > 0.0);
    let across = on.travel(on_map, Vector::new(30.0, 0.0));
    assert_eq!(across.y, 0.0);
    assert!(across.x > 0.0);
}

/// The view rectangle stays under a pointer that took it away from its
/// middle, also where the map's scale changes on the way (rule 43).
#[test]
fn a_view_taken_off_its_middle_stays_under_the_pointer() {
    // Close together, then far apart, so the slope changes on the way.
    let places: Vec<(f32, f32)> = [0.0, 200.0, 400.0, 600.0, 3000.0, 6000.0, 9000.0]
        .iter()
        .map(|&at| (at, at * 0.6))
        .collect();
    let shown = Shown::new(tiles(&places));
    for share in [0.1, 0.5, 0.9] {
        let mut state = CanvasInput::default();
        let on = shown.on(&state);
        let view = |state: &CanvasInput| on.rect(state.camera.visible(BOUNDS.size()));
        let first = view(&state);
        let from = first.position() + Vector::new(first.width * share, first.height * share);
        assert!(on.area.contains(from), "a press on the map");
        shown.send(&mut state, PointerEvent::Pressed(PointerButton::Left), from);
        let mut widths = Vec::new();
        for step in 1..=10 {
            let at = from + Vector::new(step as f32 * 10.0, step as f32 * 7.0);
            shown.send(&mut state, PointerEvent::Moved, at);
            let now = view(&state);
            assert!(now.expand(0.05).contains(at), "{share}: {now:?} and {at:?}");
            widths.push(now.width);
        }
        assert!(
            widths.iter().any(|width| (width - first.width).abs() > 5.0),
            "{share}: the slope changes: {widths:?}"
        );
    }
}

/// At the map's edge the large tile is whole, covers the module's own small
/// tile, and stands in from it by no more than the spec says (rule 46).
#[test]
fn a_large_tile_at_the_edge_is_whole() {
    for count in [2, 9, 14] {
        let shown = Shown::new(row(count));
        let on = shown.on(&CanvasInput::default());
        for module in shown.scene.modules() {
            let small = on.mark(module);
            let large = on.pointed(small.center());
            assert_eq!(on.area.union(large), on.area, "{count}: on the map");
            assert_eq!(large.union(small), large, "{count}: over its own tile");
            let shift = large.center() - small.center();
            assert!(shift.x.abs().max(shift.y.abs()) <= 2.75, "{count}: {shift:?}");
        }
    }
}

/// An empty slot has no icon, and still stands large under the pointer, where
/// a press is on it (rule 46).
#[test]
fn an_empty_slot_stands_large_too() {
    use kudelma_ui::paint::testing::Painted;
    let mut shown = joined();
    shown.graph.icons.remove(&2);
    let mut state = CanvasInput::default();
    let on = shown.on(&state);
    let large = on.pointed(on.mark(&shown.scene.modules()[1]).center());
    let ground = kudelma_style::DARK.canvas.map.point_ground;
    let count = |state: &CanvasInput| {
        let painted = shown.paint(state);
        let tile = |piece: &&Painted| matches!(piece, Painted::Quad(quad) if quad.rect == large && quad.fill == ground);
        let icon = |piece: &&Painted| matches!(piece, Painted::Icon(_));
        (painted.iter().filter(tile).count(), painted.iter().filter(icon).count())
    };
    assert_eq!(count(&state), (0, 4));
    shown.send(&mut state, PointerEvent::Moved, large.center());
    assert_eq!(state.map_hover, Some(2));
    assert_eq!(count(&state), (1, 4), "a tile, and no icon on it");
}

/// A selected module keeps its white edge while the pointer makes its tile
/// larger (rules 44 and 46).
#[test]
fn a_selected_module_keeps_its_edge_under_the_pointer() {
    use kudelma_ui::paint::testing::Painted;
    let mut shown = joined();
    let mut state = CanvasInput::default();
    let on = shown.on(&state);
    let at = on.place(&shown.scene.modules()[1]);
    shown.send(&mut state, PointerEvent::Moved, at);
    let style = &kudelma_style::DARK;
    let edge = style.canvas.selection.edge;
    let around = on.pointed(at).expand(edge / 2.0);
    let has_edge = |shown: &Shown| {
        shown.paint(&state).iter().any(|piece| {
            matches!(piece, Painted::Quad(quad) if quad.rect == around
                && quad.border == style.roles.selection && quad.border_width == edge)
        })
    };
    assert!(!has_edge(&shown));
    shown.selection = BTreeSet::from([2]);
    assert!(has_edge(&shown));
}
