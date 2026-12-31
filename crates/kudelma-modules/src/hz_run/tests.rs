use super::*;

/// Every frame of a run has the bits of the plain conversion, for held and
/// moving pitches, runs cut short, and values that are not numbers.
#[test]
fn a_run_has_the_bits_of_one_pitch_at_a_time() {
    let runs = [
        [0.0; RUN],
        [0.0, 0.0, 0.0, 0.1, 0.1, 0.1, 0.1, 0.1],
        [0.1; RUN],
        [
            -0.3,
            0.017,
            0.91,
            -12.0,
            13.0,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ],
        [f32::NAN; RUN],
        [0.2, 0.201, 0.202, 0.203, 0.204, 0.205, 0.206, 0.207],
    ];
    for frames in 1..=RUN {
        let mut run = HzRun::new(0.0);
        for pitches in &runs {
            let hz = run.of(pitches, frames);
            for (&pitch, hz) in pitches.iter().zip(hz).take(frames) {
                assert_eq!(
                    hz.to_bits(),
                    pitch::to_hz(pitch).to_bits(),
                    "pitch {pitch}, {frames} frames"
                );
            }
        }
    }
}
