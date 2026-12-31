//! Every pointer target's size, and the order of a tile's parts.

use super::*;
use kudelma_canvas::{Archetype, WidgetViewKind as K};

/// Whether a widget stands on its ports' rows, beside their jacks: a lamp column, a lamp
/// beside one jack, and a meter in a port row (module-faces.md, The lamp column; The
/// meter in a port row).
fn stands_on_port_rows(kind: &K) -> bool {
    match kind {
        K::Face(face) => matches!(
            face.archetype,
            Archetype::Lamps { .. } | Archetype::Fork { .. } | Archetype::Parts { .. } | Archetype::LevelCurve { .. }
        ),
        K::Light { beside, .. } => beside.is_some(),
        K::PortMeter { .. } | K::PartsMeter { .. } => true,
        _ => false,
    }
}

/// Checks that tile `m` lays out in the anatomy's order, top to bottom: the header, the
/// port rows, then the panel (visual-system.md, Module anatomy). A panel beside the
/// ports starts under the inputs, left of the output column (panels.md, Beside the
/// ports).
fn check_order(m: &ModuleView) {
    let top = m.position.y + kudelma_canvas::HEADER;
    let rows = if m.panel.beside_ports { m.inputs.len() } else { m.rows() };
    let rows_end = top + rows as f32 * kudelma_canvas::ROW;
    let column = m.position.x + m.width() - m.output_column();
    for (i, widget) in m.panel.widgets.iter().enumerate() {
        let kind = &widget.kind;
        if let Some(rect) = m.widget_bounds(i).filter(|_| stands_on_port_rows(kind)) {
            assert!(rect.y >= top, "{}: widget {i} under the header", m.title);
            continue;
        }
        // A number beside an input stands in that port's row
        // (panels.md, Beside an input).
        if let kudelma_canvas::NameSide::InPortRow(row) = kind.name_side() {
            let (rect, port) = (m.widget_bounds(i).expect("shown"), m.port_row(false, row));
            assert!(rect.x >= port.x + port.width, "{}: widget {i} on the input", m.title);
            continue;
        }
        if let Some(rect) = m.widget_bounds(i) {
            assert!(rect.y >= rows_end, "{}: widget {i} above the port rows", m.title);
            if m.panel.beside_ports {
                assert!(
                    rect.x + rect.width <= column,
                    "{}: widget {i} in the output column",
                    m.title
                );
            }
        }
    }
    // Every port row is under the header and above the panel; beside
    // the ports the outputs run down beside the panel instead.
    let inputs = (0..m.inputs.len()).map(|i| m.port_row(false, i));
    for row in inputs {
        assert!(row.y >= top && row.y + row.height <= rows_end, "{}", m.title);
    }
    for row in (0..m.outputs.len()).map(|i| m.port_row(true, i)) {
        let end = if m.panel.beside_ports {
            m.position.y + m.height()
        } else {
            rows_end
        };
        assert!(row.y >= top && row.y + row.height <= end, "{}", m.title);
        if m.panel.beside_ports {
            assert!(row.x >= column, "{}: an output row in the panel", m.title);
        }
    }
}

/// The target report (visual-system.md, Module anatomy, Pointer targets;
/// #495 Part 2): every pointer target of every built-in module, and of the
/// `test.` modules for the widgets no built-in uses, is at least 24 × 24 px
/// at 100% zoom: each port's row, control, piece of a control, badge, and
/// grip. The list of exceptions is empty. Each tile lays out in the
/// anatomy's order: header, port rows, panel. Run with `--nocapture` to
/// print the table.
#[test]
fn every_pointer_target_is_at_least_24_px() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (_dir, all_modules) = crate::all_modules_tests::all_modules_file();
    let mut rows = Vec::new();
    for (patch, test_modules) in [(all_modules, false), (root.join("examples/dev/test-widgets.ron"), true)] {
        let mut args = crate::tests::app_args();
        args.patch = Some(patch);
        args.test_modules = test_modules;
        let app = crate::App::new(args);
        let scene = &app.session.scene;
        for m in scene.modules() {
            rows.extend(targets_of(scene, m));
            check_order(m);
        }
    }
    let small: Vec<String> = rows
        .iter()
        .filter(|t| t.hit.width < kudelma_canvas::TARGET || t.hit.height < kudelma_canvas::TARGET)
        .map(|t| format!("{}: {} is {} × {}", t.tile, t.what, t.hit.width, t.hit.height))
        .collect();
    println!("| Tile | Target | Width | Height |\n|---|---|---|---|");
    for t in &rows {
        println!("| {} | {} | {} | {} |", t.tile, t.what, t.hit.width, t.hit.height);
    }
    assert!(small.is_empty(), "targets under 24 px:\n{}", small.join("\n"));
}
