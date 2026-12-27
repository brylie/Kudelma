//! The gallery's views of a tile at each step of the zoom (zoom.md).

use super::*;

/// The three-tile patch's filter alone at `zoom`.
fn detail(g: &mut Gallery, zoom: f32) -> Recording {
    look(g, Point::new(300.0, -20.0), zoom);
    record(g)
}

/// The filter at every step: full, reduced, icon and name, and icon.
pub(super) fn views() -> Vec<View> {
    vec![
        View {
            name: "detail-full",
            shows: &["detail: full"],
            patch: Some("gallery-three.ron"),
            test_modules: false,
            reduced: false,
            build: |g| detail(g, DARK.detail_zooms().full),
        },
        View {
            name: "detail-reduced",
            shows: &["detail: reduced"],
            patch: Some("gallery-three.ron"),
            test_modules: false,
            reduced: false,
            build: |g| {
                let zooms = DARK.detail_zooms();
                detail(g, (zooms.full + zooms.reduced) * 0.5)
            },
        },
        View {
            // Past the far edge a tile is its icon and its name (zoom.md).
            name: "far-names",
            shows: &["detail: icon and name"],
            patch: Some("gallery-three.ron"),
            test_modules: false,
            reduced: false,
            build: |g| {
                let zooms = DARK.detail_zooms();
                detail(g, (zooms.far + zooms.names) * 0.5)
            },
        },
        View {
            name: "far-icons",
            shows: &["detail: icon"],
            patch: Some("gallery-three.ron"),
            test_modules: false,
            reduced: false,
            build: |g| detail(g, DARK.detail_zooms().names * 0.8),
        },
    ]
}
