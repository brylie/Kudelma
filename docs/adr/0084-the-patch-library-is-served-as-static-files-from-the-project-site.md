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
- **Search on a static host.** A static host runs no queries. The app and the site must search on their own copy of the data, so what they download to search must stay small as the library grows to hundreds of patches.

## Options considered

1. **Keep the patches in the app bundle.** Works offline from the first launch. But the bundle grows with every patch, new patches wait for a release, and the web build must download them all anyway.
2. **A separate repository for the library, read by the app through a code host's API.** Keeps this repository small. But CI here no longer tests the patches against the modules, the app depends on one company's API and its rate limits, and two repositories must change together when a module is renamed during the alpha.
3. **A folder in this repository, published as static files on the project site, with one catalogue file.** The patches are tested here, on every change. But one file with every description, credit, and module list grows with the library, and the app downloads all of it to show one list.
4. **The same folder and site, read in two levels.** One small index lists every patch with only what search and the filters need: name, tags, authors, credited names, and licence. A detail file per patch holds the rest, and is fetched only when one patch is looked at or opened. The patch files and pictures are fetched only when needed.

## Decision

Option 4. The library is the `patch-library/` folder of this repository. The `loom` command-line tool turns it into static files: the index, a detail file per patch, the patch files, and a picture of each patch. The site, built with Astro, publishes them with a page per patch and a list page. The app has a built-in library browser that reads the index when the player opens it, fetches a patch's detail file when the player looks at that patch, and opens a patch as a new unsaved patch that the player can save as their own. The app never writes to the library, and its bundle carries no library patches.

The folder is called `patch-library/` and the app calls it the patch library, because "library" already means the player's own folder of patches and sub-patches in the app.

## Consequences

- A new patch reaches players when it merges, with no release.
- CI tests every library patch against the current modules, as it tests the examples now. `examples/patches` moves to `patch-library/patches`, and the tests, docs, and release checks that load those files follow it. `examples/dev` stays where it is: those files are test fixtures, not library patches.
- The app no longer has a bundled examples folder. A library patch opens as a copy, as a bundled example did, so Save asks where to keep it.
- The site gets a build step. It moves to Astro (MIT), which reads the files `loom` writes, and Pages rebuild when `patch-library/` changes, not only `site/`. The Node toolchain is used only in the Pages workflow; no Rust crate depends on it.
- The app gets its first network feature: an HTTPS client in `loom-app` only, under a permissive licence (ADR-0006). The engine crates stay free of it (hard rule 6). The address it reads from is a preference, by default the project site, so a fork, a school, or a test can point it elsewhere.
- The library is built from `main`, so it can hold patches that use modules a released app does not have. Each detail file lists the modules its patch uses, so the app can say what it cannot open before downloading the patch (FR-SHARE-02). The index does not, to stay small, so the list cannot mark these rows.
- The library is not there offline until the player has opened it once. The index and the files of each patch the player looked at are cached, so a cached library works on stage with no network.
- Built-in sub-patches (the files in `crates/loom-app/library/`, embedded by `builtin.rs`) are not library patches. They stay in the bundle, because the module browser lists them as building blocks.
- Patches in the library credit the people their ideas came from in their own field, never as authors ([ADR-0085](0085-a-patch-credits-where-its-idea-came-from-never-as-author.md)).
