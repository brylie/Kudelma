//! The Amplifier's level curve in Level's port row: its room, and what it
//! keeps clear of (module-faces.md, The level curve in a port row).

use super::*;
use kudelma_modules::level::AMP;
use kudelma_style::DARK;

/// The curve is at least 30 px high, stands clear of the port's own half and
/// 4 px over the range ring of Gain's knob, and takes no focus. The tile
/// keeps its size.
#[test]
fn the_level_curve_has_its_room_in_levels_row() {
    let mut parts = kudelma_core::create_engine(kudelma_modules::registry(), kudelma_core::EngineConfig::default());
    let c = &mut parts.controller;
    let id = c.add_module(&AMP).unwrap();
    c.commit().unwrap();
    let scene = build_flat(c, &BTreeMap::new(), &BTreeMap::new());
    let tile = scene.module(id.0).unwrap();
    let curve = AMP.face().expect("a face").0;
    let bounds = tile.widget_bounds(curve).expect("the curve's place");
    let row = tile.port_row(false, 1);
    assert!(bounds.height >= 30.0, "{bounds:?}");
    assert!(bounds.x >= row.x + row.width, "{bounds:?} over {row:?}");
    assert!((bounds.y - row.y).abs() < 1e-3, "{bounds:?} beside {row:?}");
    let right = tile.bounds().x + tile.bounds().width;
    assert!((right - bounds.x - bounds.width - DARK.faces.level_curve.edge).abs() < 1e-3);
    let gain = AMP.panel.widgets.iter().position(|w| w.params().any(|p| p == "gain"));
    let knob = tile.widget_bounds(gain.expect("Gain's knob")).unwrap();
    assert!(
        bounds.y + bounds.height < knob.y + knob.height,
        "{bounds:?} over {knob:?}"
    );
    assert_eq!(bounds.width, DARK.faces.level_curve.width, "the whole width fits");
    // As wide and as tall as the panel and the ports alone make it.
    assert_eq!((tile.width(), tile.height()), (220.0, 180.0));
    assert!(!tile.panel.widgets[curve].is_focus_stop());
}
