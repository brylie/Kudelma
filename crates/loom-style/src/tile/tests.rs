use super::*;

/// A tile with no panel beside the ports keeps its old size: the opt-in
/// changes only the panels that ask for it.
#[test]
fn the_tile_size_is_unchanged_without_the_opt_in() {
    let size = (10, 4);
    assert_eq!(tile_size_of(1, 6, size, false), tile_size(1, 6, size.0, size.1));
    assert!(tile_size_of(1, 6, size, true).height < tile_size_of(1, 6, size, false).height);
}

/// A tile is at least [`TILE_WIDTH`] wide, as wide as a wider panel, and
/// tall enough for the side with more ports, in whole grid units.
#[test]
fn a_tile_fits_its_ports_and_its_panel() {
    let small = tile_size(1, 1, 0, 0);
    assert_eq!(small.width, TILE_WIDTH);
    assert!(small.height >= HEADER + ROW + PADDING, "{small:?}");
    assert_eq!(tile_size(1, 3, 0, 0), tile_size(3, 1, 0, 0), "the side with more ports");
    let wide = tile_size(1, 1, MIN_COLUMNS + 4, 6);
    assert_eq!(wide.width, f32::from(MIN_COLUMNS + 4) * GRID);
    for height in [small.height, wide.height] {
        assert_eq!(height % GRID, 0.0, "whole grid units");
    }
}
