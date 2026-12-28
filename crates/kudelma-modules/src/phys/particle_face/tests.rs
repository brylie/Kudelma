use super::*;

/// The path runs up to where the particle is now, at the right edge, each
/// kept place a step before the next.
#[test]
fn the_path_ends_at_the_particle() {
    let picture = now(&[], &[[0.5, 0.0], [0.1, 0.0], [0.2, 0.0], [0.25, 0.0]]);
    let step = SECONDS / PLACES as f32;
    assert_eq!(picture.path, [[-1.5 * step, 0.1], [-0.5 * step, 0.2], [0.0, 0.25]]);
    let levels: Vec<f32> = picture.runs.iter().map(|run| run.points[0][1]).collect();
    assert_eq!(levels, [0.0, 1.0, -1.0]);
}

/// Before the module has run there is no particle to draw.
#[test]
fn it_waits_for_the_module() {
    assert!(now(&[], &[]).path.is_empty());
}
