//! Tests of what an oscillator's phase port says.

use super::*;

/// With no cable, an oscillator's **Phase** says that it reads its own phase:
/// on hover, in the inspector, and to a screen reader.
#[test]
fn an_oscillators_phase_says_it_reads_its_own() {
    let mut ui = Ui::open("sine.ron");
    let oscillator = {
        let app = ui.app_mut();
        let id = app
            .session
            .controller
            .add_module(&kudelma_modules::osc::OSCILLATOR)
            .unwrap();
        app.commit();
        id
    };
    let own = "Not connected, reads own phase";
    assert_eq!(
        port_said(&mut ui, oscillator.0, "phase"),
        (format!("{own}."), format!("Phase input. {own}."), own.to_string())
    );
}
