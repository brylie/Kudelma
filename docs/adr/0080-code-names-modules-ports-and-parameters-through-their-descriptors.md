# ADR-0080: Code names modules, ports, and parameters through their descriptors

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related requirements:** NFR-OSS-04, FR-SDK-01 (third-party modules)
- **Related decisions:** [ADR-0008](0008-patch-format-ron.md) (patches are RON files), [ADR-0075](0075-one-set-of-rules-for-module-ids-categories-and-names.md) (module IDs, categories, and names)
- **Issue:** [#1139](https://github.com/brylie/LoomDSP/issues/1139)
- **Decided by:** Brylie

## Context

Every built-in module has a typed descriptor: `pub static SVF: ModuleDescriptor = ModuleDescriptor { id: "loom.filter.multimode", … }`. Rust code did not use it to name the module. It spelt the ID again as a string, and it named ports and parameters as strings:

- `Controller::add_module("loom.filter.multimode")`: about 1,400 calls.
- `Controller::connect_named(a, "out", b, "in")`: about 850 calls.
- `Controller::set_param_named(m, "cutoff", 0.5)`: about 570 calls.
- The module test harness: `.param("cutoff", …)`, `.input("in", …)`, `.output("low")`: about 1,400 calls.

A wrong or renamed string is found only when that line runs. During the alpha, renames are allowed (AGENTS.md, hard rule 5), and each one was a search over text. The compiler, rust-analyzer's find-usages, and ast-grep cannot follow a name that is a string.

Module code already did better for its own parameters: `const CUTOFF: usize = SVF.param_index("cutoff").unwrap();` is evaluated at compile time, so a wrong name fails the build. But the same `const fn`, called outside a `const` context, runs at run time and panics there instead. Nothing made code take the checked form.

## Options considered

1. **Keep strings, and test that they are real keys.** No change. Typos are found only by running the line, and renames stay a text search.
2. **Generated constants for each port and parameter** (for example `filter::svf::CUTOFF`). The compiler checks them and they are short to write. But every module needs a code generator or a large macro, and each name is written twice.
3. **Typed keys from const lookups on the descriptor, through one macro per kind of key.** The descriptor stays the single source. The macro forces the lookup into a `const` block, so a wrong name is a build error, and Clippy refuses the lookup anywhere outside the macro.

## Decision

Option 3.

1. **Modules.** Rust code names a built-in module by its descriptor static: `controller.add_module(&filter::SVF)`. `add_module` and `add_module_with_id` take `&'static ModuleDescriptor` and fail unless the controller's registry holds that same static. Descriptors are always `static`, never `const`, because a `const` has no fixed address.
2. **Ports, parameters, data slots, displays.** Rust code names them with `loom_core::input!(SVF, "in")`, `output!(SVF, "low")`, `param!(SVF, "cutoff")`, `data!(SVF, "steps")`, and `display!(SVF, "level")`. Each expands to a named `const` item and gives a typed key (`InputKey`, `OutputKey`, `ParamKey`, `DataKey`, `DisplayKey`) that carries its descriptor and index. A wrong name stops the build at that line. A module keeps an index in a constant with `const CUTOFF: usize = param_index!(SVF, "cutoff");`. Its constant gives only the number, so a descriptor whose own face or panel reads the constant builds without a cycle. The controller's typed calls (`connect_ports`, `output`, `input`, `set`, `assign`, `map_midi_param`, `param`) and the test harness check at run time that the module is of the key's descriptor, so a port of one module used on another is an error, not a silent wrong index. Code that visits every port or parameter uses the descriptor's `input_keys()`, `param_keys()`, and so on, not names.
3. **Strings stay at the edges**, where a name comes from outside the program: patch files, the control channel, what a user types, and modules registered while the app runs (sub-patches, later plugins). Their calls are `add_module_by_kind`, `add_module_by_kind_with_id`, `connect_named`, `set_param_named`, `add_assignment_named`, `map_midi_named`, `output_ref`, `input_ref`, `Controller::param_index`, `Registry::get`, `Registry::resolve`, the descriptor's `*_index` and `*_key` lookups, and the `ModuleNames` lookups (`input_index`, `output_index`, `parameter_index`) on a graph node or a held module.

   Three kinds of name inside the program are edges too:
   - A name that many module types share by convention, read by code that works on any module: `voices`, `seed`, the Transport role's `run`, the own-phase ports (`pitch`, `phase`, `phase_mod`, `tune`, `octave`), and the taps face's displays (`time_now`, `held`). Each has one home, a constant in `loom_core::shared_names`. Generic code uses the constant, never a literal. A registry test checks that every module using one gives it the kind the generic code expects.
   - A descriptor's own panel and face data (ADR-0013, ADR-0053), which name its ports and parameters by string: a widget's bind, a face handle, a `when` or `filter` condition. The registry checks these names when the module registers. Turning them into keys would mean redesigning that data.
   - The structure modules that the compiler and the patch reader build themselves: the cable fades, the Swap fade, the spread source, and a sub-patch's ports. `loom-core` and `loom-patch` cannot depend on `loom-modules`, so they name these modules, ports, and parameters with constants in `loom_core::cable_fade`, `loom_patch::modes`, and `loom_patch::subpatch`. A `loom-modules` test checks each constant against its descriptor.
4. **Guards keep strings from coming back.** They run with the quick checks.
   - **Clippy `disallowed_methods`**, in a root `clippy.toml`, lists the edge calls. Edge code allows them with `#[allow(clippy::disallowed_methods)]` and a comment that names the edge. Clippy matches the resolved path, not the text, so an alias does not get round it. The macros allow the lookup inside their own expansion only.
   - **An ast-grep rule** refuses a string literal of the form `"loom.<category>.<name>"` in Rust code outside the descriptors' `id:` fields and the listed edge files. It parses the code, so comments and doc text do not count.
   - A second ast-grep rule refuses a string literal passed to a name lookup (`param_index`, `input_index`, `output_ref`, and the rest) in code outside tests. A file that allows the edge calls for names from data still cannot hard-code a name.
   - A test that needs an ID no module has, such as a misspelt one, an old version, or text to parse, keeps it as a literal on a line marked `// ast-grep-ignore: module-id-literal`, with its reason in a comment above.
5. **On disk nothing changes.** IDs stay strings in RON files (ADR-0008, ADR-0075).

## Consequences

- Renaming a module's static, or a port or parameter in its descriptor, breaks the build at every use in code. rust-analyzer finds every use of a module.
- Call sites are a little longer: `c.connect_ports(osc, output!(osc::SINE, "out"), vca, input!(level::VCA, "in"))?`.
- A macro is the only way to name a port in code. Rust cannot require a `const fn` to run at compile time, so the macro is what makes the check certain.
- `cargo check` and clippy stop at a wrong name, because each macro is a named `const` item, evaluated when the code is checked.
- A shared name has one home, `loom_core::shared_names`. A typo fails in one place, and a module that uses a shared name with the wrong kind fails the registry test. Typed role fields on the descriptor would remove these strings too. That is a possible later step.
- Each edge carries an `#[allow]` with its reason, so a reviewer sees each place where a string becomes a module.
- Tests that only checked that strings in Rust code were real keys are removed. Tests of names in patch files, help pages, and RON stay: those are edges.
- A test helper that took a module, port, or parameter as `&str` now takes a descriptor or a typed key, or it is an edge and says so.
