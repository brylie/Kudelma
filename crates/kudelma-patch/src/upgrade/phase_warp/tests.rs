//! Phase Warp patches as 0.1.0 saved them, compared by what they play.

use crate::{Patch, PatchData};
use kudelma_core::{EngineConfig, OutputSafety, SavedValue};
use kudelma_dsp::phase::warp;

/// What an old shape plays for a phase and an amount.
type Played = fn(f32, f32) -> f32;

/// The three old shapes: the name in a file, and what each plays. Kudelma
/// 0.1.0 played these functions.
const SHAPES: [(&str, Played); 3] = [("Bend", warp::bend), ("S-curve", warp::s_curve), ("Skew", warp::skew)];

/// A patch of 0.1.0 with a Phase Warp that has `params`. Its phase is on the
/// left and the phase that goes into it on the right. `more` is the rest of
/// the file.
fn old(params: &str, more: &str) -> Patch {
    let text = format!(
        r#"Patch(
            version: 1,
            metadata: Metadata(name: "Old Warp"),
            modules: [
                PatchModule(id: 1, kind: "core.phase.generator@1"),
                PatchModule(id: 2, kind: "core.phase.warp@1", label: Some("Wobble"), params: {{{params}}}),
                PatchModule(id: 3, kind: "core.mix.stereo-join@1"),
                PatchModule(id: 4, kind: "core.io.audio-out@1"),
                PatchModule(id: 5, kind: "core.math.constant@1", params: {{"value": 0.0}}),
            ],
            cables: [
                PatchCable(from: (1, "phase"), to: (2, "phase")),
                PatchCable(from: (2, "phase"), to: (3, "left")),
                PatchCable(from: (1, "phase"), to: (3, "right")),
                PatchCable(from: (3, "out"), to: (4, "in")),
            ],
            {more}
        )"#
    );
    Patch::from_ron(&text).expect("a patch")
}

/// A tenth of a second of `patch`: pairs of the phase that goes in and the
/// one that goes out.
fn played(patch: &Patch) -> Vec<(f32, f32)> {
    let config = EngineConfig {
        output_safety: OutputSafety::Off,
        ..EngineConfig::default()
    };
    let mut prepared = patch
        .clone()
        .prepare(kudelma_modules::registry(), config, None)
        .expect("it loads");
    let mut found = Vec::new();
    for block in 0..40 {
        let (mut left, mut right) = ([0.0; 128], [0.0; 128]);
        prepared.parts.engine.process(&mut left, &mut right);
        // The engine fades in at first.
        if block >= 8 {
            found.extend(right.into_iter().zip(left));
        }
    }
    assert!(found.iter().any(|(phase, _)| *phase > 0.9), "the phase runs");
    found
}

/// The largest distance between what `patch` plays and what `shape` played at
/// `amount`.
fn distance(patch: &Patch, shape: Played, amount: f32) -> f32 {
    let far = |(phase, out): (f32, f32)| (out - shape(phase, amount)).abs();
    played(patch).into_iter().map(far).fold(0.0, f32::max)
}

/// The notes of `patch`, as the player reads them.
fn notes(patch: &Patch) -> Vec<String> {
    let notes = patch.upgraded.as_ref().expect("it was updated");
    notes.iter().map(ToString::to_string).collect()
}

/// The number that the first Phase Warp of `patch` has for Amount.
fn amount_of(patch: &Patch) -> Option<f32> {
    let warp = patch.modules.iter().find(|module| module.id == 2)?;
    warp.params.get("amount").and_then(SavedValue::number)
}

/// Each old shape at each amount plays the same phase as in 0.1.0. Only the
/// last rounding of an `f32` may differ.
#[test]
fn a_still_shape_plays_as_it_did() {
    for (name, shape) in SHAPES {
        for amount in [-1.0, -0.5, -0.2, 0.0, 0.3, 0.7, 1.0] {
            let patch = old(&format!("\"shape\": \"{name}\", \"amount\": {amount:?}"), "");
            let far = distance(&patch, shape, amount);
            assert!(far <= 1e-6, "{name} at {amount} is {far} away");
            assert_eq!(notes(&patch), [""; 0], "it sounds the same");
            assert_eq!(amount_of(&patch), Some(1.0));
            assert!(!patch.modules[1].params.contains_key("shape"));
        }
    }
}

/// What a file leaves out had the old default: Bend, at an amount of 0. The
/// new module's own curve is bent, so the straight line is written.
#[test]
fn what_is_left_out_had_the_old_default() {
    assert!(distance(&old("", ""), warp::bend, 0.0) <= 1e-6);
    assert!(distance(&old("\"amount\": 0.6", ""), warp::bend, 0.6) <= 1e-6);
    let numbered = old("\"shape\": 2, \"amount\": 0.6", "");
    assert!(distance(&numbered, warp::skew, 0.6) <= 1e-6, "a place in the list");
}

/// The patch saves in the new form, and a second read changes nothing.
#[test]
fn a_saved_patch_is_not_changed_again() {
    let text = old("\"shape\": \"S-curve\", \"amount\": 0.3", "").to_ron().unwrap();
    let again = Patch::from_ron(&text).unwrap();
    assert_eq!(again.upgraded, None);
    assert!(distance(&again, warp::s_curve, 0.3) <= 1e-6);
}

/// A module with a curve is new already.
#[test]
fn a_module_with_a_curve_stays() {
    let text = "Patch(version: 1, modules: [PatchModule(id: 2, kind: \"core.phase.warp@1\", \
                params: {\"amount\": 0.5}, data: {\"curve\": Curve(points: [(0.0, 0.0, 0.2), (1.0, 1.0, 0.0)])})])";
    let patch = Patch::from_ron(text).unwrap();
    assert_eq!(patch.upgraded, None);
    assert_eq!(amount_of(&patch), Some(0.5));
}

/// An assignment, or a MIDI mapping, on Amount.
const MOVERS: [&str; 2] = [
    "modulation: [PatchModulation(source: (5, \"out\"), target: (2, \"amount\"), depth: 0.5)]",
    "midi: [(target: (2, \"amount\"), channel: 0, controller: 3)]",
];

/// Something moves Amount: it stays, as does the value it moves round, and the
/// curve is the whole shape. At any Amount on the way the phase is within a
/// named distance of the old one. An S-curve keeps to the side of 0 that its
/// Amount is on.
#[test]
fn a_moved_amount_plays_near_what_it_did() {
    let sides: [(usize, f32, &[f32], f32); 4] = [
        (0, 0.2, &[-1.0, -0.6, -0.2, 0.0, 0.2, 0.6, 1.0], 0.09),
        (1, 0.2, &[0.0, 0.2, 0.6, 1.0], 0.05),
        (1, -0.2, &[0.0, -0.2, -0.6, -1.0], 0.05),
        (2, 0.2, &[-1.0, -0.7, -0.2, 0.0, 0.2, 0.7, 1.0], 0.21),
    ];
    for mover in MOVERS {
        for (shape, saved, amounts, limit) in sides {
            let (name, shape) = SHAPES[shape];
            let mut patch = old(&format!("\"shape\": \"{name}\", \"amount\": {saved:?}"), mover);
            assert_eq!(amount_of(&patch), Some(saved));
            assert_eq!(patch.modulation.len() + patch.midi.len(), 1, "what moves it stays");
            let little = if name == "Bend" { "a little " } else { "" };
            let told =
                format!("Phase Warp \"Wobble\" may sound {little}different, because something moves its Amount.");
            assert_eq!(notes(&patch), [told]);
            for &amount in amounts {
                patch.modules[1].params.insert("amount".to_string(), amount.into());
                let far = distance(&patch, shape, amount);
                assert!(far <= limit, "{name} at {amount} is {far} away");
                assert!(
                    far <= 1e-6 || (amount != 0.0 && amount.abs() < 1.0),
                    "{name} is exact at the ends"
                );
            }
        }
    }
}

/// A moved Amount that the file leaves out was 0. The new default is 1, so 0
/// is written.
#[test]
fn a_moved_amount_that_is_left_out_is_written() {
    assert_eq!(amount_of(&old("", MOVERS[0])), Some(0.0));
}

/// An assignment on Shape goes, and the player is told.
#[test]
fn what_moved_the_shape_goes() {
    let patch = old(
        "\"amount\": 0.4",
        "modulation: [PatchModulation(source: (5, \"out\"), target: (2, \"shape\"), depth: 0.5)]",
    );
    assert!(patch.modulation.is_empty());
    assert_eq!(
        notes(&patch),
        ["Phase Warp \"Wobble\" has no Shape setting now, so what moved it or showed it was left out."]
    );
    assert!(distance(&patch, warp::bend, 0.4) <= 1e-6);
}

/// A patch with the sub-patch `Voice`, which shows Amount and Shape of its
/// Phase Warp on a panel, once for each of `copies`.
fn voices(copies: &[&str]) -> Patch {
    let copy = |(id, params): (usize, &&str)| {
        format!(
            "PatchModule(id: {}, kind: \"core.struct.subpatch@1\", subpatch: Some(\"voice\"), params: {{{params}}})",
            id + 1
        )
    };
    let copies: Vec<String> = copies.iter().enumerate().map(copy).collect();
    let text = format!(
        "Patch(version: 1, subpatches: {{\"voice\": SubPatch(metadata: (name: \"Voice\"), \
         modules: [PatchModule(id: 7, kind: \"core.phase.warp@1\")], \
         exposed: [(name: \"Bend\", module: 7, param: \"amount\"), (name: \"Form\", module: 7, param: \"shape\")], \
         panel: Some(Panel(widgets: [Widget(kind: Knob, bind: \"Bend\"), Widget(kind: Select, bind: \"Form\")])))}}, \
         modules: [{}])",
        copies.join(", ")
    );
    Patch::from_ron(&text).expect("a patch")
}

/// The first copy's Amount, the Phase Warp's own, and its curve.
fn in_voice(patch: &Patch) -> (Option<f32>, Option<f32>, PatchData) {
    let number = |value: Option<&SavedValue>| value.and_then(SavedValue::number);
    let warp = &patch.subpatches["voice"].modules[0];
    (
        number(patch.modules[0].params.get("Bend")),
        number(warp.params.get("amount")),
        warp.data["curve"].clone(),
    )
}

/// The curve with one bent line.
fn bent(bend: &str) -> PatchData {
    PatchData::from_text(&format!("Curve(points: [(0.0, 0.0, {bend}), (1.0, 1.0, 0.0)])"))
}

/// A panel's own Amount is the one that plays, so it makes the curve.
#[test]
fn an_amount_on_a_panel_makes_the_curve() {
    let patch = voices(&["\"Bend\": 0.3"]);
    assert_eq!(in_voice(&patch), (Some(1.0), Some(1.0), bent("-0.3")));
    let shown = "Phase Warp in \"Voice\" has no Shape setting now, so what moved it or showed it was left out.";
    assert_eq!(notes(&patch), [shown], "the panel showed Shape");
}

/// Copies with different values share one curve, so each keeps its Amount, and
/// one with none plays the old default. The player is told.
#[test]
fn copies_with_different_values_share_a_curve() {
    let told = "Phase Warp in \"Voice\" may sound different in some copies, because they now share one curve.";
    let patch = voices(&["\"Bend\": 0.3", ""]);
    assert_eq!(in_voice(&patch), (Some(0.3), Some(0.0), bent("-1.0")));
    assert!(patch.modules[1].params.is_empty());
    assert_eq!(notes(&patch)[1..], [told]);

    let shapes = voices(&["\"Form\": \"Bend\"", "\"Form\": \"Skew\""]);
    assert_eq!(notes(&shapes)[1..], [told]);
    assert_eq!(notes(&voices(&["", ""])).len(), 1, "copies that are the same");
}
