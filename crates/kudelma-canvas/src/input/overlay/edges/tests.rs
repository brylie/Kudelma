//! The lines on a tile's edge lie under its ports (visual-system.md,
//! Selection and focus).

use super::super::super::tests::module;
use super::*;
use crate::scene::PortShape;
use kudelma_style::DARK;
use kudelma_ui::paint::packed;
use std::collections::BTreeSet;

/// The overlay at 100% of tile 1, selected and with the keys on it, beside
/// tile 2.
fn overlay(scene: &Scene, focused: bool) -> Overlay {
    let selected = BTreeSet::from([1]);
    let canvas = CanvasModel::new(scene, &selected).focused_tile(focused.then_some(1));
    canvas.overlay(&CanvasInput::default(), &LinesCache::default())
}

/// The white edge and the focus ring are in the layer under the cables and
/// the ports, and nothing of them is in the layer over the ports.
#[test]
fn the_lines_on_a_tiles_edge_are_under_its_ports() {
    let scene = Scene::new(vec![module(1, 0.0), module(2, 400.0)], Vec::new());
    let overlay = overlay(&scene, true);
    for colour in [DARK.roles.selection, DARK.roles.focus].map(packed) {
        assert_eq!(overlay.edges.iter().filter(|s| s.border() == colour).count(), 1);
        assert!(overlay.shapes.iter().all(|s| s.border() != colour));
    }
}

/// Each port of a selected tile has a margin over the lines, 2 px larger
/// than the port on every side and in the tile's colour, for every shape. A
/// tile that is not selected has none.
#[test]
fn every_port_keeps_a_margin_from_the_lines() {
    for shape in PortShape::ALL {
        let mut tile = module(1, 0.0);
        tile.inputs[0].shape = shape;
        tile.outputs[0].shape = shape;
        let centres = [tile.input_position(0), tile.output_position(0)];
        let scene = Scene::new(vec![tile, module(2, 400.0)], Vec::new());
        let overlay = overlay(&scene, false);
        let lines = overlay.edges.iter().rposition(|s| s.border_width() > 0.0).unwrap();
        let margins = &overlay.edges[lines + 1..];
        assert_eq!(margins.len(), 2, "after the last line, and none for tile 2");
        let (width, height) = DARK.jack_size(shape);
        for (margin, centre) in margins.iter().zip(centres) {
            let [x, y, w, h] = margin.rect();
            assert_eq!([w, h], [width + 4.0, height + 4.0], "{shape:?}");
            assert_eq!([x + w * 0.5, y + h * 0.5], [centre.x, centre.y]);
            assert_eq!(margin.fill(), packed(DARK.surfaces.tile));
        }
    }
}

/// The glow is behind every tile, and only for the tile the keys are on.
#[test]
fn the_glow_is_behind_the_tiles_and_only_with_the_ring() {
    let scene = Scene::new(vec![module(1, 0.0)], Vec::new());
    assert_eq!(overlay(&scene, true).glows.len(), 1);
    assert!(overlay(&scene, false).glows.is_empty());
}

/// Far out, a tile that has the keys through one of its ports takes the
/// ring, the glow, and its ports' margins, though it is not selected. On a
/// working tile the port has them, and the tile has none.
#[test]
fn a_far_tile_with_the_keys_has_every_edge_mark_unselected() {
    let scene = Scene::new(vec![module(1, 0.0), module(2, 400.0)], Vec::new());
    let none = BTreeSet::new();
    let canvas = CanvasModel::new(&scene, &none).focused_tile(Some(1));
    let at = |zoom: f32| {
        let mut state = CanvasInput::default();
        state.camera.zoom = zoom;
        canvas.overlay(&state, &LinesCache::default())
    };
    let far = at(0.3);
    let (ring, margins) = far.edges.split_first().expect("the ring");
    assert_eq!(ring.border(), packed(DARK.roles.focus));
    assert_eq!((far.glows.len(), margins.len()), (1, 2));
    assert!(margins.iter().all(|m| m.fill() == packed(DARK.surfaces.tile)));
    let near = at(1.0);
    assert!(near.edges.is_empty() && near.glows.is_empty());
}

/// Two tiles one grid step apart: the activity ring of a port may cross
/// the ring of the port it faces, but never reaches the port itself.
#[test]
fn a_ring_never_covers_the_port_it_faces() {
    for ringed in PortShape::ALL {
        for facing in PortShape::ALL {
            let reach = (DARK.activity_ring(ringed).0 + DARK.jack_size(facing).0) * 0.5;
            assert!(reach < crate::GRID, "{ringed:?} to {facing:?}: {reach}");
        }
    }
}

/// The margin of an output in a band is in the band's colour, so no lighter
/// patch shows on the band; the inputs of the same tile keep the tile's.
#[test]
fn a_margin_on_a_band_is_in_the_bands_colour() {
    let mut tile = module(1, 0.0);
    tile.panel.bands = Some(crate::scene::BandsView {
        symbols: vec![crate::scene::PortSymbol::Gate; tile.outputs.len()],
        rows: vec![1],
        from: 1,
    });
    // The band stands where its outputs do.
    let (band, _) = tile.bands()[0];
    assert!(tile.outputs.iter().enumerate().all(|(i, _)| {
        let y = tile.output_position(i).y;
        (band.y..band.y + band.height).contains(&y)
    }));
    let (inputs, outputs) = (tile.inputs.len(), tile.outputs.len());
    assert!(inputs > 0 && outputs > 0);
    let overlay = overlay(&Scene::new(vec![tile], Vec::new()), false);
    let margins = &overlay.edges[overlay.edges.len() - inputs - outputs..];
    let (tiles, bands) = margins.split_at(inputs);
    assert!(tiles.iter().all(|m| m.fill() == packed(DARK.surfaces.tile)));
    assert!(bands.iter().all(|m| m.fill() == packed(DARK.surfaces.well)));
}
