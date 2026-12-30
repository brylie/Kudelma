//! Tests of the scene list and the latest-value table.

use super::*;

/// A list of two scenes with one control on parameter 0 of module 1.
fn list() -> SceneList {
    SceneList {
        names: vec![String::new(); 2],
        controls: vec![SceneControl {
            target: ModuleId(1),
            param: 0,
            values: vec![0.0.into(), 1.0.into()],
            curve: None,
            now: None,
        }],
    }
}

/// The limits, a value for each scene, and each control once.
#[test]
fn a_list_is_checked() {
    assert!(SceneList::default().check().is_ok());
    assert!(list().check().is_ok());
    let mut none = list();
    none.names.clear();
    assert!(none.check().is_err());
    let mut many = list();
    many.names.resize(MAX_SCENES + 1, String::new());
    assert!(many.check().is_err());
    let mut short = list();
    short.controls[0].values.pop();
    assert!(short.check().is_err());
    let mut twice = list();
    twice.controls.push(twice.controls[0].clone());
    assert!(twice.check().is_err());
    let mut full = list();
    for param in 1..=MAX_SCENE_CONTROLS {
        full.controls.push(SceneControl {
            param,
            ..full.controls[0].clone()
        });
    }
    assert!(full.check().is_err());
}

/// Every curve starts at 0, ends at 1 to the bit, never goes back, and is where
/// the spec says at half time. A name finds its curve.
#[test]
fn the_curves_rise_from_0_to_1() {
    for (curve, half) in SceneCurve::ALL.into_iter().zip([0.5, 0.25, 0.75, 0.5]) {
        assert_eq!(SceneCurve::from_name(curve.name()), Some(curve));
        assert_eq!((curve.at(0.0), curve.at(0.5), curve.at(1.0)), (0.0, half, 1.0));
        let places: Vec<f32> = (0..=10_000).map(|i| curve.at(i as f32 / 10_000.0)).collect();
        // Two close values may differ by the rounding of one of them.
        assert!(
            places.windows(2).all(|two| two[1] >= two[0] - f32::EPSILON),
            "{curve:?}"
        );
        assert!(places.iter().all(|place| (0.0..=1.0).contains(place)), "{curve:?}");
    }
    assert_eq!(SceneCurve::from_name("Slow middle"), None);
}

/// A reader sees the last write only, and nothing from a cell of another
/// parameter or a cell never written.
#[test]
fn the_table_keeps_the_last_write() {
    let table = SceneTable::new(1);
    let (first, second) = (scene_key(ModuleId(1), 0), scene_key(ModuleId(2), 3));
    assert_eq!(table.read(0, first), None);
    table.claim(0, first);
    assert_eq!(table.read(0, first), None);
    table.write(0, 1, 0.25);
    table.write(0, 2, 0.5);
    let last = SceneWrite {
        value: 0.5,
        sequence: 2,
    };
    assert_eq!(table.read(0, first), Some(last));
    // A schedule with the same parameter keeps it.
    table.claim(0, first);
    assert_eq!(table.read(0, first), Some(last));
    assert_eq!(table.read(0, second), None);
    table.claim(0, second);
    assert_eq!(table.read(0, first), None);
    assert_eq!(table.read(0, second), None);
    table.write_edit(0, 7, 3);
    assert_eq!(table.read_edit(0, second), Some((3, 7)));
    table.release(0);
    assert_eq!(table.read_edit(0, second), None);
}

/// A parameter with no cell is ignored, not a fault.
#[test]
fn no_cell_does_nothing() {
    let table = SceneTable::new(1);
    table.claim(NO_SCENE_CELL, 1);
    table.write(NO_SCENE_CELL, 1, 1.0);
    table.release(NO_SCENE_CELL);
    assert_eq!(table.read(NO_SCENE_CELL, 1), None);
}

/// The order holds when the number wraps.
#[test]
fn later_wraps() {
    assert!(later(2, 1));
    assert!(!later(1, 1));
    assert!(later(1, u32::MAX));
    assert!(!later(u32::MAX, 1));
}
