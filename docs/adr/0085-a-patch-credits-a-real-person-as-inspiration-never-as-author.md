# ADR-0085: A patch credits a real person as inspiration, never as author

- **Status:** Accepted
- **Date:** 2026-12-14
- **Related requirements:** FR-SHARE-08, FR-FILE-08, UC9
- **Specification:** [Patch library](../design/patch-library.md), [Patch metadata](../design/patch-metadata.md)
- **Refines:** [ADR-0018](0018-clean-room-module-development.md), and what it adds: how we credit a person whose published teaching inspired a patch, where ADR-0018 covers only modules and their design
- **Refines:** [ADR-0023](0023-patch-licences-spdx-and-creative-commons.md), and what it adds: a credit next to the authors that is not authorship

## Context

We test LoomDSP by building patches the way a well-known patch maker or teacher would: we watch a public tutorial and build the same musical idea with our own modules. Some of these patches join the library ([ADR-0084](0084-the-patch-library-is-served-as-static-files-from-the-project-site.md)). The people who inspired them deserve credit, and the credit should send players to their own channels.

But that person did not make the LoomDSP patch, has not seen it, and has not endorsed LoomDSP. Listing them under `authors` would say they made it. That is false, it could harm their name if the patch is poor, and it could read as an endorsement. Naming no one at all takes credit for an idea that was theirs.

## Options considered

1. **List them as authors.** Simple, but false: they did not make the file.
2. **Name them only in the description text.** Honest, but free text cannot be checked, linked, or listed on a page of their own, and the wording drifts from patch to patch.
3. **A separate credit field, "inspired by", pointing at their work, with their official links kept in one creators file in the library.** Honest and checkable. The site can link every credit the same way and say the same thing each time.

## Decision

Option 3. A patch has an `inspiration` field, separate from `authors`. Each entry names a person or group, the published work that inspired the patch, and a link to that work. The library keeps one creators file that holds each credited person's official links. Wherever a credit is shown, it says the person did not make the patch and does not endorse LoomDSP.

## Consequences

- `authors` keeps its meaning: who made this LoomDSP patch. For library patches that is `LoomDSP contributors`.
- A credit carries the name and the link in the patch file itself, so it survives when the file travels outside the library.
- The site gets a page for each credited person, with their official links and the patches their work inspired.
- We link only to channels the person runs. We use no photos, logos, artwork, or video stills of theirs, and copy no text from their work beyond the title of the work we cite. The patch description is in our own words (ADR-0018).
- Role-played reviews in the voice of a real person stay internal working notes. They are never published, and never quoted as that person's opinion.
- A person who asks not to be named is removed from the creators file and from every credit, in one change. The patches stay, since they are our own work, unless the person asks for them to go too.
- The patch format gains a field. In the alpha this needs no migration (AGENTS.md, Project stage).
