use super::{Lfo, lfo_preview};

/// Shape changes the preview while rate leaves a single cycle alone.
#[test]
fn shape_changes_one_cycle() {
    let sine = [0.0, 1.0, 1.0, 0.0];
    let square = [0.0, 1.0, 1.0, 4.0];
    assert!((lfo_preview(&sine, 0.25) - 1.0).abs() < 1e-6);
    assert_ne!(lfo_preview(&sine, 0.1), lfo_preview(&square, 0.1));
    assert_eq!(lfo_preview(&sine, 0.1), lfo_preview(&[0.0, 10.0, 1.0, 0.0], 0.1));
}

/// The preview draws what the outputs give: Amount 0.5 and Offset 0.5 sit
/// in the top half of the box, and a part past 1 is drawn at the edge.
#[test]
fn amount_and_offset_move_the_preview() {
    let mut params = [0.0, 1.0, 1.0, 0.0, 0.0, 0.0];
    params[Lfo::AMOUNT] = 0.5;
    params[Lfo::OFFSET] = 0.5;
    assert!((lfo_preview(&params, 0.25) - 1.0).abs() < 1e-6);
    assert!((lfo_preview(&params, 0.75) - 0.5).abs() < 1e-6);
    params[Lfo::AMOUNT] = 1.0;
    params[Lfo::OFFSET] = 1.0;
    assert_eq!(lfo_preview(&params, 0.25), 1.0);
    assert!((lfo_preview(&params, 0.75) - 0.5).abs() < 1e-6);
    params[Lfo::AMOUNT] = 0.0;
    params[Lfo::OFFSET] = 0.0;
    assert_eq!(lfo_preview(&params, 0.25), 0.5);
}
