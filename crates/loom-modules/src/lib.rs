//! Built-in DSP modules for LoomDSP.
//!
//! The Phase 0 set is small on purpose: enough to build a playable synth from
//! primitives and to test feedback loops. Each module follows the same rules
//! as third-party modules (FR-SDK-01).
//!
//! Module IDs are stable. Never rename a released ID, port, or parameter.
//! Add a new version instead.

#![warn(missing_docs)]

use loom_core::{LoomError, ModuleDescriptor, Registry};
use std::sync::Arc;

mod cached;
pub mod clock;
pub mod display;
pub mod distort;
pub mod dynamics;
pub mod env;
pub mod eq;
mod fade;
pub mod filter;
pub mod fx;
pub mod gate;
pub mod io;
pub mod level;
pub mod lfo;
pub mod logic;
pub mod math;
pub mod midi;
pub mod mix;
pub mod note;
pub mod osc;
mod own_phase;
pub mod phase;
pub mod phys;
pub mod pitch;
pub mod rand;
pub mod route;
#[cfg(feature = "test-modules")]
pub mod sample;
mod steps;
pub mod structure;
#[cfg(feature = "test-modules")]
pub mod test_modules;
pub mod time;
pub mod transport;
pub mod ui;
pub mod voice;

/// Every family of built-in modules, one line each, in name order. A
/// family is a module of this crate, and lists its own modules in its
/// `MODULES`, so a new module touches only its family's file (CONTRIBUTING.md,
/// Lists Git can merge).
pub static FAMILIES: &[Family] = &[
    // keep-sorted start
    Family::new("clock", clock::MODULES),
    Family::new("display", display::MODULES),
    Family::new("distort", distort::MODULES),
    Family::new("dynamics", dynamics::MODULES),
    Family::new("env", env::MODULES),
    Family::new("eq", eq::MODULES),
    Family::new("filter", filter::MODULES),
    Family::new("fx", fx::MODULES),
    Family::new("gate", gate::MODULES),
    Family::new("io", io::MODULES),
    Family::new("level", level::MODULES),
    Family::new("lfo", lfo::MODULES),
    Family::new("logic", logic::MODULES),
    Family::new("math", math::MODULES),
    Family::new("midi", midi::MODULES),
    Family::new("mix", mix::MODULES),
    Family::new("note", note::MODULES),
    Family::new("osc", osc::MODULES),
    Family::new("phase", phase::MODULES),
    Family::new("phys", phys::MODULES),
    Family::new("pitch", pitch::MODULES),
    Family::new("rand", rand::MODULES),
    Family::new("route", route::MODULES),
    Family::new("structure", structure::MODULES),
    Family::new("time", time::MODULES),
    Family::new("transport", transport::MODULES),
    Family::new("ui", ui::MODULES),
    Family::new("voice", voice::MODULES),
    // keep-sorted end
];

/// A family of built-in modules: a module of this crate and the modules it
/// defines.
pub struct Family {
    /// The family's name, the name of its Rust module.
    pub name: &'static str,
    /// The family's modules, in the order the registry lists them.
    pub modules: &'static [&'static ModuleDescriptor],
}

impl Family {
    /// The family `name` with its `modules`.
    const fn new(name: &'static str, modules: &'static [&'static ModuleDescriptor]) -> Self {
        Self { name, modules }
    }
}

/// The number of modules in all of `families`.
const fn count(families: &[Family]) -> usize {
    let (mut n, mut i) = (0, 0);
    while i < families.len() {
        n += families[i].modules.len();
        i += 1;
    }
    n
}

/// The modules of all of `families`, one family after another. `N` is their
/// [`count`].
const fn join<const N: usize>(families: &[Family]) -> [&'static ModuleDescriptor; N] {
    let mut out = [&structure::INPUT; N];
    let (mut n, mut i) = (0, 0);
    while i < families.len() {
        let mut j = 0;
        while j < families[i].modules.len() {
            out[n] = families[i].modules[j];
            n += 1;
            j += 1;
        }
        i += 1;
    }
    out
}

/// [`ALL`] as an array.
static JOINED: [&ModuleDescriptor; count(FAMILIES)] = join(FAMILIES);

/// Every built-in module, family by family ([`FAMILIES`]).
pub static ALL: &[&ModuleDescriptor] = &JOINED;

// Every built-in port and parameter has a label and a description, or this
// crate does not compile.
const _: () = loom_core::assert_documented(ALL);

/// The modules in [`ALL`] that the editor adds itself and never offers to
/// the player: the swap fade, and the modules the flattener adds for
/// sub-patch modes. Registered as internal, so the browser and
/// the help pages leave them out, while every check that runs over `ALL`
/// still covers them.
pub static INTERNAL: &[&ModuleDescriptor] = &[
    &structure::FADE,
    &structure::modes::SUM,
    &structure::modes::SPREAD_SUM,
    &structure::modes::MEMBER,
    &structure::modes::SELECT,
];

/// Adds every built-in module, the internal modules, and every initial
/// role to a registry.
pub fn register_all(registry: &mut Registry) -> Result<(), LoomError> {
    for role in loom_core::roles::ALL {
        registry.register_role(role)?;
    }
    for descriptor in ALL {
        if INTERNAL.iter().any(|d| std::ptr::eq(*d, *descriptor)) {
            registry.register_internal(descriptor)?;
        } else {
            registry.register(descriptor)?;
        }
    }
    Ok(())
}

/// A registry with every built-in module.
pub fn registry() -> Arc<Registry> {
    let mut registry = Registry::new();
    register_all(&mut registry).expect("built-in modules are valid and unique");
    Arc::new(registry)
}

#[cfg(test)]
mod tests;
