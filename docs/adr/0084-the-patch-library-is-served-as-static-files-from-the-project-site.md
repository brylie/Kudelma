# ADR-0084: The patch library is served as static files from the project site

- **Status:** Accepted
- **Date:** 2026-12-14
- **Related requirements:** FR-SHARE-04, FR-SHARE-07, FR-SHARE-09, UC7, UC9
- **Specification:** [Patch library](../design/patch-library.md)

## Context

LoomDSP has 47 example patches in `examples/patches`. They teach, they show what the modules can do, and the tests load them. The collection grows quickly: the M3 showcase patches, and patches built while testing the app the way a tutorial maker would use it.

FR-SHARE-04 asks for a library a player can browse and open from inside the app, kept in a public git repository so there are no accounts. Three forces shape where it lives:

- **The app bundle.** Every patch shipped inside the app makes the bundle larger, and a new patch then waits for a release. A library that grows weekly should not be tied to releases.
- **Hosting.** The project already publishes a static site on GitHub Pages (`site/`). It is free, has no server to run, and keeps no data about visitors beyond what the host does for every page.
- **Testing.** A patch that stops loading after a module change must fail CI, as the examples do today. So the patches must stay in this repository, next to the code they depend on.

## Options considered

1. **Keep the patches in the app bundle.** Works offline from the first launch. But the bundle grows with every patch, new patches wait for a release, and the web build must download them all anyway.
2. **A separate repository for the library, read by the app through a code host's API.** Keeps this repository small. But CI here no longer tests the patches against the modules, the app depends on one company's API and its rate limits, and two repositories must change together when a module is renamed during the alpha.
3. **A folder in this repository, published as static files on the project site.** The patches are tested here, on every change. The site build writes an index file and copies the patches. The app reads the index and downloads a patch over plain HTTPS, from any static host.

## Decision

Option 3. The library is the `library/` folder of this repository. The site build publishes it as static files: one index of every patch, the patch files, a picture of each patch, and a web page for each patch. The app downloads the index and the patches from the site, and only when the player opens the library. The app bundle carries no library patches.

## Consequences

- A new patch reaches players when it merges, with no release.
- CI tests every library patch against the current modules, as it tests the examples now. `examples/patches` moves to `library/patches`, and the tests that load those files follow it. `examples/dev` stays where it is: those files are test fixtures, not library patches.
- The site needs a build step: the `loom` command-line tool writes the index and the pictures. Pages then rebuild when `library/` changes, not only `site/`.
- The app gets its first network feature: an HTTPS client in `loom-app` only, under a permissive licence (ADR-0006). The engine crates stay free of it (hard rule 6).
- The library is built from `main`, so it can hold patches that use modules a released app does not have. The index lists the modules each patch uses, so the app can show what it cannot open (FR-SHARE-02).
- The library is not there offline until the player has opened it once. Downloaded patches and the index are cached, so a cached library works on stage with no network.
- Built-in abstractions (the patch files in `crates/loom-app/src/builtin`, used as sub-patches) are not library patches. They stay in the bundle, because the module browser lists them as building blocks.
- Patches in the library credit the people who inspired them in their own field, never as authors ([ADR-0085](0085-a-patch-credits-a-real-person-as-inspiration-never-as-author.md)).
