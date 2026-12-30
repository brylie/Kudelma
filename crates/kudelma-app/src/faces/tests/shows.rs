//! Which faces a player takes hold of (module-faces.md, Which faces have a
//! handle).

/// The EQ has dots, the Envelope the parts of its line, and the two maps a
/// reticle. Every other picture only shows, as the controls beside it set the
/// same values.
#[test]
fn four_faces_have_a_handle() {
    use kudelma_modules::{env::ENVELOPE, eq::EQ, field::VORONOI, pattern::ESCAPE_TIME};
    let mut held: Vec<&str> = kudelma_modules::registry()
        .browsable()
        .filter(|d| d.face().is_some_and(|(_, face)| !face.handles.is_empty()))
        .map(|d| d.id)
        .collect();
    held.sort_unstable();
    let mut four = [&ENVELOPE, &VORONOI, &EQ, &ESCAPE_TIME].map(|d| d.id);
    four.sort_unstable();
    assert_eq!(held, four);
}
