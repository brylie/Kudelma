//! Tests for fixed rows (panels.md, A fixed row).

use crate::descriptor::fixtures::param;
use crate::{ModuleDescriptor, ModuleRole, Panel, ParamSpec, Widget};

/// A mode, and a knob only its second choice uses.
static PARAMS: [ParamSpec; 2] = [
    param("mode", 0.0, 1.0, 0.0, "").choices(&["One", "Two"]),
    param("amount", 0.0, 1.0, 0.0, "").shown_when("mode", &[1]),
];

/// The mode's list beside the knob.
static ROW: [Widget; 2] = [Widget::select(0, 0, "mode"), Widget::knob(6, 0, "amount")];

/// A descriptor with `panel` and the two parameters.
fn with(panel: Panel) -> ModuleDescriptor {
    ModuleDescriptor {
        id: "test.fixed",
        version: 1,
        name: "Fixed",
        category: "Test",
        family: crate::Family::Interface,
        description: "",
        inputs: &[],
        outputs: &[],
        params: &PARAMS,
        role: ModuleRole::UnitDelay,
        panel,
        displays: &[],
        data: &[],
        roles: &[],
    }
}

/// In a fixed row a list keeps its name below it while the knob beside it is
/// hidden. In any other row the name goes above.
#[test]
fn a_fixed_row_keeps_its_names_below() {
    let panel = Panel::new(9, 3, &ROW);
    let (plain, fixed) = (with(panel), with(panel.fixed_rows(&[0])));
    for (mode, below) in [(0.0, false), (1.0, true)] {
        assert_eq!(plain.names_below(&ROW[0], &[mode, 0.0]), below, "mode {mode}");
        assert!(fixed.names_below(&ROW[0], &[mode, 0.0]), "fixed, mode {mode}");
    }
    assert_eq!(fixed.panel_size(&[0.0]), fixed.panel_size(&[1.0]));
}
