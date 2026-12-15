# ADR-0086: No module evaluates typed formulas or code

- **Status:** Accepted
- **Date:** 2026-12-14
- **Related requirements:** FR-LIB-05. Catalogue: MT-MATH-04, dropped.
- **Builds on:** [ADR-0017](0017-primitives-traits-and-abstractions.md) (small modules do one job each), [ADR-0072](0072-math-modules-are-single-purpose.md) (math modules are single-purpose), [vision, principle 7](../product/vision.md#product-principles) (patches are data, not code)
- **Related decisions:** [ADR-0032](0032-module-data-in-typed-slots.md) (data slots), [ADR-0083](0083-send-and-receive-are-cables-resolved-when-the-graph-compiles.md) (Send and receive names are Text slots)

## Context

MT-MATH-04 was a module that worked out a short formula the player typed, such as `a * b + 0.1`, at each sample. It was built on a branch, with a small language compiled on the control thread. Before it merged, Brylie dropped it on 2026-12-14.

A typed formula is a small program. Even a language with no loops lets a shared patch hold text that the engine runs. A long formula, or many of them, can use more processor time than any module the player places on purpose. LoomDSP so far has stayed away from free-form code, and free-form math is close to it.

## Options considered

1. **A formula module, limited.** A capped length, no loops, and checks when the patch loads. For: one module covers many small sums. Against: the audio cost of a module then depends on the text in it, a shared patch carries text that runs, and every limit is a rule that a later feature must keep.
2. **No formula module.** Math comes from modules with parameters. For: each module has a fixed, known cost, and a patch holds values, not programs. Against: a sum of several steps takes several tiles.

## Decision

Option 2.

1. **LoomDSP has no module that evaluates typed formulas or code.** No built-in module parses or runs text that the player types or that a patch holds.
2. **Math comes from modules with parameters:** Arithmetic, Function, Convert, the shapers, and others. A sum of several steps is several modules, which a sub-patch can hold behind one panel.
3. **Text is a label.** A Text data slot, such as a Send's name, holds words for people and for matching. The engine never gets it, and nothing parses or runs it.
4. **A new ADR is needed to change this.** It must name a clear use case that modules with parameters cannot serve.

## Consequences

- **Shared patches stay safe.** A patch holds values and labels, never a program, so loading one from anyone runs only the built-in modules.
- **A fixed audio cost per module.** No text in a patch changes how much processor time a module takes.
- **The Text data kind stays.** It came with the formula module and now serves Send and receive names (ADR-0083).
- **Some sums take more tiles.** A formula of four steps is four modules. A sub-patch keeps that tidy, and a missing function is a parameter or a module to add, not text to type.

## Prior art

Many modular environments offer a module that runs a typed formula or a short script. LoomDSP makes the opposite choice for the safety of shared patches and a predictable audio cost.
