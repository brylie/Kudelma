//! The status bar with everything on: what fits, and the room the kept
//! error keeps (visual-system.md, Status bar).

use super::*;

/// With everything on at once, every fixed item, its triangle included,
/// fits at the window's minimum width, 1200 px, and at 1280 and 1366, the
/// input's counts as "↓12 ↑34". The kept error keeps its floor of
/// [`crate::style::STATS_KEPT_FLOOR`] at every width, with at least
/// [`MESSAGE_SHOWN`] of its words, and the latest message gives way first
/// (visual-system.md, rule 7, Status bar, Room for the kept error; the
/// triangles with #944).
///
/// It lays out with the harness's fixed text measure, as the gallery does,
/// not the machine's fonts: it checks the bar's layout, and fixed metrics
/// give the same numbers on macOS and on CI's Linux. How wide a system font
/// sets the text is a known limit until the app bundles its own font.
#[test]
fn the_status_bar_fits_with_everything_on() {
    let dir = folder("status-everything");
    let fake = Rc::new(Fake::new(
        &[fake::device("Fake A")],
        &[
            "Long Keyboard Name MIDI 1",
            "Long Keyboard Name DAW",
            "Pad Controller Port",
            "Pedal Board",
        ],
    ));
    let mut app = start(args(&dir), &fake);
    let _ = app.send(crate::Message::Learn(crate::learn::Message::Toggle));
    app.alerts.set_input_drift(Some((12, 34)));
    app.alerts.set_output_warnings(true, true);
    let long = "a message long enough to fill the whole window ".repeat(8);
    app.alerts.error(crate::alerts::Cause::Other, format!("kept {long}"));
    app.alerts.say(format!("latest {long}"));
    let mut ui = crate::ui_test::Ui::with_fixed_text(app);
    let min = loom_ui::App::window(ui.app()).min_size.expect("a minimum size");
    let fixed = [
        "1 module, 0 cables",
        "Fake A at 48000 Hz",
        "↓12 ↑34",
        "Output: bad samples silenced",
        "Output clipped",
        "MIDI: 4 inputs",
        "Learning",
    ];
    for width in [min.width, 1280.0, 1366.0] {
        ui.resize(width, min.height.max(600.0));
        ui.redraw();
        let mut fixed_end = 0.0_f32;
        for item in fixed {
            let bounds = ui.text(item).unwrap_or_else(|| panic!("{item} at {width}"));
            fixed_end = fixed_end.max(bounds.x + bounds.width);
            assert!(fixed_end <= width, "{item} ends at {fixed_end} in {width}");
        }
        let icons = ui
            .painted(loom_ui::Layer::Panels)
            .into_iter()
            .filter_map(|piece| match piece {
                loom_ui::paint::testing::Painted::Icon(run) => Some(run),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(icons.len() >= 3, "the warnings' triangles: {}", icons.len());
        for icon in icons {
            assert!(icon.rect.x + icon.rect.width <= width, "{icon:?} in {width}");
        }
        // The kept error's field keeps its floor, and ends in the window.
        let left = width - fixed_end;
        let kept = ui.box_of(&crate::stats_bar::stats_id().with("kept"));
        assert!(
            kept.width >= crate::style::STATS_KEPT_FLOOR && kept.x + kept.width <= width,
            "the kept error at {width}: {} px from {}, needs {}; the fixed items end at {fixed_end}, leaving {left} px for both messages",
            kept.width,
            kept.x,
            crate::style::STATS_KEPT_FLOOR
        );
        let shown = ui
            .text(&format!("Error: kept {long}"))
            .map_or(0.0, |bounds| bounds.width);
        assert!(
            shown >= MESSAGE_SHOWN,
            "the kept error's words at {width}: {shown} px, needs {MESSAGE_SHOWN}"
        );
    }
}

/// The least width of a status bar message that shows a real part of it:
/// `Error:` and a letter more in the fixed text measure.
const MESSAGE_SHOWN: f32 = 40.0;

/// A short kept error shows in full at the window's minimum width beside a
/// long latest message: the latest message has only the room the kept
/// error leaves, so it gives way first (visual-system.md, Room for the kept
/// error).
#[test]
fn a_short_kept_error_shows_in_full_beside_a_long_latest_message() {
    let dir = folder("status-short-kept");
    let fake = Rc::new(Fake::new(&[fake::device("Fake A")], &["Keys"]));
    let mut app = start(args(&dir), &fake);
    app.alerts
        .error(crate::alerts::Cause::Other, "audio device lost".to_string());
    let mut ui = crate::ui_test::Ui::with_fixed_text(app);
    let min = loom_ui::App::window(ui.app()).min_size.expect("a minimum size");
    ui.resize(min.width, min.height.max(600.0));
    ui.redraw();
    let kept = "Error: audio device lost";
    let whole = ui.text(kept).expect("the kept error alone").width;
    let long = "a message long enough to fill the whole window ".repeat(8);
    ui.app_mut().alerts.say(format!("latest {long}"));
    ui.redraw();
    let shown = ui.text(kept).map_or(0.0, |bounds| bounds.width);
    assert!(
        shown >= whole - 0.01,
        "the kept error at {}: {shown} px of {whole}",
        min.width
    );
    let latest = ui.text(&format!("latest {long}")).map_or(0.0, |bounds| bounds.width);
    assert!(latest > 0.0, "the latest message has the rest: {latest} px");
}
