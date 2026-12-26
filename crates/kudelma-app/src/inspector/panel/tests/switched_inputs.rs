//! Switched inputs: a module input that plays something of its own while
//! unplugged, and whose cable leaves settings unused. The inspector, the
//! port's hover text, and the screen reader say both (ADR-0066).

use super::{param_unused, port_said};
use crate::ui_test::Ui;
use kudelma_core::{input, output};
use kudelma_modules::{fx, lfo, osc, pitch};

/// Unplugged, `root` says it plays the note in Octave's octave, and Note
/// and Octave are in use. A cable leaves both unused, in the inspector and
/// to the screen reader, and the port's hover text says it is connected.
#[test]
fn a_root_cable_leaves_note_and_octave_unused() {
    let mut ui = Ui::open("subtractive.ron");
    let (chord, lfo) = {
        let app = ui.app_mut();
        let chord = app.session.controller.add_module(&pitch::CHORD).unwrap();
        let lfo = app.session.controller.add_module(&lfo::LFO).unwrap();
        app.session.positions.insert(chord.0, (900.0, 600.0));
        app.session.positions.insert(lfo.0, (600.0, 600.0));
        app.commit();
        (chord, lfo)
    };
    let plays = "Not connected, plays the note in the octave Octave sets";
    assert_eq!(
        port_said(&mut ui, chord.0, "root"),
        (format!("{plays}."), format!("Pitch input. {plays}."), plays.to_string())
    );
    for param in ["note", "octave"] {
        assert_eq!(param_unused(&mut ui, chord.0, param).0, None, "{param} sets the root");
    }

    ui.app_mut()
        .session
        .controller
        .connect_ports(lfo, output!(lfo::LFO, "out"), chord, input!(pitch::CHORD, "root"))
        .unwrap();
    ui.app_mut().commit();
    let (_, hover, _) = port_said(&mut ui, chord.0, "root");
    assert!(hover.starts_with("Pitch input. Connected"), "{hover}");
    let unused = "Not used while a root cable is connected";
    for param in ["note", "octave"] {
        let (shown, spoken) = param_unused(&mut ui, chord.0, param);
        assert_eq!(shown.as_deref(), Some(unused), "{param}");
        assert!(spoken.ends_with(&format!(", {unused}")), "{spoken}");
    }
    assert_eq!(param_unused(&mut ui, chord.0, "shape").0, None, "the shape still acts");
}

/// The Ring Modulator's Modulator says it plays the own sine while
/// unplugged and that a cable replaces it, and Frequency says a cable
/// leaves it unused (shapers.md, rule 28; ADR-0078). The inspector, the
/// port's hover text, and the screen reader say the same, the tile's
/// spoken line follows the cable (rule 34), and all follow a plug and a
/// pull.
#[test]
fn the_ring_modulators_modulator_says_what_plays_with_and_without_a_cable() {
    let mut ui = Ui::open("subtractive.ron");
    let (ring, sine) = {
        let app = ui.app_mut();
        let ring = app.session.controller.add_module(&fx::ring::RING).unwrap();
        let sine = app.session.controller.add_module(&osc::OSCILLATOR).unwrap();
        app.session.positions.insert(ring.0, (900.0, 600.0));
        app.session.positions.insert(sine.0, (600.0, 600.0));
        app.commit();
        (ring, sine)
    };
    let tile_line = |ui: &mut Ui| {
        let tile = crate::a11y::tree::tile_id(ring.0);
        ui.a11y_tree()
            .node_by_id(&tile)
            .description()
            .unwrap_or_default()
            .to_string()
    };
    let own = "Not connected, plays its own sine";
    assert_eq!(
        port_said(&mut ui, ring.0, "modulator"),
        (format!("{own}."), format!("Audio input. {own}."), own.to_string())
    );
    assert_eq!(
        param_unused(&mut ui, ring.0, "frequency"),
        (None, "Frequency".to_string())
    );
    let words = tile_line(&mut ui);
    assert!(words.ends_with("Ring Modulator, ring mix. Own sine 100 Hz."), "{words}");

    ui.app_mut()
        .session
        .controller
        .connect_ports(
            sine,
            output!(osc::OSCILLATOR, "out"),
            ring,
            input!(fx::ring::RING, "modulator"),
        )
        .unwrap();
    ui.app_mut().commit();
    let (line, hover, spoken) = port_said(&mut ui, ring.0, "modulator");
    let replaces = ", replaces the own sine";
    assert!(line.ends_with(&format!("{replaces}.")), "{line}");
    assert_eq!(hover, format!("Audio input. Connected{replaces}."));
    assert!(spoken.ends_with(replaces), "{spoken}");
    let unused = "Not used while a modulator cable is connected";
    let (shown, spoken) = param_unused(&mut ui, ring.0, "frequency");
    assert_eq!(shown.as_deref(), Some(unused));
    assert!(spoken.ends_with(&format!(", {unused}")), "{spoken}");
    assert_eq!(param_unused(&mut ui, ring.0, "mix").0, None, "the mix still acts");
    let words = tile_line(&mut ui);
    assert!(
        words.ends_with("Ring Modulator, ring mix. Modulated by a cable. Frequency not used."),
        "{words}"
    );

    let port = kudelma_core::ModuleId(ring.0);
    ui.app_mut()
        .session
        .controller
        .disconnect(kudelma_core::InputRef {
            module: port,
            port: kudelma_core::input_index!(fx::ring::RING, "modulator"),
        })
        .unwrap();
    ui.app_mut().commit();
    assert_eq!(
        port_said(&mut ui, ring.0, "modulator").1,
        format!("Audio input. {own}.")
    );
    assert_eq!(param_unused(&mut ui, ring.0, "frequency").0, None, "the pull");
    let words = tile_line(&mut ui);
    assert!(words.ends_with("Own sine 100 Hz."), "{words}");
}
