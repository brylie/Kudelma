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
        stereo: false,
    };
    line_marks(&mut marks, start, end, line, &kudelma_style::DARK);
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
    line_marks(&mut marks, start, end, assignment, &kudelma_style::DARK);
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
        choice_icon: None,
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

/// The icons shrink so that no two touch, and under the least size the map
/// draws the boxes alone (rule 28).
#[test]
fn icons_shrink_until_they_touch_and_then_all_go() {
    use kudelma_ui::paint::testing::Painted;
    let map = &kudelma_style::DARK.canvas.map;
    let side = |near: f32| {
        let scene = tiles(&[(0.0, 0.0), (near, 0.0), (3000.0, 1400.0)]);
        let painted = painted(&scene, &[1, 2, 3], 0, &CanvasInput::default());
        let icons: Vec<Rect> = painted
            .iter()
            .filter_map(|piece| match piece {
                Painted::Icon(run) => Some(run.rect),
                _ => None,
            })
            .collect();
        assert!(icons.is_empty() || icons.len() == 3, "all or none");
        if let [a, b, ..] = icons[..] {
            assert!(a.x + a.width <= b.x + 1e-3, "no two touch");
        }
        icons.first().map(|icon| icon.width)
    };
    let (far, close) = (side(400.0).expect("icons"), side(210.0).expect("icons"));
    assert!(close < far && close >= map.icon_least, "{close} then {far}");
    assert_eq!(side(60.0), None);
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

/// A level whose icons would be hard to tell apart takes the larger map, and
/// a level with room keeps the small one (canvas-accessibility.md, rule 28).
#[test]
fn a_crowded_level_takes_the_larger_map() {
    let tokens = &kudelma_style::DARK.canvas.map;
    let size = |near: f32, canvas: Size| {
        let scene = tiles(&[(0.0, 0.0), (near, 0.0), (3000.0, 1400.0)]);
        let map = MapView {
            graph: &MapGraph::default(),
            generation: 1,
            auto: false,
        };
        let canvas = Rect::new(Point::ORIGIN, canvas);
        map.bounds(&scene, Camera::default(), canvas).expect("a map").size()
    };
    let window = Size::new(1280.0, 960.0);
    assert_eq!(size(400.0, window), Size::new(tokens.width, tokens.height));
    assert_eq!(size(150.0, window), Size::new(tokens.wide_width, tokens.wide_height));
    assert_eq!(
        size(150.0, Size::new(800.0, 600.0)),
        Size::new(200.0, 150.0),
        "a quarter at most"
    );
}
