//! The lines of a module's ports: where each connects, what it says, and its jack.

use super::*;

/// The port list's lines are about 18 px apart, and the Outputs group
/// sits 8 px further down than its lines' spacing, so the two groups read
/// apart (#901).
#[test]
fn the_port_lists_groups_read_apart() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    let _ = ui.redraw();
    let crate::inspector::Inspector::Module(module) = ui.app().inspector_model() else {
        panic!("a module's inspector");
    };
    let line = |ui: &Ui, direction: &str, label: &str| {
        let id = ids::panel(4).with("port").with(direction).with(label);
        ui.runtime().bounds(&id).unwrap_or_else(|| panic!("{id} is laid out"))
    };
    let inputs: Vec<_> = module.ports.iter().filter(|p| p.direction == "Input").collect();
    let outputs: Vec<_> = module.ports.iter().filter(|p| p.direction == "Output").collect();
    assert!(
        inputs.len() >= 2 && !outputs.is_empty(),
        "the filter has inputs and outputs"
    );
    let (first, second) = (line(&ui, "Input", inputs[0].label), line(&ui, "Input", inputs[1].label));
    // Each port is its line and the line under it that says where it
    // connects, and the ports keep their spacing between them.
    let pitch = second.y - first.y;
    assert_eq!(
        pitch,
        first.height + crate::style::PORT_LINE_SPACING,
        "one port to the next"
    );
    assert!(first.height > 20.0, "two lines: {first:?}");
    let last_in = line(&ui, "Input", inputs[inputs.len() - 1].label);
    let first_out = line(&ui, "Output", outputs[0].label);
    // Between the groups: 8 px, the heading's own line, and the column's
    // 2 px around it.
    let between = first_out.y - (last_in.y + last_in.height);
    let heading = crate::style::SMALL_TEXT.size * crate::style::SMALL_TEXT.line_height;
    assert!(between >= 8.0 + heading, "the groups read apart: {between}");
}

/// The inspector says where each port connects, in the canvas hover's
/// words: a patched port names its far ends, and an unpatched input what
/// it reads. A refused value shows a warning, its word and its reason, in
/// the error colour beside the field's 3 px border in that colour, so it
/// reads without colour; its words are what a screen reader hears too
/// (visual-system.md, The inspector).
#[test]
fn the_inspector_says_where_ports_connect_and_shows_a_warning() {
    let mut ui = Ui::open("subtractive.ron");
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    ui.redraw();
    check_ports_say_where_they_connect(&mut ui);
    ui.send(Message::Canvas(CanvasEvent::Select(vec![4])));
    ui.redraw();
    let crate::inspector::Inspector::Module(rows) = ui.app().inspector_model() else {
        panic!("a module's inspector");
    };
    check_a_refused_value_warns(&mut ui, &ids::part(&rows.params[0].ui, "value"));
}

/// With the filter shown, its patched input names its source, and Saw's free
/// phase input says what it reads.
fn check_ports_say_where_they_connect(ui: &mut Ui) {
    let crate::inspector::Inspector::Module(rows) = ui.app().inspector_model() else {
        panic!("a module's inspector");
    };
    let connects = |label: &str| {
        rows.ports
            .iter()
            .find(|p| p.label == label && p.direction == "Input")
            .map(|p| p.connects.clone())
            .unwrap_or_else(|| panic!("the {label} input"))
    };
    assert!(connects("In").starts_with("From Oscillator "), "{}", connects("In"));
    assert!(ui.text(&connects("In")).is_some(), "the line is shown");
    // Saw's phase input is free, and says what it reads.
    ui.send(Message::Canvas(CanvasEvent::Select(vec![3])));
    ui.redraw();
    let crate::inspector::Inspector::Module(saw) = ui.app().inspector_model() else {
        panic!("Saw's inspector");
    };
    let unpatched = saw
        .ports
        .iter()
        .find(|p| p.direction == "Input" && p.connects.starts_with("Not connected"))
        .expect("an unpatched input");
    assert!(unpatched.connects.contains(", reads "), "{}", unpatched.connects);
    assert!(unpatched.connects.ends_with('.'));
}

/// A word typed in the value field `field` shows the warning: its line, the
/// field's border, and the triangle before the word.
fn check_a_refused_value_warns(ui: &mut Ui, field: &UiId) {
    ui.focus(field);
    ui.tap(kudelma_ui_core::Key::Enter, kudelma_ui_core::Modifiers::NONE);
    ui.redraw();
    let _ = ui.typewrite("abc");
    ui.redraw();
    let red = crate::style::ERROR_TEXT;
    let warning = ui
        .painted_text_colours(kudelma_ui::Layer::Panels)
        .into_iter()
        .find(|(text, _)| text.starts_with("Warning: "))
        .expect("the warning's line");
    // The words in the warning red's tint, which is 4.5:1 on the sidebar's
    // tile surface; the border stays in the error colour.
    assert_eq!(warning.1, crate::style::WARNING_TINT, "{warning:?}");
    let border = ui
        .painted(kudelma_ui::Layer::Panels)
        .iter()
        .filter_map(|piece| match piece {
            kudelma_ui::paint::testing::Painted::Quad(quad) => Some(*quad),
            _ => None,
        })
        .find(|quad| quad.border == red)
        .expect("the refused field's border");
    assert_eq!(border.border_width, crate::style::INVALID_BORDER);
    assert_eq!(crate::style::INVALID_BORDER, 2.0 * crate::style::FIELD_BORDER);
    // The outline triangle before the word, in the error colour, 12 px,
    // with no node of its own (criterion 960).
    let line = ui
        .painted_texts(kudelma_ui::Layer::Panels)
        .into_iter()
        .find(|(text, _)| text.starts_with("Warning: "))
        .expect("the warning's line")
        .1;
    let triangle = ui
        .painted(kudelma_ui::Layer::Panels)
        .into_iter()
        .find_map(|piece| match piece {
            kudelma_ui::paint::testing::Painted::Icon(run)
                if run.icon.stroke == crate::canvas::canvas_style().icons.warning.0 =>
            {
                Some(run)
            }
            _ => None,
        })
        .expect("the outline triangle");
    assert_eq!(triangle.colour, red);
    assert_eq!(triangle.rect.width, crate::style::ICON_ROW);
    assert!(triangle.rect.x + triangle.rect.width <= line.x, "before the word");
}

/// Each port's line starts with its jack, drawn as on the tile: its
/// type's shape and colour, filled when patched and hollow when not, from
/// the same boxes the canvas draws (`Style::jack_boxes`), so one
/// definition gives every jack its shape and size; Phase keeps its hand
/// (visual-system.md, The inspector, Ports; criterion 960).
#[test]
fn each_port_line_starts_with_its_jack() {
    let style = crate::canvas::canvas_style();
    // Saw: Pitch (a pill, patched), Phase (the ring with its hand,
    // unpatched), Out (a circle, patched). Envelope 5: Out (a diamond).
    for (module, expected) in [
        (
            3,
            vec![
                ("Pitch", "pill", true),
                ("Phase", "phase_ring", false),
                ("Out", "circle", true),
            ],
        ),
        (5, vec![("Out", "diamond", true)]),
    ] {
        let mut ui = Ui::open("subtractive.ron");
        ui.send(Message::Canvas(CanvasEvent::Select(vec![module])));
        ui.redraw();
        let crate::inspector::Inspector::Module(rows) = ui.app().inspector_model() else {
            panic!("a module's inspector");
        };
        let painted = ui.painted(kudelma_ui::Layer::Panels);
        for (label, shape, filled) in expected {
            let port = rows
                .ports
                .iter()
                .find(|p| p.label == label)
                .unwrap_or_else(|| panic!("{label}"));
            assert_eq!((port.jack.shape, port.jack.filled), (shape, filled), "{label}");
            let colour = port.jack.paint;
            assert_eq!(port.jack.colour, crate::snapshot::colour_text(colour), "{label}");
            // The painted boxes before the label are the canvas's boxes for
            // the same jack, placed at the drawing's centre.
            let line = ui
                .runtime()
                .bounds(&ids::panel(module).with("port").with(port.direction).with(label))
                .unwrap_or_else(|| panic!("{label}'s line"));
            let quads: Vec<_> = painted
                .iter()
                .filter_map(|piece| match piece {
                    kudelma_ui::paint::testing::Painted::Quad(quad) if quad.border == colour || quad.fill == colour => {
                        Some(*quad)
                    }
                    kudelma_ui::paint::testing::Painted::Quad(quad)
                        if shape == "phase_ring" && quad.border_width == 0.0 && quad.fill == colour =>
                    {
                        Some(*quad)
                    }
                    _ => None,
                })
                .filter(|quad| line.contains(quad.rect.center()))
                .collect();
            let jack = quads
                .first()
                .copied()
                .unwrap_or_else(|| panic!("{label}'s jack in {line:?}"));
            let centre = jack.rect.center();
            let want = style.jack_boxes(port.jack.kind, centre, colour, filled, crate::style::PANEL_FILL);
            assert_eq!(jack.rect, want[0].rect, "{label}: the box");
            assert_eq!((jack.radius, jack.angle), (want[0].radius, want[0].angle), "{label}");
            assert_eq!(jack.border_width, want[0].border_width, "{label}");
            assert_eq!(jack.fill, want[0].fill, "{label}: filled when patched");
            if shape == "phase_ring" {
                assert_eq!(want.len(), 2, "Phase has its hand");
                assert!(quads.iter().any(|quad| quad.rect == want[1].rect), "{label}: its hand");
            }
        }
    }
}

/// On a raised fill a Phase jack is painted in its tint, since the Phase
/// colour is under 3:1 there, and every other jack keeps its signal's
/// colour; the painted boxes take the colour the snapshot reports, and
/// each jack is at least 3:1 on the fill it sits on (visual-system.md, The
/// inspector, On a raised fill). No port line sits on a raised fill today,
/// so the jack is drawn here on one.
#[test]
fn a_phase_jack_takes_its_tint_on_a_raised_fill() {
    use kudelma_core::SignalType;
    use kudelma_style::measure::contrast_ratio;
    let style = crate::canvas::canvas_style();
    for signal in [
        SignalType::Audio,
        SignalType::Modulation,
        SignalType::Pitch,
        SignalType::Gate,
        SignalType::Phase,
    ] {
        let role = crate::scene::signal_role(signal);
        for (raised, ground) in [(false, crate::style::SIDEBAR_FILL), (true, crate::style::RAISED)] {
            for patched in [false, true] {
                let view = crate::inspector::JackView::new(signal, patched, raised);
                let want = if raised && role == kudelma_style::SignalRole::Phase {
                    style.roles.phase_text
                } else {
                    style.signal(role)
                };
                assert_eq!(view.paint, want, "{signal:?}, raised {raised}");
                assert_eq!(view.colour, crate::snapshot::colour_text(want));
                let quads = super::super::rows::jack_quads(&view, ground);
                let edge = quads.first().expect("a jack paints a box");
                assert_eq!(edge.border, want, "{signal:?}, raised {raised}: its edge");
                if patched {
                    assert_eq!(edge.fill, want, "{signal:?}: filled when patched");
                }
                // Phase's hand: its colour on a hollow ring, the ground
                // through a filled one.
                for quad in &quads[1..] {
                    assert_eq!(quad.fill, if patched { ground } else { want }, "{signal:?}: the hand");
                }
                let ratio = contrast_ratio(want, ground);
                assert!(ratio >= 3.0, "{signal:?} on {ground:?}: {ratio:.2}");
            }
        }
    }
}

/// An unplugged phase input says what plays in the module's mode, and a
/// cable says it drives the module in every mode, while what the
/// cable leaves unused says so (ADR-0066). The inspector, the port's
/// hover text, and the screen reader say the same, and follow a plug and
/// a pull.
#[test]
fn a_phase_input_says_what_plays_with_and_without_a_cable() {
    let mut ui = Ui::open("subtractive.ron");
    let (lfo, clock) = {
        let app = ui.app_mut();
        let lfo = app.session.controller.add_module(&lfo::LFO).unwrap();
        let clock = app.session.controller.add_module(&clock::CLOCK).unwrap();
        app.session.positions.insert(lfo.0, (900.0, 600.0));
        app.session.positions.insert(clock.0, (600.0, 600.0));
        app.commit();
        (lfo, clock)
    };
    let free = "Not connected, runs at its own rate";
    assert_eq!(
        port_said(&mut ui, lfo.0, "phase"),
        (format!("{free}."), format!("Phase input. {free}."), free.to_string())
    );
    assert_eq!(
        param_unused(&mut ui, lfo.0, "rate_mode"),
        (None, "Rate mode".to_string())
    );

    ui.app_mut()
        .session
        .controller
        .connect_ports(clock, output!(clock::CLOCK, "phase"), lfo, input!(lfo::LFO, "phase"))
        .unwrap();
    ui.app_mut().commit();
    let (line, hover, spoken) = port_said(&mut ui, lfo.0, "phase");
    let drives = ", drives the module in every mode";
    assert!(line.ends_with(&format!("{drives}.")), "{line}");
    assert_eq!(hover, format!("Phase input. Connected{drives}."));
    assert!(spoken.ends_with(drives), "{spoken}");
    let unused = "Not used while a phase cable is connected";
    for param in ["rate_mode", "rate", "time", "note"] {
        let (shown, spoken) = param_unused(&mut ui, lfo.0, param);
        assert_eq!(shown.as_deref(), Some(unused), "{param}");
        assert!(spoken.ends_with(&format!(", {unused}")), "{spoken}");
    }
    assert_eq!(param_unused(&mut ui, lfo.0, "shape").0, None, "the shape still acts");

    let cable = ui
        .app()
        .session
        .controller
        .graph()
        .source_of(kudelma_core::InputRef { module: lfo, port: 0 });
    assert!(cable.is_some());
    ui.app_mut()
        .session
        .controller
        .disconnect(kudelma_core::InputRef { module: lfo, port: 0 })
        .unwrap();
    ui.app_mut().commit();
    assert_eq!(port_said(&mut ui, lfo.0, "phase").1, format!("Phase input. {free}."));
    assert_eq!(param_unused(&mut ui, lfo.0, "rate_mode").0, None, "the pull");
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

/// Euclidean rhythm's ports follow its Source as it is set on the tile,
/// which rebuilds no panel (`mode_key`), and a phase cable leaves its
/// clock and reset unused (ADR-0066).
#[test]
fn euclids_ports_follow_its_source_and_a_phase_cable() {
    let mut ui = Ui::open("subtractive.ron");
    let (euclid, clock) = {
        let app = ui.app_mut();
        let euclid = app.session.controller.add_module(&gate::EUCLID).unwrap();
        let clock = app.session.controller.add_module(&clock::CLOCK).unwrap();
        app.session.positions.insert(euclid.0, (900.0, 600.0));
        app.session.positions.insert(clock.0, (600.0, 600.0));
        app.commit();
        (euclid, clock)
    };
    let source = param!(gate::EUCLID, "source").index();
    assert_eq!(
        port_said(&mut ui, euclid.0, "phase").1,
        "Phase input. Not connected, reads bar phase."
    );
    ui.app_mut().set_param(euclid.0, source, 1.0);
    ui.redraw();
    let steps = "Not connected, steps on each clock, or follows the song without one";
    assert_eq!(
        port_said(&mut ui, euclid.0, "phase"),
        (format!("{steps}."), format!("Phase input. {steps}."), steps.to_string())
    );

    ui.app_mut()
        .session
        .controller
        .connect_ports(
            clock,
            output!(clock::CLOCK, "phase"),
            euclid,
            input!(gate::EUCLID, "phase"),
        )
        .unwrap();
    ui.app_mut().commit();
    let unused = "Not used while a phase cable is connected";
    for input in ["clock", "reset"] {
        let (line, hover, spoken) = port_said(&mut ui, euclid.0, input);
        assert!(line.ends_with(&format!(". {unused}.")), "{line}");
        assert!(hover.ends_with(&format!(". {unused}.")), "{hover}");
        assert!(spoken.ends_with(&format!(". {unused}")), "{spoken}");
    }
    assert_eq!(param_unused(&mut ui, euclid.0, "source").0.as_deref(), Some(unused));
}
