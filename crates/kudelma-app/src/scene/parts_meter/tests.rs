//! The words, the reading, and the place of the mid and side meter
//! (module-faces.md, The mid and side meter).

use super::*;
use crate::Message;
use crate::ui_test::Ui;
use kudelma_canvas::CanvasEvent;
use kudelma_modules::mix::{MID_SIDE_JOIN, MID_SIDE_SPLIT};

/// The words name both parts, call a part under the meter's floor silent,
/// and say when a sound is mono.
#[test]
fn the_words_name_both_parts() {
    assert_eq!(words(0.8, 0.5), "Mid \u{2212}12.0 dB, Side \u{2212}30.0 dB.");
    assert_eq!(words(0.8, 0.0), "Mid \u{2212}12.0 dB, Side silent. Mono: no Side.");
    assert_eq!(words(0.0, 0.5), "Mid silent, Side \u{2212}30.0 dB.");
    assert_eq!(words(0.0, 0.0), "Silent.");
}

/// Each module's meter stands in the free half of its Side row, reads its
/// two parts while it is on screen, has a name of its own, and offers no
/// Reset clip.
#[test]
fn each_module_meters_its_parts() {
    for (d, output) in [(&MID_SIDE_SPLIT, true), (&MID_SIDE_JOIN, false)] {
        let mut ui = Ui::open("sine.ron");
        let id = ui.app_mut().session.controller.add_module(d).unwrap();
        ui.app_mut().session.positions.insert(id.0, (0.0, 1200.0));
        ui.app_mut().commit();
        ui.centre_on(id.0);
        let _ = ui
            .app_mut()
            .send(Message::Canvas(CanvasEvent::VisibleDisplays(vec![id.0])));
        let tile = ui.app().session.scene.module(id.0).unwrap();
        assert_eq!(
            tile.panel.widgets[0].kind,
            WidgetViewKind::PartsMeter { output, port: 1 }
        );
        let (meter, row) = (tile.widget_bounds(0).unwrap(), tile.port_row(output, 1));
        assert!(
            meter.x >= row.x + row.width || meter.x + meter.width <= row.x,
            "{}: {meter:?} meets {row:?}",
            d.name
        );
        let mut bare = tile.clone();
        bare.panel.widgets.clear();
        assert_eq!(tile.bounds(), bare.bounds(), "{}: the meter takes no room", d.name);
        for port in 0..2 {
            assert_eq!(tile.port_row(output, port), bare.port_row(output, port), "{}", d.name);
        }
        let read = if output {
            ProbeTarget::Both(id, [0, 1])
        } else {
            ProbeTarget::MidSide(OutputRef { module: id, port: 0 })
        };
        assert!(ui.app().session.engine.live.meter_probe(read).is_some(), "{}", d.name);
        let _ = ui.app_mut().send(Message::Canvas(CanvasEvent::Select(vec![id.0])));
        ui.redraw();
        assert!(ui.text("Reset clip").is_none(), "{}: no clip light", d.name);
        let tree = ui.a11y_tree();
        assert_eq!(tree.node(NAME).description(), Some("Silent."));
    }
}
