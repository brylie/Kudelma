# ADR-0085: A patch credits where its idea came from, never as author

- **Status:** Accepted
- **Date:** 2026-12-14
- **Related requirements:** FR-SHARE-08, FR-FILE-08, UC9
- **Specification:** [Patch library](../design/patch-library.md), [Patch metadata](../design/patch-metadata.md)
- **Refines:** [ADR-0018](0018-clean-room-module-development.md), and what it adds: how we credit a person whose published work a patch's idea came from, where ADR-0018 covers only modules and their design
- **Refines:** [ADR-0023](0023-patch-licences-spdx-and-creative-commons.md), and what it adds: a credit next to the authors that is not authorship

## Context

We test LoomDSP by building patches the way a well-known patch maker or teacher would: we watch a public tutorial and build the same musical idea with our own modules. Some of these patches join the library ([ADR-0084](0084-the-patch-library-is-served-as-static-files-from-the-project-site.md)). The people the ideas came from deserve credit, and the credit should send players to their work.

But that person did not make the LoomDSP patch, has not seen it, and has not endorsed LoomDSP. Listing them under `authors` would say they made it. That is false, it could harm their name if the patch is poor, and it could read as an endorsement. Naming no one at all takes credit for an idea that was theirs.

## Options considered

1. **List them as authors.** Simple, but false: they did not make the file.
2. **Name them only in the description text.** Honest, but free text cannot be searched or shown the same way twice, and the wording drifts from patch to patch.
3. **A plain credit field, `credit_to`, next to `authors`.** Each entry names the person, the work the idea came from, and a link to it. Honest, searchable, and shown the same way everywhere.
4. **Option 3 plus a creators file and a page per credited person, with their official links.** More to show, but more to keep up, and it turns a plain thank-you into a formal listing. Brylie chose against it (2026-12-14): "nothing formal, just paying credit where credit is due."

## Decision

Option 3. A patch has a `credit_to` list, separate from `authors`. Each entry names a person or group, and optionally the published work the idea came from and a link to it. Wherever a credit is shown, it says the person did not make the patch and does not endorse LoomDSP.

Nobody is asked or told before they are credited. A LoomDSP patch is a new work, built in a different system with its own modules: it takes an idea, not their work, so credit is a courtesy and not a permission.

## Consequences

- `authors` keeps its meaning: who made this LoomDSP patch. For library patches that is `LoomDSP contributors`.
- A credit carries the name and the link in the patch file itself, so it survives when the file travels outside the library.
- A credit links to the work itself. We use no photos, logos, artwork, or video stills of theirs, and copy no text from their work beyond its title. The patch description is in our own words (ADR-0018).
- Role-played reviews in the voice of a real person stay internal working notes. They are never published, and never quoted as that person's opinion.
- A person who asks not to be named is removed from every credit, in one change. The patches stay, since they are our own work, unless the person asks for them to go too.
- The patch format gains a field. In the alpha this needs no migration (AGENTS.md, Project stage).
