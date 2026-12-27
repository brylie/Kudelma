# ADR-0112: A patch counts the upgrades it has had

- **Status:** Accepted
- **Date:** 2026-12-26
- **Related requirements:** FR-FILE-02, FR-FILE-01
- **Related decisions:** [ADR-0008](0008-patch-format-ron.md) (the patch format)
- **Supersedes:** [ADR-0097](0097-versions-and-what-a-release-promises.md) in part: how a 0.x migration is written. Its promise stays: a migration is written where it is cheap.
- **Specification:** [Patch upgrades](../design/patch-upgrades.md)

## Context

Players save patches with 0.1.0. Later releases change what a module looks like in a file: Phase Warp's list of shapes becomes a curve that the player draws. A patch that names a setting the module no longer has does not open.

Every way to open a patch reads its text in one place. A change can be made there, before the rest of the program sees the patch. For that, the program must know which changes the file still needs.

## Options considered

1. **The format version.** It goes up with each change. But an older Kudelma refuses a file with a newer version, also when the patch uses nothing that changed.
2. **The release that saved the patch,** such as "0.2.0". But a build between two releases has the number of the next one. A patch saved with it, before a module changed, says "0.2.0" and has the old form.
3. **What the module looks like in the file.** No new field. But a file leaves out what is at its default, so an old module and a new one can look the same.
4. **A count of the upgrades that the patch has had.** Each change is one step in a list, and the file says how many are done.

## Decision

Option 4.

- **A patch file has a field `upgrades`,** the number of steps it has had. A file with none leaves the field out. The format version stays at 1.
- **A step changes one kind of module.** It merges together with the change of the module. A merged step never changes, moves, or goes, and a later change adds a step of its own. *Why:* the count says only how many steps are done. If a step changed, patches that had it would miss the difference.
- **A patch with no field is from 0.1.0, or from a build between 0.1.0 and the first step.** Both have the same form, so both get every step.
- **A step does nothing to a module that has the new form already.** The count decides whether a step runs. This is a second guard, for a file whose count is lost or too low: 0.1.0 ignores the field, and leaves it out when it saves.
- **Names from before 0.1.0 have no step.** Such patches were never saved by a release.
- **The file does not change until the player saves,** and that save keeps the older file beside the new one.

## Consequences

- A pull request that changes a module's form adds its step, with a patch that 0.1.0 could have saved as a test.
- 0.1.0 ignores the field, so it opens a newer patch when it knows everything in it. It refuses a setting it does not know.
- A step stays in the code for as long as Kudelma opens patches that need it.
- A change that no step can express is a break. The release notes say how to move a patch by hand, as ADR-0097 says.
