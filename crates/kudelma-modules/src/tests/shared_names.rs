//! Checks that every module which uses a shared name gives it the kind the
//! generic code expects (`kudelma_core::shared_names`, ADR-0080).

use crate::test_modules;
use kudelma_core::FaceDraw;
use kudelma_core::shared_names::{SEED, taps};

/// A `seed` parameter is a whole number, as the random streams read it.
#[test]
fn every_seed_parameter_is_a_whole_number() {
    let modules = crate::ALL.iter().chain(test_modules::ALL);
    for descriptor in modules {
        for param in descriptor.params.iter().filter(|p| p.name == SEED) {
            assert!(
                param.options.integer,
                "{}: `{SEED}` must be a whole number",
                descriptor.id
            );
        }
    }
}

/// A module with a taps face has the `time_now` display the face reads by
/// its shared name (module-faces.md, the taps face).
#[test]
fn every_taps_face_reads_its_shared_displays() {
    let mut faces = 0;
    for descriptor in crate::ALL.iter().chain(test_modules::ALL) {
        let taps_face = (descriptor.panel.widgets.iter())
            .filter_map(|w| w.face_spec())
            .any(|face| matches!(face.draws, FaceDraw::Taps { .. }));
        if !taps_face {
            continue;
        }
        faces += 1;
        let names: Vec<&str> = descriptor.displays.iter().map(|d| d.name).collect();
        assert!(
            names.contains(&taps::TIME_NOW),
            "{}: a taps face needs `{}`",
            descriptor.id,
            taps::TIME_NOW
        );
    }
    assert!(faces > 0, "no module draws a taps face, so this test checks nothing");
}
