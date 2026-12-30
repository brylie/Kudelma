//! The Escape-Time Fractal's step, on patches of before it.

use crate::Patch;

/// X and Y of the fractal of a patch whose fractal has `params`.
fn place(head: &str, params: &str) -> [Option<f64>; 2] {
    let patch = Patch::from_ron(&format!(
        "Patch(version: 1, {head} modules: [(id: 1, kind: \"core.pattern.escape-time@1\", params: {{{params}}})])"
    ))
    .expect("it reads");
    ["x", "y"].map(|name| {
        let value = patch.modules[0].params.get(name)?;
        value.number().map(f64::from)
    })
}

/// A fractal that a file saved with no place of its own was in the middle, so
/// it stays there and keeps its sound. A place that the file has stays, and so
/// does a new fractal's.
#[test]
fn a_saved_fractal_keeps_its_place() {
    assert_eq!(place("", ""), [Some(0.0); 2]);
    assert_eq!(place("", "\"x\": 0.5"), [Some(0.5), Some(0.0)]);
    assert_eq!(place("upgrades: 10,", ""), [None; 2], "a new one has the default");
}

/// A patch that has had the nine steps before this one still gets it.
#[test]
fn a_patch_with_the_steps_before_it_gets_this_one() {
    assert_eq!(place("upgrades: 9,", ""), [Some(0.0); 2]);
}
