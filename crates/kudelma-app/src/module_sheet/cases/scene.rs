//! The cases of the Scene module (`docs/design/scene.md`, The tile), whose
//! list shows the controls of other modules, so each case holds a few.

use super::Case;
use super::Set::{Choice, Number};
use crate::App;
use crate::module_view::{MODULE, sources::FAR};
use kudelma_core::{ParamKey, SavedValue, SceneCurve, param};
use kudelma_modules::{filter, fx, level, osc, ui};
use kudelma_patch::{Patch, PatchModule, PatchScene, PatchSceneControl};

/// What a case's Scene stores, and what was done with it.
#[derive(Debug, Clone, Copy)]
pub(in crate::module_sheet) struct Stored {
    /// The name of each scene; an empty one goes by its letter.
    names: &'static [&'static str],
    /// True when a hand has turned a control since scene A arrived.
    turned: bool,
    /// What a player did, in order.
    done: &'static [Done],
    /// True with a second filter, whose two controls make seven.
    seven: bool,
    /// The cell with the keys on it, as (lane, step): a letter is in lane 0,
    /// and the icon of a line in lane 2.
    keys: Option<(usize, usize)>,
}

/// One thing that a player did with a case's Scene.
#[derive(Debug, Clone, Copy)]
enum Done {
    /// A press on the letter of this scene.
    Press(usize),
    /// A hand moved the bar to this place.
    Move(f32),
    /// A press on Pick.
    Pick,
    /// The case played on for so many seconds.
    Play(f32),
}

/// The two scenes of the specification's example.
const VERSE: Stored = Stored {
    names: &["Quiet verse", "Loud chorus"],
    turned: false,
    done: &[],
    seven: false,
    keys: None,
};

/// The Scene's cases: the states that its tile was designed in.
pub(super) const SCENE: &[Case] = &[
    Case::of("Empty", &[]).zoomed(1.0),
    Case::of("Two scenes, at rest", &[]).with_scenes(VERSE).zoomed(1.0),
    Case::of("B is pressed, and waits for the bar", &[])
        .with_scenes(Stored {
            done: &[Done::Press(1), Done::Play(0.5)],
            ..VERSE
        })
        .zoomed(1.0),
    Case::of(
        "Half way to B",
        &[
            ("morph", Number(4.0)),
            ("unit", Choice("Seconds")),
            ("start_at", Choice("Now")),
        ],
    )
    .with_scenes(Stored {
        done: &[Done::Press(1), Done::Play(2.02)],
        ..VERSE
    })
    .zoomed(1.0),
    Case::of(
        "Half way back from B to A",
        &[
            ("morph", Number(4.0)),
            ("unit", Choice("Seconds")),
            ("start_at", Choice("Now")),
        ],
    )
    .with_scenes(Stored {
        done: &[Done::Press(1), Done::Play(4.1), Done::Press(0), Done::Play(2.02)],
        ..VERSE
    })
    .zoomed(1.0),
    Case::of("A hand holds the bar between A and B", &[])
        .with_scenes(Stored {
            done: &[Done::Move(0.4), Done::Play(0.1)],
            ..VERSE
        })
        .zoomed(1.0),
    Case::of("A cable holds the bar, and C waits for an end", &[])
        .with_scenes(Stored {
            names: &["Quiet verse", "Loud chorus", "Bridge"],
            done: &[Done::Play(0.1), Done::Press(2), Done::Play(0.1)],
            ..VERSE
        })
        .holding("position", 0.4)
        .zoomed(1.0),
    Case::of(
        "The cutoff was turned, then C: from Now to C",
        &[
            ("morph", Number(4.0)),
            ("unit", Choice("Seconds")),
            ("start_at", Choice("Now")),
        ],
    )
    .with_scenes(Stored {
        names: &["Quiet verse", "Loud chorus", "Bridge"],
        turned: true,
        done: &[Done::Press(2), Done::Play(2.02)],
        ..VERSE
    })
    .zoomed(1.0),
    Case::of("One scene", &[])
        .with_scenes(Stored {
            names: &["Quiet verse"],
            ..VERSE
        })
        .zoomed(1.0),
    Case::of("The keys on the curve of the resonance", &[])
        .with_scenes(Stored {
            keys: Some((2, 1)),
            ..VERSE
        })
        .zoomed(1.0),
    Case::of("Its list is open", &[])
        .with_scenes(Stored {
            keys: Some((2, 1)),
            ..VERSE
        })
        .zoomed(1.0)
        .with_its_list(),
    Case::of("The cutoff is turned, so A has changed", &[])
        .with_scenes(Stored { turned: true, ..VERSE })
        .zoomed(1.0),
    Case::of("Pick is on", &[])
        .with_scenes(Stored {
            done: &[Done::Pick],
            ..VERSE
        })
        .zoomed(1.0),
    Case::of("Eight scenes, a long name", &[])
        .with_scenes(Stored {
            names: &[
                "The very quiet verse before the last chorus",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            ..VERSE
        })
        .zoomed(1.0),
    Case::of("Seven controls, no names, the keys on B", &[])
        .with_scenes(Stored {
            names: &["", ""],
            seven: true,
            done: &[Done::Press(1), Done::Play(0.5)],
            keys: Some((0, 1)),
            ..VERSE
        })
        .zoomed(1.0),
    Case::of("Seven controls, at rest", &[])
        .with_scenes(Stored {
            names: &["", ""],
            seven: true,
            turned: true,
            ..VERSE
        })
        .zoomed(1.0),
];

/// The curve of its own that a control of the example has: the resonance
/// starts slowly, and the reverb ends slowly.
fn own_curve(kind: &str, key: ParamKey) -> Option<String> {
    let curve = if kind == filter::SVF.id && key == param!(filter::SVF, "resonance") {
        SceneCurve::SlowStart
    } else if kind == fx::reverb::REVERB.id {
        SceneCurve::SlowEnd
    } else {
        return None;
    };
    Some(curve.name().to_owned())
}

impl Stored {
    /// Puts the controls of the example in `patch`, and what the Scene stores.
    pub(in crate::module_sheet) fn write(&self, patch: &mut Patch) {
        let number = |value: f32| SavedValue::Number(value);
        let choice = |name: &str| SavedValue::Choice(name.to_owned());
        // Each control, its value in A, and its value in every other scene.
        let controls: [(&str, ParamKey, SavedValue, SavedValue); 5] = [
            (
                filter::SVF.id,
                param!(filter::SVF, "cutoff"),
                number(420.0),
                number(3800.0),
            ),
            (
                filter::SVF.id,
                param!(filter::SVF, "resonance"),
                number(0.1),
                number(0.45),
            ),
            (
                osc::OSCILLATOR.id,
                param!(osc::OSCILLATOR, "shape"),
                choice("Triangle"),
                choice("Saw"),
            ),
            (level::AMP.id, param!(level::AMP, "gain"), number(0.3), number(1.0)),
            (
                fx::reverb::REVERB.id,
                param!(fx::reverb::REVERB, "mix"),
                number(0.45),
                number(0.15),
            ),
        ];
        let kinds = [&filter::SVF, &osc::OSCILLATOR, &level::AMP, &fx::reverb::REVERB];
        let kinds = kinds.into_iter().chain(self.seven.then_some(&filter::SVF));
        let first = 20;
        let mut held = Vec::new();
        for (id, kind) in (first..).zip(kinds) {
            let mut module = PatchModule::new(id, kind.kind());
            module.position = Some((FAR, 0.0));
            for (_, key, a, b) in controls.iter().filter(|(of, ..)| *of == kind.id) {
                module.params.insert(key.name().to_owned(), a.clone());
                let mut values = vec![b.clone(); self.names.len()];
                values[0] = a.clone();
                held.push(PatchSceneControl {
                    target: (id, key.name().to_owned()),
                    values,
                    curve: own_curve(kind.id, *key),
                    now: None,
                });
            }
            patch.modules.push(module);
        }
        if self.turned {
            let key = param!(filter::SVF, "cutoff");
            let filter = patch.modules.iter_mut().find(|module| module.id == first);
            if let Some(filter) = filter {
                filter.params.insert(key.name().to_owned(), number(900.0));
            }
        }
        patch.scenes.push(PatchScene {
            module: MODULE,
            names: self.names.iter().map(|&name| name.to_owned()).collect(),
            controls: held,
        });
    }

    /// The cell of the list with the keys on it, as (lane, step).
    pub(in crate::module_sheet) fn focused_cell(&self) -> Option<(usize, usize)> {
        self.keys
    }

    /// Does what the player of the case did.
    pub(in crate::module_sheet) fn play(&self, app: &mut App) {
        for done in self.done {
            match *done {
                Done::Press(scene) => app.press_scene(MODULE, scene),
                Done::Pick => app.press_pick(MODULE),
                Done::Move(place) => app.set_param(MODULE, param!(ui::SCENE, "position").index(), place),
                Done::Play(seconds) => app.run_engine((seconds * crate::module_sheet::SAMPLE_RATE) as usize),
            }
        }
    }
}
