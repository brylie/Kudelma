//! Tests of the Subharmonic's face.

use super::*;

/// The parameters with `division` set.
fn at(division: f32) -> Vec<f32> {
    let mut params: Vec<f32> = SUBHARMONIC.params.iter().map(|spec| spec.default).collect();
    params[Subharmonic::DIVISION] = division;
    params
}

/// At every division, exactly that many input cycles fit in the long wave,
/// which fills the width: both start and end on the centre line, and the input
/// rises through it once a cycle.
#[test]
fn the_input_cycles_fit_in_the_long_wave() {
    for division in 2..=8 {
        let params = at(division as f32);
        for edge in [0.0, 1.0] {
            assert!(sub_wave(&params, edge).abs() < 1e-4, "{division}");
            assert!(input_wave(&params, edge).abs() < 1e-3, "{division}");
        }
        assert!((sub_wave(&params, 0.25) - 1.0).abs() < 1e-6, "one cycle");
        // Sampled between the crossings: a rise from below to above.
        let steps = 1_000;
        let place = |i: usize| (i as f32 + 0.5) / steps as f32;
        let rises = (1..steps)
            .filter(|&i| input_wave(&params, place(i - 1)) < 0.0 && input_wave(&params, place(i)) >= 0.0)
            .count();
        // The first cycle rises from the left edge, before the first sample.
        assert_eq!(rises + 1, division, "{division}");
    }
}

/// The row names the sub tone once a period is found, and never the division,
/// which its number box shows.
#[test]
fn the_row_names_the_sub_once_found() {
    let params = at(3.0);
    let read = |displays| PanelRead {
        data: &[],
        inputs_cabled: 0,
        displays,
        params: &params,
        tempo: 120.0,
        quarters_per_bar: 4.0,
        link: None,
    };
    assert_eq!(words(&read(&[0.0])), "");
    assert_eq!(words(&read(&[36.67])), "Sub 37 Hz");
}
