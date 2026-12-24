# ADR-0088: Each module has an icon, in a file of its own

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related requirements:** FR-SHARE-09 (a picture of each library patch), NFR-UX-03 (colour is never the only cue), NFR-OSS-09 (one style definition)
- **Related decisions:** [ADR-0018](0018-clean-room-module-development.md) (clean room), [ADR-0029](0029-module-families-and-a-shared-palette.md) (module families)
- **Specification:** [Visual system, Module icons](../design/visual-system.md#module-icons), [Patch library, The picture](../design/patch-library.md#the-picture)
- **Refines:** [ADR-0052](0052-signal-colour-and-shape.md): a module has an icon of its own beside its family's. [ADR-0054](0054-one-style-definition-in-its-own-crate.md): `loom-style` also holds drawings that are not tokens.

## Context

The picture of a library patch becomes a map of small squares, each with a large icon and a name. Today the only icons are the eight of the module families, and one for a sub-patch. In such a map most patches repeat a few of them: an Amplifier, a Pan, a Mixer, and a Scale all show the same two faders. The icon is the largest mark in the square, and it does not tell the modules apart.

There are about 150 modules, and several pull requests add modules at the same time. So where the drawings live matters as much as having them:

- The engine core and the module crate hold no drawings (ADR-0054, hard rule 6 of AGENTS.md).
- A module added without an icon must fail a check, not show an empty square.
- A list that every new module edits gives merge conflicts.

## Options considered

What a square shows:

1. **The family icon.** No new drawings. But it repeats, as above.
2. **One icon per module.** Each module is known by its shape. About 150 drawings to make, and one more with each new module.

Where an icon is stored:

- **A. Path data in the module's descriptor.** The icon sits beside the module. But the descriptor is engine code, and would carry drawings into every plugin and web build that shows none.
- **B. One table in `loom-style`,** as the family icons are. Simple. But every new module edits the same file, and path data in a table cannot be looked at without running something.
- **C. One SVG file per module in `loom-style`, named by the module's ID.** A build script gathers the folder into a table. A new module adds a file and edits none. Any browser or drawing program opens the file. The cost is a build script and a small reader for the files.

## Decision

Options 2 and C. Brylie chose one icon per module on 2026-12-15.

1. **Every built-in module has one icon of its own,** whatever its version. No two modules share a drawing. The icons are our own drawings (ADR-0018).
2. **The family icons stay as they are.** Tile headers, the module browser, the inspector, and help keep them. A module's own icon shows in the picture of a patch. Showing it in more places needs a decision of its own.
3. **An icon is one small SVG file in `crates/loom-style`, named by the module's ID.** A module finds its icon by that ID alone. The descriptor does not name it, and the engine crates know nothing of it.
4. **No list names the files.** The build script reads the folder, and refuses a file that is not in the one form the specification gives.
5. **The drawing is not a token; its colour, size, and stroke are.** A theme changes how icons look and not what they show.
6. **A test fails for a registered module with no icon,** and for an icon that names no module.

## Consequences

- **A new module needs a drawing** before it merges. The steps for adding a module say so.
- **About 150 drawings to make** before the first use merges. After that the cost is one at a time.
- **`loom-style` gets a build script.** It uses only the standard library, so the crate keeps its one dependency and still builds for WebAssembly.
- **Renaming a module's ID renames its file.** The test says so when someone forgets.
- **Sub-patches keep one icon,** the box inside a box. A sub-patch is made by a player and has no ID to look up.
