use super::*;

/// A mesh holds whole rows, at least two points each way, and no more than
/// its limit.
#[test]
fn a_mesh_is_whole() {
    let points = |count: usize| vec![[0.0, 0.0]; count];
    assert_eq!(FaceMesh::new(3, &points(6)).unwrap().size(), [3, 2]);
    for (columns, count) in [(0, 0), (3, 5), (1, 4), (4, 4), (2, MOST_POINTS + 2)] {
        assert!(FaceMesh::new(columns, &points(count)).is_none(), "{columns} of {count}");
    }
}

/// Shares go to the ends of a `u16`, and one outside 0 to 1 stays at an end.
#[test]
fn a_point_is_a_share_of_the_most_a_u16_holds() {
    let mesh = FaceMesh::new(2, &[[0.0, 1.0], [0.5, 2.0], [-1.0, f32::NAN], [1.0, 0.0]]).unwrap();
    assert_eq!(
        mesh.points(),
        &[[0, u16::MAX], [32768, u16::MAX], [0, 0], [u16::MAX, 0]]
    );
}

/// The triangles cover each cell once: two for a cell, all wound one way, and
/// every point used.
#[test]
fn the_triangles_cover_the_grid_once() {
    let [columns, rows] = [5_u16, 4];
    let indices = FaceMesh::triangles([columns, rows]);
    assert_eq!(indices.len(), 6 * 4 * 3);
    let at = |index: u16| (f32::from(index % columns), f32::from(index / columns));
    let mut area = 0.0;
    for triangle in indices.chunks(3) {
        let [(ax, ay), (bx, by), (cx, cy)] = [at(triangle[0]), at(triangle[1]), at(triangle[2])];
        let twice = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay);
        assert_eq!(twice, 1.0, "half a cell, wound one way");
        area += twice / 2.0;
    }
    assert_eq!(area, 12.0);
    assert!((0..columns * rows).all(|point| indices.contains(&point)));
}

/// A light is four numbers, so one that moves sends no more; one everywhere
/// has no place.
#[test]
fn a_light_is_two_values_and_whether_it_is_everywhere() {
    let light = |at| MeshLight {
        key: (1, 0),
        at,
        strength: 0.5,
    };
    assert_eq!(light(Some(0.25)).packed(), [0.25, 0.5, 0.0, 0.0]);
    assert_eq!(light(None).packed(), [0.0, 0.5, 1.0, 0.0]);
}
