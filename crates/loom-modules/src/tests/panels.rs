//! Checks over every built-in module's ports and panel.

use super::*;

/// Unipolar modulation outputs declare their range explicitly.
#[test]
fn envelope_and_velocity_are_unipolar() {
    for port in [&crate::env::ENVELOPE.outputs[0], &crate::midi::NOTE_IN.outputs[2]] {
        assert_eq!(port.range, loom_core::PortRange::Span(0.0, 1.0));
        assert_eq!(port.polarity(), loom_core::Polarity::Unipolar);
    }
}

#[test]
fn all_modules_register() {
    assert_eq!(crate::registry().len(), crate::ALL.len());
}

#[test]
fn panels_follow_the_spec() {
    // docs/design/panels.md, Module panels on tiles: a knob for every
    // parameter except these, and lights on MIDI Note and Envelope. Button's
    // `on` is the button itself. Its `mode` stays in the inspector.
    let inspector_only = INSPECTOR_ONLY;
    for descriptor in crate::ALL {
        // The modules the editor and the flattener add have no panel: they
        // are never on the canvas (sub-patches.md, The modules the
        // flattener adds).
        if crate::INTERNAL.iter().any(|d| std::ptr::eq(*d, *descriptor)) {
            assert!(descriptor.panel.widgets.is_empty(), "{}", descriptor.id);
            continue;
        }
        let panel = &descriptor.panel;
        for param in descriptor.params {
            let widget = panel.widgets.iter().find(|w| w.binds(param.name));
            if descriptor.id == "loom.control.button" && param.name == "on" {
                assert!(
                    matches!(
                        widget.map(|w| w.kind),
                        Some(loom_core::WidgetKind::Button {
                            mode: "mode",
                            hold: "hold"
                        })
                    ),
                    "button.on"
                );
                continue;
            }
            // A transient parameter is reached through its widget only
            // (transient-params.md): Button's `hold` is the button.
            if param.is_transient() {
                continue;
            }
            // The scope's `auto` is a toggle (panels.md, Scope module).
            if descriptor.id == "loom.display.scope" && param.name == "auto" {
                assert_eq!(
                    widget.map(|w| w.kind),
                    Some(loom_core::WidgetKind::Toggle),
                    "scope.auto"
                );
                continue;
            }
            // The amplifier's response is a list, not a knob.
            if descriptor.id == "loom.level.amplifier" && param.name == "response" {
                assert!(
                    matches!(widget.map(|w| w.kind), Some(loom_core::WidgetKind::Select)),
                    "amp.response"
                );
                continue;
            }
            // Convert's mode is a list, not a knob.
            if descriptor.id == "loom.math.convert" && param.name == "mode" {
                assert!(
                    matches!(widget.map(|w| w.kind), Some(loom_core::WidgetKind::Select)),
                    "convert.mode"
                );
                continue;
            }
            // The State Machine's moves are a table in the inspector
            // (logic-and-gate-tools.md, State Machine, Panel).
            if descriptor.id == "loom.logic.state-machine" && param.name != "states" {
                assert!(widget.is_none(), "{}.{}", descriptor.id, param.name);
                continue;
            }
            // Choice controls that stand in for a knob on these modules.
            let non_knob = NON_KNOB;
            if non_knob.contains(&(descriptor.id, param.name)) {
                assert!(
                    matches!(
                        widget.map(|w| w.kind),
                        Some(loom_core::WidgetKind::Toggle | loom_core::WidgetKind::Select)
                    ),
                    "{}.{}",
                    descriptor.id,
                    param.name
                );
                continue;
            }
            // The controls that panel-widgets.md, Which modules use which
            // widget, moves off a knob.
            use loom_core::WidgetKind::{Fader, Number, Range};
            let moved = match (descriptor.id, param.name) {
                ("loom.io.midi-note", "voices")
                | ("loom.note.chord", "voices" | "division" | "steps" | "inversion" | "spread")
                | ("loom.distort.shaper", "harmonic")
                | ("loom.voice.assign", "voices" | "unison")
                | ("loom.clock.transport", "tempo")
                | ("loom.gate.euclidean", "steps" | "hits" | "rotation")
                | ("loom.io.midi-controller", "controller" | "channel")
                | ("loom.mod.lfo", "cycles")
                | ("loom.mod.fractal-noise", "layers")
                | ("loom.route.selector" | "loom.route.distributor", "count")
                | ("loom.logic.value-stack", "size")
                | ("loom.logic.to-bits" | "loom.logic.from-bits", "bits")
                | ("loom.pitch.scale", "scales")
                | ("loom.clock.divide", "division" | "offset")
                | ("loom.clock.counter", "steps")
                | ("loom.gate.step-select", "steps")
                | ("loom.logic.shift-register", "length")
                | ("loom.logic.state-machine", "states")
                | ("loom.gate.repeater", "count")
                | ("loom.phase.ratio", "multiply" | "divide")
                | ("loom.phase.split", "parts")
                | ("loom.clock.quantise", "steps")
                | ("loom.phase.span", "bars")
                | ("loom.voice.split", "first")
                | ("loom.fx.delay", "taps")
                | ("loom.filter.bank", "bands")
                | ("loom.fx.subharmonic", "division")
                | ("loom.pitch.math", "scale_steps" | "octave" | "semitones" | "ratio_top" | "ratio_bottom")
                | ("loom.note.variation", "scale_steps" | "seed")
                | ("loom.note.strum", "voices" | "seed")
                | ("loom.note.hold", "voices")
                | ("loom.note.arpeggiator", "division" | "octaves" | "voices" | "seed")
                | ("loom.note.repeat", "repeats" | "scale_steps" | "voices") => Some(Number),
                ("loom.mix.mixer" | "loom.mix.stereo", "level1" | "level2" | "level3" | "level4") => {
                    Some(Fader { vertical: true })
                }
                ("loom.mix.crossfade", "mix") => Some(Fader { vertical: false }),
                ("loom.mod.random" | "loom.level.clamp", "low" | "high") => Some(Range {
                    high: "high",
                    vertical: false,
                }),
                ("loom.note.filter", "lowest_note" | "highest_note") => Some(Range {
                    high: "highest_note",
                    vertical: false,
                }),
                ("loom.note.filter", "lowest_velocity" | "highest_velocity") => Some(Range {
                    high: "highest_velocity",
                    vertical: false,
                }),
                _ => None,
            };
            if let Some(kind) = moved {
                assert_eq!(widget.map(|w| w.kind), Some(kind), "{}.{}", descriptor.id, param.name);
                continue;
            }
            let knob = widget.is_some_and(|w| w.kind == loom_core::WidgetKind::Knob);
            let expected = !inspector_only.contains(&(descriptor.id, param.name));
            assert_eq!(knob, expected, "{}.{}", descriptor.id, param.name);
        }
        let lights: Vec<&str> = panel
            .widgets
            .iter()
            .filter(|w| w.kind == loom_core::WidgetKind::Light)
            .map(|w| w.bind())
            .collect();
        let expected: &[&str] = match descriptor.id {
            "loom.io.midi-note" | "loom.voice.assign" | "loom.note.chord" | "loom.note.arpeggiator" => &["gate"],
            "loom.io.audio-in" => &["active"],
            "loom.mod.envelope" => &["level"],
            "loom.logic.memory" => &["state"],
            // Trigger lights (panels.md, Lights for one-sample triggers).
            // Phase Trigger's face has the lamp instead (module-faces.md,
            // Which phase ring is which; #947 plan, question 12).
            "loom.clock.divide" | "loom.phase.span" => &["fired"],
            "loom.clock.quantise" => &["waiting", "fired"],
            "loom.clock.start-reset" => &["started", "stopped", "reset"],
            "loom.clock.clock" => &["fired", "fired2", "fired3", "fired4"],
            "loom.clock.transport" => &["beat"],
            "loom.phase.from-clock" => &["running"],
            "loom.clock.counter" => &["wrapped"],
            "loom.gate.shaper" | "loom.mod.envelope-follower" => &["gate"],
            "loom.gate.repeater" => &["fired"],
            "loom.logic.state-machine" => &["changed"],
            "loom.phase.coupled" => &["fired1", "fired2", "fired3", "fired4"],
            "loom.phys.bounce" => &["landed"],
            _ => &[],
        };
        assert_eq!(lights, expected, "{}", descriptor.id);
        let meters: Vec<&str> = panel
            .widgets
            .iter()
            .filter(|w| w.kind == loom_core::WidgetKind::Meter)
            .map(|w| w.bind())
            .collect();
        let expected: &[&str] = match descriptor.id {
            "loom.display.meter" => &["out"],
            "loom.fx.dynamics" => &["reduction"],
            "loom.mod.envelope-follower" => &["out"],
            _ => &[],
        };
        assert_eq!(meters, expected, "{}", descriptor.id);
        let scopes: Vec<&str> = panel
            .widgets
            .iter()
            .filter(|w| w.kind == loom_core::WidgetKind::Scope)
            .map(|w| w.bind())
            .collect();
        let expected: &[&str] = if descriptor.id == "loom.display.scope" {
            &["out"]
        } else {
            &[]
        };
        assert_eq!(scopes, expected, "{}", descriptor.id);
    }
}

/// Every built-in panel reads top to bottom as view, then choices, then
/// continuous controls (panels.md, Panel layout, principles 1 to 3): no
/// result view starts below a choice or knob, and no choice starts
/// below a knob.
#[test]
fn panels_put_the_view_first_then_choices_then_knobs() {
    use loom_core::WidgetKind as K;
    let rank = |kind: &K| match kind {
        K::Shape { .. } | K::Scope | K::Meter => Some(0),
        K::Segmented { .. } | K::Select | K::Radio => Some(1),
        K::Knob => Some(2),
        _ => None,
    };
    for d in crate::registry().iter() {
        let ranked: Vec<_> = d
            .panel
            .widgets
            .iter()
            .filter_map(|w| rank(&w.kind).map(|r| (r, w.y, w.bind())))
            .collect();
        for &(ra, ya, a) in &ranked {
            for &(rb, yb, b) in &ranked {
                assert!(
                    !(ra < rb && ya > yb),
                    "{}: `{a}` sits below `{b}`, which should come after it",
                    d.id
                );
            }
        }
    }
}

/// Every named choice a built-in tile shows is a select list, or a toggle
/// when its names are exactly Off and On. The four knobs are the ones the
/// spec names, with their reasons (panels.md, Panel layout, principle 6).
/// Every toggle and button holds a parameter named Off and On, so the
/// inspector shows it as a switch (module audit A-21).
#[test]
fn every_named_choice_is_a_list_or_a_toggle() {
    use loom_core::WidgetKind as K;
    let mut knobs = Vec::new();
    let mut lists = 0;
    // The on and off parameters of module audit A-21: each keeps a Toggle
    // or a Button on its tile.
    let mut switches = SWITCHES.to_vec();
    for d in crate::registry().iter() {
        for w in d.panel.widgets {
            assert!(
                !matches!(w.kind, K::Radio | K::Segmented { .. }),
                "{}: `{}` shows every choice at once",
                d.id,
                w.bind()
            );
            let Some(param) = d.param_index(w.bind()).map(|index| &d.params[index]) else {
                continue;
            };
            if !w.is_control() {
                continue;
            }
            if matches!(w.kind, K::Toggle | K::Button { .. }) {
                // A transient one on a Button is a press, not a state
                // (panels.md, Choice names).
                let press = param.options.transient && matches!(w.kind, K::Button { .. });
                assert!(
                    param.is_off_on() || press,
                    "{}.{} is not named Off and On",
                    d.id,
                    param.name
                );
                switches.retain(|&(id, name)| (id, name) != (d.id, param.name));
                continue;
            }
            if param.options.choices.is_empty() {
                continue;
            }
            match w.kind {
                K::Select => lists += 1,
                K::Knob => knobs.push((d.id, param.name)),
                _ => panic!("{}.{} is a {:?}", d.id, param.name, w.kind),
            }
        }
    }
    knobs.sort_unstable();
    assert_eq!(
        knobs,
        [
            ("loom.clock.clock", "note"),
            ("loom.clock.clock", "ratio2"),
            ("loom.clock.clock", "ratio3"),
            ("loom.clock.clock", "ratio4"),
            ("loom.clock.transport", "beat_unit"),
            ("loom.gate.repeater", "note"),
            ("loom.gate.shaper", "delay_note"),
            ("loom.gate.shaper", "note"),
            ("loom.note.hold", "note"),
            ("loom.note.repeat", "note"),
        ]
    );
    assert!(lists >= 24, "{lists} lists");
    assert!(
        switches.is_empty(),
        "not a Toggle or a Button on the tile: {switches:?}"
    );
}

/// No built-in panel is more than one grid unit wider than its widest
/// row of widgets needs (principle 7: no empty quarters).
#[test]
fn panels_are_no_wider_than_their_rows() {
    for d in crate::registry().iter() {
        let widest = d
            .panel
            .widgets
            .iter()
            .map(|w| w.x + d.widget_size(w).0)
            .max()
            .unwrap_or(0);
        assert!(
            d.panel.width <= widest + 1 || d.panel.widgets.is_empty(),
            "{}: the panel is {} wide, its widest row {widest}",
            d.id,
            d.panel.width
        );
    }
}

/// "Which one of N" is a phase from 0 to 1 on both sides: Scale and
/// Tuning's `scale` output and the `select` inputs it can drive (module
/// audit A-12).
#[test]
fn which_one_of_n_is_a_phase() {
    let span = loom_core::PortRange::Span(0.0, 1.0);
    let selector = &crate::route::SELECTOR;
    let scale = &crate::pitch::SCALE;
    assert_eq!(selector.inputs[selector.input_index("select").unwrap()].range, span);
    assert_eq!(scale.inputs[scale.input_index("select").unwrap()].range, span);
    assert_eq!(scale.outputs[scale.output_index("scale").unwrap()].range, span);
}

/// Every parameter of a role is filled by at least one module that fills
/// the role, so a slot never offers a control that no choice has (module
/// audit A-10). A role that no built module fills yet is skipped: its
/// parameters wait for the module its spec names.
#[test]
fn every_role_parameter_has_a_module_behind_it() {
    let mut missing = Vec::new();
    for role in loom_core::roles::ALL {
        let fillers: Vec<_> = crate::ALL
            .iter()
            .filter(|d| d.id.starts_with("loom."))
            .flat_map(|d| {
                d.roles
                    .iter()
                    .filter(|f| std::ptr::eq(f.role, *role))
                    .map(move |f| (d, f))
            })
            .collect();
        if fillers.is_empty() {
            continue;
        }
        for param in role.params {
            let filled = fillers
                .iter()
                .any(|(d, f)| d.param_index(&f.own_param(param.name)).is_some());
            if !filled {
                missing.push(format!("{} {}", role.id, param.name));
            }
        }
    }
    assert!(missing.is_empty(), "role parameters no module fills: {missing:?}");
}

/// An on and off parameter is a choice named Off and On, so the inspector
/// shows a switch and the help page names the two values (module audit
/// A-21, panels.md, Choice names). A transient one is a momentary button,
/// not a state, and stays a plain number.
#[test]
fn on_and_off_parameters_are_named() {
    let mut unnamed = Vec::new();
    for descriptor in crate::ALL.iter().filter(|d| d.id.starts_with("loom.")) {
        for param in descriptor.params {
            let off_on = param.options.integer && param.min == 0.0 && param.max == 1.0;
            if off_on && !param.options.transient && param.options.choices.is_empty() {
                unnamed.push(format!("{} {}", descriptor.id, param.name));
            }
        }
    }
    assert!(unnamed.is_empty(), "on and off parameters with no names: {unnamed:?}");
}

/// A count of things is a Number on the tile, never a Knob (module audit
/// A-30): a whole number with no unit and no choice names. A whole number
/// with a unit, such as Octave, is an amount and may be a knob. The
/// exception is the one panels.md, principle 11, names.
#[test]
fn counts_are_numbers_on_the_tile() {
    let exceptions = [("loom.clock.transport", "beats")];
    let mut knobs = Vec::new();
    for descriptor in crate::ALL.iter().filter(|d| d.id.starts_with("loom.")) {
        for widget in descriptor.panel.widgets {
            if widget.kind != loom_core::WidgetKind::Knob {
                continue;
            }
            for name in widget.params() {
                let Some(index) = descriptor.param_index(name) else {
                    continue;
                };
                let param = &descriptor.params[index];
                if param.options.integer
                    && param.unit.is_empty()
                    && param.options.choices.is_empty()
                    && !exceptions.contains(&(descriptor.id, param.name))
                {
                    knobs.push(format!("{} {}", descriptor.id, param.name));
                }
            }
        }
    }
    assert!(knobs.is_empty(), "counts shown as knobs: {knobs:?}");
}
