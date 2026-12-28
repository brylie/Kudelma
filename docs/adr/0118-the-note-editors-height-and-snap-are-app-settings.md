# ADR-0118: The note editor's height and Snap are kept in the app's settings

- **Status:** Accepted
- **Date:** 2026-12-27
- **Refines:** [ADR-0077](0077-a-modules-lanes-over-song-time-edited-in-a-bottom-dock.md) and [ADR-0079](0079-data-editors-live-in-an-editor-host-with-two-placements.md), on one point: the dock's height, its open state, and Snap are no longer saved with the patch. Everything else in them still holds.
- **Related decisions:** [ADR-0111](0111-a-note-cycle-plays-one-phrase.md) (the note editor is the first to use the dock)
- **Specification:** [Note editor, Where it opens](../design/note-editor.md#where-it-opens), [Preferences](../design/preferences.md#format)
- **Decided by:** Brylie, 2026-12-27.

## Context

The dock along the bottom has a height, and its editor has a Snap. ADR-0077 and ADR-0079 put both in the patch's view. Then each patch opens with its own height and Snap, a shared patch brings the height of another person's screen, and a drag of the dock's edge marks the patch as changed, although no sound changed.

## Options considered

1. **In the patch.** A patch opens as it was left. But the file holds things that are not part of the music.
2. **In the app's settings.** The dock is the same in every patch, and the patch holds only the music.

## Decision

Option 2. *Why:* the height and Snap are how a player likes to work, not a part of the music.

1. **The app keeps the height and Snap** in its preferences file, for every patch and after a restart.
2. **A patch does not carry them.** A change to one is no undo step, and does not mark the patch as changed.
3. **A patch opens with the dock closed.**
4. **Automation uses the same dock,** so the same holds for it. The heights and the groups of its lanes stay with the patch, because they belong to the lanes of that piece.

## Consequences

- **A shared patch looks the same to everyone,** with the dock closed, whatever screen it was made on.
- **A piece that needs its own Snap,** such as one in triplets, does not bring it. The player chooses it again after working in another piece.
