use super::*;

/// A state reads back as it was written, and unwritten words are nothing
/// measured.
#[test]
fn a_state_survives_its_words() {
    let state = LaneState {
        high: true,
        starts: u32::MAX,
        place: 3.25,
        times: [0.084, 0.5],
        mode: 2,
    };
    let mut words = [0; LaneState::WORDS];
    assert_eq!(LaneState::read(&words), LaneState::default());
    state.write(&mut words);
    assert_eq!(LaneState::read(&words), state);
    assert_eq!(LaneState::read(&[]), LaneState::default());
}

/// The axis goes up in steps of 1, 2, and 5, and leaves a tenth free.
#[test]
fn the_axis_goes_up_in_steps() {
    for (last, expected) in [
        (0.0, 0.001),
        (0.0009, 0.001),
        (0.00095, 0.002),
        (0.29, 0.5),
        (0.45, 0.5),
        (0.46, 1.0),
        (12.0, 20.0),
        (f32::NAN, 0.001),
    ] {
        let window = lane_window(last);
        assert!((window / expected - 1.0).abs() < 1e-5, "{last} s gives {window}");
    }
}
