//! A change of breath can affect all the harmonics at once.
//! How much do two of them still have in common after that?

use super::{RATE, Scene, find, frames, relation};

/// Remove a straight fade, then fit each harmonic against the
/// remaining changes in the level of the whole sound. Subtract
/// those fits before comparing the two. A single moving filter
/// can otherwise look like two independently moving resonances.
fn separation(trace: &[[f64; 3]]) -> ([f64; 2], f64) {
    let changes = trace
        .windows(11)
        .map(|w| [0, 1, 2].map(|i| w[5][i] - 0.5 * (w[0][i] + w[10][i])))
        .collect::<Vec<_>>();
    let fit = [1, 2].map(|i| {
        let series = changes.iter().map(|x| [x[0], x[i]]).collect::<Vec<_>>();
        relation(&series)
    });
    let independent = changes
        .iter()
        .map(|x| [0, 1].map(|i| x[i + 1] - fit[i].slope * x[0]))
        .collect::<Vec<_>>();
    (fit.map(|a| a.residual), relation(&independent).correlation)
}

/// Both harmonics change by different amounts with the level.
/// If the rest comes from a single movement in opposite directions,
/// its correlation should still be minus one.
#[test]
fn the_reader_detects_one_shared_movement_behind_two_changes_of_level() {
    let trace = (0..100)
        .map(|i| {
            let level = (i as f64 * 0.2).sin();
            let change = (i as f64 * 0.73).cos();
            [level, 2.0 * level + change, 0.8 * level - 3.0 * change]
        })
        .collect::<Vec<_>>();
    let ([a, b], together) = separation(&trace);
    assert!(a > 0.5 && (b - 3.0 * a).abs() < 1e-8);
    assert!(together < -0.999);
}

/// With the attack long past, check both strength and movement.
/// A weak harmonic buried in hiss could easily pass a test for
/// movement alone. Use the same steady holds as the listening scene.
#[test]
fn the_two_clarinets_redistribute_energy_late_in_a_breath() {
    let mut scene = Scene::parse(include_str!("../../../../scenes/clarinet-holds.scene")).unwrap();
    let others = std::mem::take(&mut scene.others);
    let cases = [
        // The soft bass still needs its third and fifth. A single
        // broad peak can move the fifth and seventh too closely together.
        (
            "bass-clarinet",
            &[([3, 5], -18.0, 0.025, 0.94), ([5, 7], -25.0, 0.10, 0.85)][..],
        ),
        ("bass-clarinet", &[([5, 7], -18.0, 0.035, 0.65)]),
        ("bass-clarinet", &[([5, 7], -20.0, 0.010, 0.65)]),
        ("bass-clarinet", &[([3, 5], -22.0, 0.060, 0.80)]),
        ("reed", &[([3, 5], -18.0, 0.035, 0.68)]),
        ("reed", &[([2, 4], -26.0, 0.140, 0.80)]),
    ];
    assert_eq!(others.len() + 1, cases.len());
    for (mut part, (id, readings)) in std::iter::once(scene).chain(others).zip(cases) {
        assert_eq!(part.instrument, find(id).unwrap());
        assert!(part.lfo.is_none() && part.random.is_none());
        assert_eq!(part.notes.len(), 1);
        // Skip the silence before this solo. Keep its full attack.
        part.notes[0].start = 0.0;
        let note = part.notes[0];
        assert!(note.length >= 6.9);
        let mut player = super::Player::of_scene(part, RATE);
        let _ = player.play(4.5);
        let samples = player.play(2.4);
        for &(pair, floor, motion, coupling) in readings {
            let trace = frames(&samples, f64::from(note.hz), pair)
                .map(|frame| {
                    let [a, b] = frame.shares().map(|p| 10.0 * p.log10());
                    [frame.level_db(), a, b]
                })
                .collect::<Vec<_>>();
            let weakest = trace.iter().map(|x| x[1].min(x[2])).fold(f64::INFINITY, f64::min);
            let ([a, b], together) = separation(&trace);
            let hz = note.hz;
            println!("{id} {hz} Hz {pair:?} floor {weakest} dB, motion {a} and {b} dB, correlation {together}");
            assert!(weakest > floor, "{id} {hz} Hz {weakest} dB");
            assert!(a.min(b) > motion, "{id} {hz} Hz {a} and {b} dB");
            assert!(together.abs() < coupling, "{id} {hz} Hz {together}");
        }
    }
}
