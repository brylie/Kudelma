# ADR-0117: A module shows its own icon wherever it stands by itself

- **Status:** Accepted
- **Date:** 2026-12-27
- **Related requirements:** NFR-UX-03 (colour is never the only cue)
- **Related decisions:** [ADR-0029](0029-module-families-and-a-shared-palette.md) (module families), [ADR-0056](0056-the-header-shows-no-family-word.md) (no family word in the header)
- **Supersedes:** [ADR-0088](0088-each-module-has-an-icon-in-a-file-of-its-own.md), point 2, for tile headers and the inspector. With it go the words "every other header keeps its family icon" in [ADR-0110](0110-a-choice-may-pick-a-modules-icon.md), point 5, and the family icon in the header of [ADR-0052](0052-signal-colour-and-shape.md). Everything else in the three still holds.
- **Specification:** [Visual system, Module icons](../design/visual-system.md#module-icons)
- **Decided by:** Brylie, 2026-12-27.

## Context

Every module has an icon of its own (ADR-0088). The patch map, the zoomed-out canvas, and the pictures of library patches show it. The header of a tile and the title of the inspector still show the icon of the module's family.

So one module has two icons, and the zoom decides which one a player sees. And up close, where a player works, many modules look alike: Slew, Mixer, Amplifier, Depth and Offset, Voice Spread, and Voice Assigner all show the same two sliders. In the 74 library patches, that one icon stands for 17 different modules.

## Options considered

1. **Keep the family icon in the header.** It says which modules are related. But it does not tell them apart, and it is not the icon that the map shows.
2. **Show both.** The header has little room, and a name is cut sooner.
3. **Show the module's own icon.** The header looks like the map. The family is then in words only.

## Decision

Option 3. **One module, one icon, at every zoom.**

1. **A tile's header and the inspector's title show the module's own icon,** the same drawing as the patch map. A filled slot shows the icon of the module in it.
2. **One place says which icon a module has,** and the map, the header, and the inspector all read it.
3. **A choice still picks the icon** where ADR-0110 says so, as an Oscillator's Shape does.
4. **The family icons stay in the module browser and in help.** There they stand for a family, and the word is beside them.
5. **What has no icon of its own keeps what it shows.** A sub-patch keeps its box in a box. An empty slot and a module that this version does not have show none in the header.

## Consequences

- **A header does not show its module's family by an icon.** Its hover text and a screen reader still name the family.
- **An icon must read at 16 px,** the header's size, and not only on the larger squares of the map.
- **A new module's icon shows on its tile at once,** so a player meets it more often.
