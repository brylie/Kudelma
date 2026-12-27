//! What a screen reader meets on an Oscillator with unison: its face, and
//! beside it the strip of the copies, which is no focus stop
//! (module-faces.md, The copies strip).

use crate::ui_test::Ui;
use accesskit::Action;

/// The face and the strip each have an ID of their own, `face` and `copies`,
/// and only the face takes the focus.
#[test]
fn the_strip_has_its_own_id_and_takes_no_focus() {
    let text = format!(
        r#"Patch(version: 1, modules: [PatchModule(id: 1, kind: "{}", params: {{"unison": 3.0}})])"#,
        kudelma_modules::osc::OSCILLATOR.kind()
    );
    let mut ui = Ui::with_app(crate::tests::app_with_text(&text));
    ui.resize(1440.0, 900.0);
    ui.centre_on(1);
    ui.zoom_canvas(1.0);
    let _ = ui.redraw();
    let tree = ui.a11y_tree();
    let of = |word: &'static str| tree.node_by_id(&crate::a11y::tree::tile_id(1).with(word));
    let (face, strip) = (of("face"), of("copies"));
    assert!(
        face.name().is_some_and(|name| name.contains("waveform")),
        "{:?}",
        face.name()
    );
    assert!(
        strip.name().is_some_and(|name| name.contains("copies")),
        "{:?}",
        strip.name()
    );
    assert!(face.offers(Action::Focus));
    assert!(!strip.offers(Action::Focus));
}
