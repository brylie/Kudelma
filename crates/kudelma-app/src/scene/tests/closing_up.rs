//! How a tile closes up hidden controls and resizes, and patches without overlap.

use super::*;
use kudelma_core::{output, param_index};
use kudelma_modules::{distort, env, math, midi, note, osc, test_modules};

#[test]
fn every_built_in_panel_reaches_the_canvas() {
    for d in kudelma_modules::ALL {
        let view = panel_view(d);
        assert_eq!(view.widgets.len(), d.panel.widgets.len(), "{}", d.id);
        for (w, v) in d.panel.widgets.iter().zip(&view.widgets) {
            // Sizes must agree, or hit-testing would miss the drawing.
            assert_eq!(d.widget_size(w), v.size(), "{}.{}", d.id, w.bind());
        }
    }
}

/// Envelope in AD mode hides Sustain and Release, and in AR Hold, Decay,
/// Sustain, and Loop: the tile keeps its size, and the boxes left close
/// up, centred in their row (ADR-0030). In ADSR mode all of them show
/// where they were declared.
#[test]
fn a_mode_hides_the_controls_it_does_not_use() {
    let d = &env::ENVELOPE;
    let mut values: Vec<f32> = d.params.iter().map(|p| p.default).collect();
    let adsr = panel_for(d, &values);
    assert!(adsr.widgets.iter().all(|w| !w.hidden));
    // The row the knobs are declared on.
    let row = adsr.widgets.iter().find(|w| w.hover_title() == "Attack").unwrap().y;
    let knob_row = |panel: &PanelView| -> (Vec<String>, Vec<u8>) {
        let shown: Vec<_> = panel.widgets.iter().filter(|w| w.y == row && !w.hidden).collect();
        (
            shown.iter().map(|w| w.hover_title().to_owned()).collect(),
            shown.iter().map(|w| w.x).collect(),
        )
    };
    let hidden = |panel: &PanelView| -> Vec<String> {
        panel
            .widgets
            .iter()
            .filter(|w| w.hidden)
            .map(|w| w.hover_title().to_owned())
            .collect()
    };

    values[param_index!(env::ENVELOPE, "mode")] = 1.0;
    let ad = panel_for(d, &values);
    assert_eq!((ad.width, ad.height), (adsr.width, adsr.height), "same size");
    // Fifteen units of knobs, centred in the row's twenty-one.
    assert_eq!(
        knob_row(&ad),
        (
            ["Delay", "Attack", "Hold", "Decay", "Curve"].map(String::from).to_vec(),
            vec![3, 6, 9, 12, 15]
        )
    );
    assert_eq!(hidden(&ad), ["Sustain", "Release"]);

    values[param_index!(env::ENVELOPE, "mode")] = 2.0;
    let ar = panel_for(d, &values);
    assert_eq!((ar.width, ar.height), (adsr.width, adsr.height), "same size");
    assert_eq!(
        knob_row(&ar).0,
        ["Delay", "Attack", "Release", "Curve"].map(String::from).to_vec()
    );
    assert_eq!(hidden(&ar), ["Loop", "Hold", "Decay", "Sustain"]);
    // With Loop hidden, Mode stays the face's title at its top left: the
    // face and its title band do not close up (module-faces.md, The
    // contour form).
    let mode = ar.widgets.iter().find(|w| w.hover_title() == "Mode").unwrap();
    assert_eq!((mode.x, mode.y), (0, 0));
}

/// Rows that only hidden widgets used are removed, so the panel gets
/// shorter, and widgets below them move up; the width never changes.
#[test]
fn hiding_a_whole_row_shortens_the_panel() {
    let knob = |x, y, label: &str| WidgetView {
        kind: WidgetViewKind::Knob { steps: 0 },
        x,
        y,
        label: label.into(),
        hover: HoverText::default(),
        hidden: false,
        exposed: false,
        inert: false,
        unused: None,
        given_size: None,
        takes_modulation: true,
        level: false,
        joined: None,
    };
    let mut panel = PanelView {
        width: 6,
        height: 9,
        widgets: vec![knob(0, 0, "A"), knob(0, 3, "B"), knob(3, 3, "C"), knob(0, 6, "D")],
        ..PanelView::default()
    };
    close_up(&mut panel, &[false, true, true, false]);
    assert_eq!((panel.width, panel.height), (6, 6));
    assert_eq!((panel.widgets[3].x, panel.widgets[3].y), (0, 3), "D moved up");
}

/// The Oscillator's Shape list has a row of its own: on every shape it keeps
/// its place and its size, and the tile keeps its size, while Width shows
/// only on Pulse (oscillators.md, The Oscillator).
#[test]
fn the_oscillators_shape_list_stays_where_it_is() {
    use kudelma_modules::osc::OSCILLATOR;
    let shape = kudelma_core::param_index!(OSCILLATOR, "shape");
    let on = |choice: u8| {
        let mut values: Vec<f32> = OSCILLATOR.params.iter().map(|spec| spec.default).collect();
        values[shape] = f32::from(choice);
        panel_for(&OSCILLATOR, &values)
    };
    let list = |panel: &PanelView| {
        let list = panel.widgets.iter().find(|w| w.label == "Shape").expect("the list");
        (list.x, list.y, list.kind.clone(), list.hidden)
    };
    let shown = |panel: &PanelView, label: &str| panel.widgets.iter().any(|w| w.label == label && !w.hidden);
    let pulse = on(3);
    assert!(shown(&pulse, "Width"));
    for choice in 0..3 {
        let panel = on(choice);
        assert!(!shown(&panel, "Width"), "shape {choice}");
        assert!(shown(&panel, "Tune") && shown(&panel, "Octave"), "shape {choice}");
        assert_eq!((panel.width, panel.height), (pulse.width, pulse.height));
        assert_eq!(list(&panel), list(&pulse), "shape {choice}");
    }
}

/// A row moved half a unit right keeps its shift when the rows above it
/// close up, and a row that moves up onto its old number does not gain it.
#[test]
fn a_half_unit_row_moves_up_with_its_widgets() {
    let knob = |x, y, label: &str| WidgetView {
        kind: WidgetViewKind::Knob { steps: 0 },
        x,
        y,
        label: label.into(),
        hover: HoverText::default(),
        hidden: false,
        exposed: false,
        inert: false,
        unused: None,
        given_size: None,
        takes_modulation: true,
        level: false,
        joined: None,
    };
    let mut panel = PanelView {
        width: 6,
        height: 9,
        widgets: vec![knob(0, 0, "A"), knob(0, 3, "B"), knob(0, 6, "C")],
        half_right: vec![3],
        ..PanelView::default()
    };
    close_up(&mut panel, &[true, false, false]);
    assert_eq!((panel.widgets[1].y, panel.widgets[2].y), (0, 3), "B and C moved up");
    assert_eq!(panel.half_right, [0], "B keeps its half unit, and C does not gain one");
    // A half-unit row whose widgets all hide goes with them.
    let mut panel = PanelView {
        width: 6,
        height: 6,
        widgets: vec![knob(0, 0, "A"), knob(0, 3, "B")],
        half_right: vec![3],
        ..PanelView::default()
    };
    close_up(&mut panel, &[false, true]);
    assert!(panel.half_right.is_empty());
}

/// A row that loses a widget keeps the spacing it had between its widgets,
/// so a long caption keeps the room beside it; touching widgets stay
/// touching.
#[test]
fn a_row_closes_up_keeping_its_spacing() {
    let knob = |x, y, name: &str| WidgetView {
        kind: WidgetViewKind::Knob { steps: 0 },
        x,
        y,
        label: name.into(),
        hover: HoverText::default(),
        hidden: false,
        exposed: false,
        inert: false,
        unused: None,
        given_size: None,
        takes_modulation: true,
        level: false,
        joined: None,
    };
    // A row of four knobs 1 unit apart, and one of three touching.
    let mut panel = PanelView {
        width: 16,
        height: 6,
        widgets: vec![
            knob(1, 0, "Mix"),
            knob(5, 0, "Mix"),
            knob(9, 0, "Mix"),
            knob(13, 0, "Mix"),
            knob(0, 3, "Mix"),
            knob(3, 3, "Mix"),
            knob(6, 3, "Mix"),
        ],
        ..PanelView::default()
    };
    let mut named = panel.clone();
    close_up(&mut panel, &[false, false, true, false, false, true, false]);
    let x = |i: usize| panel.widgets[i].x;
    assert_eq!((x(1) - x(0), x(3) - x(1)), (4, 4), "1 unit kept between the knobs");
    assert_eq!(x(6) - x(4), 3, "touching knobs stay touching");
    // Two long names get the room to stand centred under their knobs, where
    // the row has it.
    (named.widgets[4].label, named.widgets[6].label) = ("Gate length".into(), "Repeat velocity".into());
    named.widgets[6].x = 13;
    close_up(&mut named, &[false, false, false, false, false, true, false]);
    let apart = named.widgets[6].x - named.widgets[4].x;
    assert_eq!(apart, 6, "3 units between two long names");
}

/// A number one grid row below knobs closes up with them as one row, so a
/// hidden knob leaves no hole beside the number (panels.md, principle 7):
/// the Filter Bank's Bands when Spacing hides.
#[test]
fn a_number_beside_knobs_closes_up_with_them() {
    let widget = |kind, x, y| WidgetView {
        kind,
        x,
        y,
        label: String::new(),
        hover: HoverText::default(),
        hidden: false,
        exposed: false,
        inert: false,
        unused: None,
        given_size: None,
        takes_modulation: true,
        level: false,
        joined: None,
    };
    let knob = |x| widget(WidgetViewKind::Knob { steps: 0 }, x, 2);
    let number = widget(
        WidgetViewKind::Number {
            steps: 15,
            key_step: 0.0,
            symbol: None,
            name: kudelma_canvas::NameSide::Above,
        },
        13,
        3,
    );
    let mut panel = PanelView {
        width: 19,
        height: 5,
        widgets: vec![knob(1), knob(5), knob(9), number],
        ..PanelView::default()
    };
    close_up(&mut panel, &[false, true, false, false]);
    let x = |i: usize| panel.widgets[i].x;
    assert_eq!((x(2) - x(0), x(3) - x(2)), (4, 4), "the row keeps its 1 unit gaps");
    assert_eq!(x(0), 19 - (x(3) + 5), "the joined row is centred");
}

/// Two widgets that share a place leave no gap between them, so they do not
/// close a spaced row up to touching: the row keeps the 1 unit it had
/// (panels.md, A shared place).
#[test]
fn a_shared_place_keeps_the_rows_spacing() {
    let knob = |x, label: &str| WidgetView {
        kind: WidgetViewKind::Knob { steps: 0 },
        x,
        y: 0,
        label: label.into(),
        hover: HoverText::default(),
        hidden: false,
        exposed: false,
        inert: false,
        unused: None,
        given_size: None,
        takes_modulation: true,
        level: false,
        joined: None,
    };
    // Change and Interval share the place at 5.
    let mut panel = PanelView {
        width: 13,
        height: 3,
        widgets: vec![knob(1, "Time"), knob(5, "Change"), knob(5, "Interval"), knob(9, "Mix")],
        ..PanelView::default()
    };
    close_up(&mut panel, &[false, true, false, false]);
    let x = |i: usize| panel.widgets[i].x;
    assert_eq!((x(2) - x(0), x(3) - x(2)), (4, 4), "1 unit kept between the knobs");
}

/// The all-modules patch holds every built-in module once, and
/// lays out with no tile over another, so panel changes can be checked
/// side by side (panels.md, Panel layout).
#[test]
fn the_all_modules_patch_has_every_module_without_overlap() {
    let (_dir, path) = crate::all_modules_tests::all_modules_file();
    let app = crate::App::new(crate::Args {
        patch: Some(path),
        ..crate::tests::app_args()
    });
    let graph = app.session.controller.graph();
    let mut kinds: Vec<&str> = graph.nodes().map(|(_, node)| node.descriptor.id).collect();
    kinds.sort_unstable();
    let mut registry: Vec<&str> = kudelma_modules::registry().browsable().map(|d| d.id).collect();
    registry.sort_unstable();
    assert_eq!(kinds, registry, "every built-in module, once");
    let tiles: Vec<_> = app
        .session
        .scene
        .modules()
        .iter()
        .map(|m| (m.title.clone(), m.bounds()))
        .collect();
    for (i, (a, ra)) in tiles.iter().enumerate() {
        for (b, rb) in &tiles[i + 1..] {
            assert!(ra.intersection(*rb).is_none(), "{a} overlaps {b}");
        }
    }
}

/// The Wave Shaper's Curve row closes up and centres in every curve but
/// Harmonic, where Harmonic sits between Curve and Match, and the tile keeps
/// its size (shapers.md, Wave Shaper panel).
#[test]
fn the_shaper_closes_up_without_harmonic() {
    let d = &distort::shaper::SHAPER;
    let place = |panel: &PanelView, name: &str| {
        let i = d
            .panel
            .widgets
            .iter()
            .position(|w| w.bind() == name && w.is_control())
            .unwrap();
        let w = &panel.widgets[i];
        (w.hidden, w.x, w.y)
    };
    let mut values: Vec<f32> = d.params.iter().map(|p| p.default).collect();
    let curve = param_index!(distort::shaper::SHAPER, "curve");
    for c in 0..6 {
        values[curve] = c as f32;
        let panel = panel_for(d, &values);
        assert_eq!((panel.width, panel.height), (15, 12));
        assert!(place(&panel, "harmonic").0, "curve {c}");
        assert_eq!(place(&panel, "curve"), (false, 2, 6), "curve {c}");
        assert_eq!(place(&panel, "match"), (false, 9, 6), "curve {c}");
        assert_eq!(place(&panel, "mix"), (false, 9, 9), "curve {c}");
        assert_eq!(place(&panel, "output"), (false, 12, 9), "curve {c}");
    }
    values[curve] = 6.0;
    let panel = panel_for(d, &values);
    assert_eq!((panel.width, panel.height), (15, 12));
    assert_eq!(place(&panel, "curve"), (false, 0, 6));
    assert_eq!(place(&panel, "harmonic"), (false, 7, 6));
    assert_eq!(place(&panel, "match"), (false, 12, 6));
    assert_eq!(place(&panel, "mix"), (false, 9, 9));
    assert_eq!(place(&panel, "output"), (false, 12, 9));
}

/// A display drawn in a frame has no caption, even with no `captioned("")`,
/// because the frame fills the widget. Its hover text keeps the label.
#[test]
fn framed_displays_have_no_caption() {
    let d = &test_modules::PANEL;
    let panel = panel_view(d);
    for (widget, view) in d.panel.widgets.iter().zip(&panel.widgets) {
        if matches!(
            widget.kind,
            WidgetKind::Scope | WidgetKind::LevelHistory | WidgetKind::Spectrum | WidgetKind::XyScope { .. }
        ) {
            assert_eq!(view.label, "", "{:?}", widget.kind);
            assert!(!view.hover.description.is_empty(), "{:?}", widget.kind);
        }
    }
}

/// Count changes rebuild the offered choices without renumbering stored mode values.
#[test]
fn note_mode_choices_follow_voice_count() {
    let descriptor = &midi::NOTE_IN;
    let mut values: Vec<_> = descriptor.params.iter().map(|p| p.default).collect();
    let voices = param_index!(midi::NOTE_IN, "voices");
    let choices = |values: &[f32]| {
        let panel = panel_for(descriptor, values);
        let options = panel.widgets.iter().find_map(|widget| match &widget.kind {
            WidgetViewKind::Select { options, .. } => Some(options.clone()),
            _ => None,
        });
        options.expect("mode is a select list")
    };
    assert_eq!(choices(&values), ["Legato", "Retrigger"]);
    values[voices] = 8.0;
    assert_eq!(choices(&values), ["Oldest", "Quietest"]);
    let mode = param_index!(midi::NOTE_IN, "mode");
    assert_eq!(
        descriptor.params[mode].options.choices,
        &["Oldest", "Quietest", "Legato", "Retrigger"]
    );
}

/// A `mode` that Voices leaves with one choice hides, and shows its stored
/// choice again at one voice. The Voices box that a player drags stays where
/// it is, and so does the tile's size (panels.md, Voice-count choice
/// filtering).
#[test]
fn a_mode_with_one_choice_hides_and_voices_stays() {
    // The Keyboard has both in the inspector.
    for descriptor in [
        &note::CHORD_SEQUENCER,
        &note::ARPEGGIATOR,
        &note::HOLD,
        &note::STRUM,
        &note::REPEAT,
    ] {
        let [voices, mode] = ["voices", "mode"].map(|name| descriptor.param_index(name).expect("a source has it"));
        let mut values: Vec<_> = descriptor.params.iter().map(|p| p.default).collect();
        values[mode] = descriptor.params[mode].max;
        let mut at = |count: f32| {
            values[voices] = count;
            let panel = panel_for(descriptor, &values);
            let place = |name: &str| {
                let widget = panel
                    .widgets
                    .iter()
                    .find(|w| w.hover_title() == name)
                    .expect("a widget");
                (widget.x, widget.y, widget.size(), widget.hidden)
            };
            assert_eq!(place("Mode").3, count > 1.0, "{} at {count}", descriptor.id);
            (place("Voices"), panel.width, panel.height)
        };
        let one = at(1.0);
        for count in [2.0, 8.0, 16.0, 1.0] {
            assert_eq!(at(count), one, "{} at {count}", descriptor.id);
        }
        assert_eq!(descriptor.effective_value(mode, &values), 2.0, "Retrigger again");
    }
}

/// Every module in the registry, widened, made taller, or both, lays out
/// where the rule before the far-edge rule put it: none has two trace
/// displays, or a widget past a trace display's right edge, or a meter below
/// or beside one (panels.md, Resizable tiles).
#[test]
fn every_built_in_panel_lays_out_as_before_when_resized() {
    let kinds: Vec<&'static kudelma_core::ModuleDescriptor> = kudelma_modules::registry().browsable().collect();
    for size in [(64, 20), (20, 64), (64, 64)] {
        let (scene, ids) = resized_tiles(&kinds, size);
        for (kind, id) in kinds.iter().zip(ids) {
            let tile = scene.module(id).unwrap();
            for index in 0..tile.panel.widgets.len() {
                // A lamp column stands on its ports' rows, not on the panel
                // grid, so the grid's rule does not place it: it stays a
                // cell wide, or a key wide, beside its ports
                // (module-faces.md, The lamp column).
                let lamps = match &tile.panel.widgets[index].kind {
                    kudelma_canvas::WidgetViewKind::Face(face) => match face.archetype {
                        kudelma_canvas::Archetype::Lamps { keys, .. } => Some(keys),
                        _ => None,
                    },
                    _ => None,
                };
                // A lamp beside a jack stands on its port's row, as wide as
                // the least pointer target (module-faces.md, A lamp beside
                // one jack).
                if let kudelma_canvas::WidgetViewKind::Light { beside: Some(_), .. } = tile.panel.widgets[index].kind {
                    let rect = tile.widget_bounds(index).expect("a lamp beside a jack has bounds");
                    assert_eq!(rect.width, kudelma_canvas::TARGET, "{kind} at {size:?}");
                    continue;
                }
                // A fork stands between its ports' labels, on their rows
                // (module-faces.md, The fork form).
                if let kudelma_canvas::WidgetViewKind::Face(face) = &tile.panel.widgets[index].kind
                    && matches!(
                        face.archetype,
                        kudelma_canvas::Archetype::Fork { .. }
                            | kudelma_canvas::Archetype::Parts { .. }
                            | kudelma_canvas::Archetype::LevelCurve { .. }
                    )
                {
                    // And part cells, beside their parts' rows
                    // (module-faces.md, The part cells).
                    let rect = tile.widget_bounds(index).expect("a fork or part cells have bounds");
                    assert!(rect.width > 0.0, "{kind} at {size:?}");
                    continue;
                }
                // So does a meter in a port row (module-faces.md, The meter in
                // a port row).
                if let kudelma_canvas::WidgetViewKind::PortMeter { .. }
                | kudelma_canvas::WidgetViewKind::PartsMeter { .. } = tile.panel.widgets[index].kind
                {
                    let rect = tile.widget_bounds(index).expect("a meter in a port row has bounds");
                    assert_eq!(rect.height, kudelma_canvas::ROW, "{kind} at {size:?}");
                    continue;
                }
                // A number beside an input stands in that port's row, in the
                // outputs' half (panels.md, Beside an input).
                if let kudelma_canvas::NameSide::InPortRow(row) = tile.panel.widgets[index].kind.name_side() {
                    let rect = tile.widget_bounds(index).expect("a number in a port row has bounds");
                    let port = tile.port_row(true, row);
                    assert_eq!(rect.center_y(), port.center_y(), "{kind} at {size:?}");
                    assert!(rect.x >= port.x && rect.x + rect.width <= port.x + port.width, "{kind}");
                    continue;
                }
                if let Some(keys) = lamps {
                    let rect = tile.widget_bounds(index).expect("a lamp column has bounds");
                    let width = kudelma_canvas::lamp_cell_width(keys, &kudelma_style::DARK);
                    assert_eq!(rect.width, width, "{kind} at {size:?}");
                    continue;
                }
                assert_eq!(
                    tile.widget_bounds(index),
                    bounds_before_637(tile, index),
                    "{kind} widget {index} at {size:?}"
                );
            }
        }
    }
}

/// `test.panel` widened takes the far-edge rule's new look: its far right
/// edge is 27, where the level history and the spectrum end, so only they
/// grow wider. The scope at (0, 8) and the XY scope keep their declared
/// width, so the scope no longer grows over the select, the fader, and the
/// spectrum. Its lowest edge is 18, where the XY scope ends, so only the XY
/// scope grows taller. No two widgets overlap (panels.md, Resizable tiles).
#[test]
fn the_test_panel_widened_grows_only_its_far_edge_displays() {
    use kudelma_canvas::{GRID, WidgetViewKind};
    let (scene, ids) = resized_tiles(&[&test_modules::PANEL], (64, 64));
    let tile = scene.module(ids[0]).unwrap();
    let extra = tile.bounds().size() - tile.minimum_size();
    assert!(extra.width > 0.0 && extra.height > 0.0);
    // By its kind alone: which signal a scope shows does not matter here.
    let same = |a: &WidgetViewKind, b: &WidgetViewKind| std::mem::discriminant(a) == std::mem::discriminant(b);
    let find = |kind: WidgetViewKind| {
        let index = tile.panel.widgets.iter().position(|w| same(&w.kind, &kind)).unwrap();
        (tile.panel.widgets[index].size(), tile.widget_bounds(index).unwrap())
    };
    let declared = |(w, h): (u8, u8)| (f32::from(w) * GRID, f32::from(h) * GRID);
    for kind in [WidgetViewKind::LevelHistory, WidgetViewKind::Spectrum] {
        let (size, rect) = find(kind.clone());
        let (w, h) = declared(size);
        assert_eq!((rect.width, rect.height), (w + extra.width, h), "{kind:?} widens only");
    }
    let (size, scope) = find(WidgetViewKind::Scope {
        signal: kudelma_style::SignalRole::Audio,
    });
    assert_eq!((scope.width, scope.height), declared(size), "the scope keeps its size");
    let (size, xy) = find(WidgetViewKind::XyScope {
        signal: kudelma_style::SignalRole::Audio,
    });
    let (w, h) = declared(size);
    assert_eq!(
        (xy.width, xy.height),
        (w, h + extra.height),
        "the XY scope grows taller only"
    );

    let rects: Vec<_> = (0..tile.panel.widgets.len())
        .filter_map(|i| tile.widget_bounds(i).map(|r| (i, r)))
        .collect();
    for (n, &(i, a)) in rects.iter().enumerate() {
        for &(j, b) in &rects[n + 1..] {
            assert!(a.intersection(b).is_none(), "widgets {i} and {j} overlap");
        }
    }
}

/// No tracked patch has two tiles that overlap, at its top level or inside
/// any sub-patch, after the tiles grew: the example and test patches and
/// the built-in library (visual-system.md, Module anatomy, the criterion on overlapping tiles).
/// It covers the patches with saved positions and those the auto layout
/// places.
#[test]
fn no_tracked_patch_has_overlapping_tiles() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in [
        "patch-library/patches",
        "examples/held",
        "examples/dev",
        "crates/kudelma-app/library",
    ] {
        for entry in std::fs::read_dir(root.join(dir)).expect("a patch folder") {
            let path = entry.expect("an entry").path();
            if path.extension().is_some_and(|e| e == "ron") {
                files.push(path);
            }
        }
    }
    files.sort();
    assert!(files.len() > 10, "{files:?}");
    let mut overlaps = Vec::new();
    for file in &files {
        let mut args = crate::tests::app_args();
        args.patch = Some(file.clone());
        args.test_modules = true;
        let mut app = crate::App::new(args);
        let mut levels = vec![kudelma_patch::ModulePath::root()];
        while let Some(level) = levels.pop() {
            if !level.is_root() {
                let _ = app.send(crate::Message::OpenLevel(level.clone()));
            }
            let tiles = app.session.scene.modules();
            for (i, a) in tiles.iter().enumerate() {
                for b in &tiles[i + 1..] {
                    if a.bounds()
                        .intersection(b.bounds())
                        .is_some_and(|r| r.width > 0.0 && r.height > 0.0)
                    {
                        overlaps.push(format!(
                            "{}, level {:?}: {} overlaps {}",
                            file.display(),
                            level.0,
                            a.title,
                            b.title
                        ));
                    }
                }
                if a.hover.name.as_deref() == Some(kudelma_patch::SUBPATCH_KIND) {
                    let lid = *app
                        .session
                        .hierarchy
                        .path_of(ModuleId(a.id))
                        .0
                        .last()
                        .expect("a local id");
                    levels.push(level.child(lid));
                }
            }
        }
    }
    assert!(overlaps.is_empty(), "{}", overlaps.join("\n"));
}

/// The size `kudelma-core` gives a panel, for code that draws no widgets, is
/// the one the app's closed-up panel has, for every module at every
/// combination of its mode values.
#[test]
fn the_descriptor_gives_the_size_of_the_closed_up_panel() {
    let mut smaller = 0;
    for d in kudelma_modules::registry().iter() {
        for values in mode_values(d) {
            let panel = panel_for(d, &values);
            let size = d.panel_size(&values);
            assert_eq!(size, (panel.width, panel.height), "{} at {values:?}", d.id);
            smaller += usize::from(size != (d.panel.width, d.panel.height));
        }
    }
    assert!(smaller > 0, "some panel closes up");
}

/// A row keeps the room its layout left before a long caption: on Bars,
/// Position stands a unit clear of Hardness, and on Bells, Beats does, so
/// their names do not run together (panels.md, A shared place).
#[test]
fn a_closed_row_keeps_room_for_a_long_caption() {
    for (d, next) in [
        (&kudelma_modules::acoustic::BARS, "Position"),
        (&kudelma_modules::acoustic::BELLS, "Beats"),
    ] {
        let values: Vec<f32> = d.params.iter().map(|p| p.default).collect();
        let panel = panel_for(d, &values);
        let at = |name: &str| {
            panel
                .widgets
                .iter()
                .find(|w| w.hover_title() == name && !w.hidden)
                .unwrap()
        };
        let (hardness, after) = (at("Hardness"), at(next));
        assert_eq!(after.x, hardness.x + 4, "{}: a unit of room between the knobs", d.id);
    }
}

/// Each name on Note Repeat's last row stands centred under its own control,
/// in every pattern and time mode: a row that closes up leaves two knobs the
/// room their names need (panels.md, Panel layout, principle 5).
#[test]
fn note_repeats_names_stand_centred_under_their_knobs() {
    let d = &kudelma_modules::note::REPEAT;
    let names = ["Time", "Gate length", "Ratio", "Repeat velocity"];
    let mut seen = std::collections::BTreeSet::new();
    for values in mode_values(d) {
        let (mut scene, ids) = resized_tiles(&[d], (0, 0));
        let mut tile = scene.module(ids[0]).unwrap().clone();
        tile.panel = panel_for(d, &values);
        scene = Scene::new(vec![tile], Vec::new());
        let tile = scene.module(ids[0]).unwrap();
        kudelma_canvas::for_each_tile_text(tile, &kudelma_style::DARK, |item| {
            let kudelma_canvas::TextKind::Caption(index) = item.kind else {
                return;
            };
            let label = &tile.panel.widgets[index].label;
            if !names.contains(&label.as_str()) {
                return;
            }
            let off = item.bounds().center().x - tile.widget_bounds(index).unwrap().center().x;
            // Between two names a caption may stand a hair off to even its gaps.
            assert!(off.abs() <= 1.0, "{label} is {off} off its control at {values:?}");
            assert_eq!(item.content, label.as_str(), "cut at {values:?}");
            seen.insert(label.clone());
        });
    }
    assert_eq!(seen.len(), names.len(), "{seen:?}");
}

/// A row does not widen for a name that is only a little too long for its
/// knob: "Feedback" keeps its place beside the knobs of its group.
#[test]
fn a_row_does_not_widen_for_a_small_shift() {
    use kudelma_modules::fx::{modulated_delay::MODULATED_DELAY, phaser::PHASER};
    for d in [&PHASER, &MODULATED_DELAY] {
        for values in mode_values(d) {
            let panel = panel_for(d, &values);
            let mut knobs: Vec<_> = panel
                .widgets
                .iter()
                .filter(|w| !w.hidden && w.size() == (3, 3))
                .collect();
            knobs.sort_by_key(|w| w.x);
            let Some(place) = knobs.iter().position(|w| w.label == "Feedback") else {
                continue;
            };
            assert_eq!(knobs[place + 1].x - knobs[place].x, 3, "{} at {values:?}", d.id);
        }
    }
}

/// The Oscillator's strip and the four knobs under it show while the set Unison is above
/// 1, or while something is assigned to it, and nothing above them moves
/// (panels.md, An amount as a condition). The scene's key says when to build
/// again, and a value that only plays does not.
#[test]
fn the_copies_show_while_unison_is_in_use() {
    let d = &osc::OSCILLATOR;
    let mut parts = kudelma_core::create_engine(kudelma_modules::registry(), kudelma_core::EngineConfig::default());
    let c = &mut parts.controller;
    let id = c.add_module(d).unwrap();
    let source = c.add_module(&math::CONSTANT).unwrap();
    c.commit().unwrap();
    // The panel's height, how many of the strip and its knobs show, and the places of the
    // widgets over them.
    let look = |c: &Controller| {
        let panel = panel_for(d, &c.graph().shown_params(id));
        let shown = panel.widgets[6..].iter().filter(|w| !w.hidden).count();
        let above: Vec<_> = panel.widgets[..6].iter().map(|w| (w.x, w.y)).collect();
        ((panel.height, shown), above)
    };
    let (closed, open) = ((10, 0), (18, 5));
    let (first, places) = look(c);
    assert_eq!(first, closed);
    let key = mode_key(c);

    let unison = param!(osc::OSCILLATOR, "unison");
    c.set(id, unison, 1.1).unwrap();
    assert_eq!(look(c), (open, places.clone()));
    assert_ne!(mode_key(c), key);
    c.set(id, unison, 1.0).unwrap();
    assert_eq!(look(c).0, closed);

    let assigned = c
        .assign(source, output!(math::CONSTANT, "out"), id, unison, 0.2)
        .unwrap();
    assert_eq!(look(c).0, open);
    assert_ne!(mode_key(c), key);
    let index = param_index!(osc::OSCILLATOR, "unison");
    assert_eq!(c.graph().node(id).unwrap().params[index], 1.0, "the set value stays");
    c.remove_assignment(assigned).unwrap();
    assert_eq!(look(c).0, closed);

    let knob = kudelma_core::MidiControl {
        channel: 0,
        controller: 21,
    };
    c.map_midi(knob, id, index).unwrap();
    assert_eq!(look(c).0, open);
    c.unmap_midi(id, index).unwrap();
    assert_eq!(look(c).0, closed);
    assert_eq!(mode_key(c), key);
}
