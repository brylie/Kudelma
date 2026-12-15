# Patch Library Specification

A growing set of patches, kept in this repository and published on the project site, that players browse on the web and in the app, open, and save as their own. Each patch has a picture of how it is wired and credit to the people the idea came from.

- **Kind:** living specification.
- **Status:** Agreed 2026-12-14 (Brylie). M4.
- **Decision behind it:** [ADR-0084](../adr/0084-the-patch-library-is-served-as-static-files-from-the-project-site.md) (where the library lives and how it is read), [ADR-0085](../adr/0085-a-patch-credits-where-its-idea-came-from-never-as-author.md) (credit for where an idea came from).
- **Use case and requirements:** UC7, UC9, FR-SHARE-02, FR-SHARE-04, FR-SHARE-07, FR-SHARE-08, FR-SHARE-09.
- **Background:** [Licences for shared patches](../learn/patch-licences.md).
- **Prior art:** package registries publish a small static index that clients download and search locally, and fetch each package's details only when asked. Academic citation separates who wrote a work from whose work it builds on. We use both ideas in our own words. The site is built with [Astro](https://astro.build) (MIT).
- **Issues:** [#240](https://github.com/brylie/LoomDSP/issues/240) (learning library), [#247](https://github.com/brylie/LoomDSP/issues/247) (library filters).
- **Code:** the library patches are in `patch-library/patches`; `library_patches_carry_the_library_metadata` in `crates/loom-patch/src/tests.rs` checks their metadata. The credit field, its sentence, and the link check are in `crates/loom-patch/src/metadata.rs` (`Credit`), tested in `metadata/tests.rs`. Patch info's cards are `crates/loom-app/src/patch_info/credits.rs`. `loom library build` is `crates/loom-cli/src/library.rs`, tested in `library/tests.rs`. The picture is the crate `crates/loom-picture`, which `loom picture` (`crates/loom-cli/src/picture.rs`) and the library build use. The site is the Astro project in `site/` (`site/README.md`), built and deployed by `.github/workflows/pages.yml`. The rest is not built yet.

<!-- Spec first: agree on this before building. Keep it true as the code is
     built. See README.md in this folder. -->

## Goal

"I watched a tutorial about a self-playing patch and want to try the idea in LoomDSP. In the app I open the patch library, search for *drone*, and see a picture of how a patch is wired and whose tutorial inspired it. I open it, play it, and save my own copy."

And for the project: "We build a patch after a tutorial, to test that LoomDSP can do what that patch maker does. The patch joins the library the day it merges, with credit to the person whose idea it was, and without saying they made it."

## Terms

- **Patch library:** the `patch-library/` folder of this repository, and its published copy on the project site. The app calls it the patch library. *Why the longer name:* in the app, "library" already means the player's own folder of patches and sub-patches (`LoomDSP/Library`, "Your library" in the [module browser](module-browser.md)), and `crates/loom-app/library/` holds the built-in sub-patches.
- **Library patch:** a patch file in `patch-library/patches/`.
- **Credit:** an entry in a patch's `credit_to` list. It names a real person or group the idea came from, and where it came from. It is not authorship.
- **Index:** one small file that lists every library patch with just enough to search and filter it.
- **Detail file:** one file per library patch, with everything else the browser shows about it.
- **Picture:** a small drawing of a patch: the modules as tiles with their family icons and names, and the cables between them, with no controls.

The player's own folder of patches is "your patches" in this spec, as in [patch metadata](patch-metadata.md#your-patches-browser).

## Behaviour

### In the repository

```text
patch-library/
  patches/
    fm-feedback.ron
    drifting-drone.ron
    ...
```

A library patch is a normal patch file. Its metadata follows these rules:

- `name`, `description`, `tags`, and `license` are filled in. The licence is `CC0-1.0`, as the examples have today (ADR-0023).
- `authors` is `["LoomDSP contributors"]`.
- `credit_to` is filled in when the idea came from someone's published work, and left out otherwise.

The library's patches are in `patch-library/patches`. `examples/dev` holds test fixtures, not library patches.

### The credit field

A new field of `Metadata`, next to `authors`. It is a list, left out of the file when empty, as the other metadata fields are:

```ron
metadata: Metadata(
    name: "Drifting drone",
    description: "Three slow oscillators that tune each other, so the chord never settles.",
    authors: ["LoomDSP contributors"],
    credit_to: [
        Credit(
            name: "Ada Example",
            work: "Patches that tune themselves",
            url: "https://video.example/watch/abc123",
        ),
    ],
    tags: ["drone", "generative"],
    license: "CC0-1.0",
),
```

| Field | Meaning |
|---|---|
| `name` | The person or group, as they publish under it. Required. |
| `work` | The title of the published work the idea came from, as its maker titled it. Optional. |
| `url` | A link to that work, on a channel its maker runs. Optional. |

The credit is in the patch itself, so it survives when the file travels. It is plain credit for an idea: nobody is asked or told first, since a LoomDSP patch is a new work built with its own modules, not a copy of theirs.

Wherever a credit is shown, it reads the same way:

> Idea from *Patches that tune themselves* by Ada Example. Ada Example did not make this patch and does not endorse LoomDSP.

With no `work`, the first sentence reads "Idea from Ada Example." and the second stays. With a `url`, the work's title (or the name, when there is no title) is the link. The app shows the link's address as text until it can open `http` and `https` pages. Patch info shows the credits under the authors, under the heading **Credit to**, one card per credit, and edits them there ([patch metadata](patch-metadata.md#credit-to)).

### Two levels: the index and the detail files

The library is read in two steps, so a search never downloads the whole library:

1. **The index** is one small file with a row per patch: enough to list, search, and filter every patch. A library of 100 patches fits in a few kilobytes.
2. **A detail file** per patch holds the rest: the description, the full credits with their links, the modules it uses, its size and hash, and the path to its picture. It is fetched only when one patch is looked at or opened.

The patch file and the picture are separate files, fetched only when needed.

`index.json`:

```json
{
  "format": 1,
  "built": "2026-12-14T10:00:00Z",
  "patches": [
    {
      "stem": "drifting-drone",
      "name": "Drifting drone",
      "tags": ["drone", "generative"],
      "authors": ["LoomDSP contributors"],
      "credit_to": ["Ada Example"],
      "license": "CC0-1.0"
    }
  ]
}
```

`credit_to` holds the credited names only, for search. It is kept apart from `authors`, never merged into it (ADR-0085). The index has no categories of its own: tags are the patch's categories, as in [patch metadata](patch-metadata.md).

`details/drifting-drone.json`:

```json
{
  "format": 1,
  "stem": "drifting-drone",
  "name": "Drifting drone",
  "description": "Three slow oscillators that tune each other, so the chord never settles.",
  "authors": ["LoomDSP contributors"],
  "credit_to": [{"name": "Ada Example", "work": "Patches that tune themselves", "url": "https://video.example/watch/abc123", "sentence": "Idea from Patches that tune themselves by Ada Example. Ada Example did not make this patch and does not endorse LoomDSP."}],
  "tags": ["drone", "generative"],
  "license": "CC0-1.0",
  "license_terms": {"summary": "…", "url": "https://creativecommons.org/publicdomain/zero/1.0/", "lets_me_change": true, "allows_commercial_use": true},
  "modules": ["loom.io.audio-out@1", "loom.osc.sine@1"],
  "file": "../patches/drifting-drone.ron",
  "bytes": 2310,
  "sha256": "…",
  "picture": "../pictures/drifting-drone.svg",
  "picture_description": "6 modules. MIDI Note to Add to Sine to Amplifier to Audio Out. Sine feeds back to Add through Scale."
}
```

`picture_description` says in words what the picture shows ([The picture](#the-picture)). Each credit carries its `sentence` (rule 3), so the site shows the same words as the app. `license_terms` gives the licence's line in plain words, its page, and its answers to the two licence filters, by [rule 9 of patch metadata](patch-metadata.md#rules). `loom` writes them, so the site filters as the app does without reading licence expressions itself.

A detail file stands on its own: with it alone, a patch can be checked and opened, without the index. Paths are relative to the file that names them, so the library can move to another host unchanged.

### The published site

The site is built with Astro. GitHub Pages serves it under the repository's name, so the paths below start at the site's base, `/LoomDSP/`. The Pages workflow first runs `loom library build patch-library/patches -o <dir> --built <time>`, which writes the data files below and checks the library (rules 1 and 11). Astro then reads the index and the detail files and writes the pages.

`loom library build` stops, naming the file, when:

- a file name is not lower-case letters and digits joined by single hyphens, or is `creators`, `details`, `index`, `patches`, or `pictures`, which the site uses for its own paths;
- a file is not a patch, does not load, or uses a module this build does not have;
- a patch uses audio files, at its top level or in a sub-patch, since a download is the patch file alone;
- a patch has no name, description, tag, or licence (a blank tag does not count);
- a credit has no name, or a link that is not an `http` or `https` address.

The same folder always gives the same files: patches are sorted by file name, JSON keys are sorted, and `--built` gives the build time (the commit's time in the workflow; now, when left out). The index is written compact, since every opening of the browser downloads it; detail files are written pretty. Building again into the same folder deletes the files of patches that the earlier index lists and the new one does not, and no others.

| Path | What it holds | Written by |
|---|---|---|
| `/library/index.json` | The index. | `loom` |
| `/library/details/<stem>.json` | Each patch's detail file. | `loom` |
| `/library/patches/<stem>.ron` | Each patch file, unchanged. | `loom` |
| `/library/pictures/<stem>.svg` | Each patch's picture. | `loom` |
| `/library/<stem>/` | A page for each patch: its name, picture, description, tags, licence, the modules it uses, its credits, and a download link. | Astro |
| `/library/` | A page listing every patch, with name, tags, and credits, and the same search and filters as the app's library browser. | Astro |

The rest of the site (today's front page) moves into the same Astro project, so the site has one build. The site's pages show credits with the sentence above.

### The picture

`loom picture <patch> -o <file.svg>` draws the top level of a patch much as the [map](canvas-accessibility.md#8-the-map) draws it: each module as a tile with its name and its [family icon](visual-system.md#family-icons), and each cable as a line from tile to tile. It draws no knobs, jacks, or faces. A sub-patch is one tile with its name. Colours and sizes come from the style tokens.

- **Tiles** have the place and the full size they have on the canvas, so the picture is the patch as the player sees it. Modules without a saved position are placed by [automatic placement](auto-placement.md), as the app places them.
- **Scale:** the picture is drawn to fit a given width, 928 px on the site, at a scale between 0.3 and 1. A patch too wide for that at 0.3 gives a wider picture.
- **Names** are at least 11 px in the finished picture, whatever the scale, and 13 px times the scale when that is larger. A name wraps at spaces, up to three lines, as long as the last baseline is 2 px above the tile's bottom edge, and is then cut with "…". A number that tells two modules of one type apart is never cut: "Amplifier 28" becomes "Ampl… 28". *Why:* fitted to the page, most patches would have names too small to read, and the number is what tells two such tiles apart.
- **The family icon** is under the name, where there is room. The name comes first.
- **Cables** run from the middle of the source's right edge to the middle of the target's left edge, under the tiles, so the direction shows. Where a line passes behind a tile it shows through at 35%, under the name and icon. *Why:* a line that goes in at one side of a tile and comes out at another would look connected to it; at 35% the name over it still reads (4.5:1). There is one line per pair of modules, coloured by signal type and thicker for stereo.
- **Modulation** is a dashed line from source to target, and modulation that is off is a dotted line, as on the map. *Why:* without it, a module that only modulates looks connected to nothing.
- **The background** is the canvas's own dark colour with a thin border, on a light page too. *Why:* the signal colours are chosen for a dark canvas, and several are hard to see on white.

The same patch always gives the same bytes.

The SVG carries a title (the patch name) and a description in words, from the patch's structure: "6 modules. MIDI Note to Add to Sine to Amplifier to Audio Out. Sine feeds back to Add through Scale." A loop is said from the module where it starts, so "through" never names the module that feeds back or the one it goes back to: "Osc to Mixer. Mixer feeds back to itself through Filter and Delay."

On the site, the picture has a short text alternative, "How the modules of Drifting drone are connected", and the description is in words on the page under it, folded away, one sentence per line, when it is long. A line says that dashed lines are modulation, when there are any. *Why:* a screen reader does not read the description inside an SVG that a page shows as an image. A picture wider than the page scrolls sideways in its own box, which takes the keyboard focus and has a name, and is never squeezed.

The app draws the same picture itself from the patch file, with the same layout code, so it needs no SVG reader. Its pane is narrow and does not scroll, so there a name that does not fit at 11 px is left out.

### In the app

File > Browse patch library opens the library browser. It looks and works like [your patches browser](patch-metadata.md#your-patches-browser): the same search field, filters, keys, and screen reader roles, with the dialog named "Patch library". The app never writes to the library: it browses, opens, and saves to the player's own folders.

- **Loading:** opening the browser downloads the index, off the UI thread. The status line says "Reading the patch library" until it arrives. Rows show the name, tags, licence, and the credited names.
- **Search** matches the name, tags, and credited names, ignoring case. It does not match the description, which is not in the index. The author, tag, and licence filters work as in your patches browser.
- **The highlighted patch** has a detail area beside the list: its description, its credits as above, the modules it uses, and its picture. The app fetches the detail file and then the patch file for the picture when a row has stayed highlighted for a moment (about 300 ms), so moving through the list with the keys does not fetch every row. Until they arrive the area says "Loading". A screen reader reads the detail area as the highlighted row's description.
- **A patch this app cannot open** (its detail file names a module this build does not have) shows "Needs a newer LoomDSP" and the missing modules in the detail area, and Open does nothing but say so. The row itself cannot show this, since the index does not list modules.
- **Opening a patch** (Enter or a double-click) downloads the patch file if it is not already here, checks its hash against the detail file, and opens it as Open does, asking first about unsaved changes. It opens as a new, unsaved patch with no file, named "<name> (library)" in the title, so Save asks where to keep it, starting in the library folder of your patches.
- **No network:** the browser shows the last index it cached, and says when it was read. A patch whose files are cached shows and opens from the cache. A patch not yet downloaded shows "Not downloaded" and does not open. With no cache at all, the browser says "The patch library could not be reached" and offers **Try again**.
- **The library address** is a preference, **Patch library address**, in [preferences](preferences.md). By default it is the project site's `/library/`. It may name another `https://` address, so a fork or a school can host its own copy, or a folder on this computer, which tests and library authors use. The browser reads `index.json` from there, and the paths in the files from there on. A changed address starts a new cache.
- **The cache** is kept in the app's cache folder. It holds the index, and the detail, patch, and picture files of each patch the player has looked at. A new index replaces the old one; a detail or patch file is downloaded again when the index's build time is newer than the cached copy's.

## Rules

1. **The library is tested with the code.** CI loads every library patch and fails when one does not load or uses a module the build lacks. *Why:* a module rename in the alpha must not break the library unseen.
2. **Authors are who made the LoomDSP patch.** A person the idea came from is never listed in `authors` for a patch they did not make. *Why:* listing them would say they made it, which is false (ADR-0085).
3. **Every credit says the person did not make the patch and does not endorse LoomDSP.** The same sentence everywhere the site and the app show it. *Why:* a credit must never read as authorship or endorsement.
4. **A credit links only to the work, and copies nothing of it but the title.** No photos, logos, artwork, video stills, or text from their work, and the description is in our own words. *Why:* credit points to their work; it does not copy it (ADR-0018).
5. **Role-played reviews stay internal.** A review written in the voice of a real person is a working note. It is never published or quoted as their opinion. *Why:* putting words in a real person's mouth misleads readers and can harm them.
6. **A person who asks not to be named is removed in one change**, from every credit. *Why:* credit is for their benefit; they decide whether they want it.
7. **The app reads the library only when asked.** No request goes out until the player opens the library browser. The requests carry no data about the player. *Why:* the app is used offline and on stage, and it collects nothing about the player.
8. **A downloaded patch is checked against the hash in its detail file** and parsed like any other untrusted file. *Why:* a file that changed in transit or in a cache must not open as if it were the library's.
9. **The library is read-only from the app.** Nothing in the app uploads or saves to the library. *Why:* the library is changed by pull requests, where CI tests it and people review it.
10. **The index and detail files are versioned.** `format` starts at 1. An app that reads a higher format says "This patch library needs a newer LoomDSP". *Why:* the files can grow without breaking older apps in silence.
11. **The index stays small.** It holds only what search and the filters need. Anything shown for one patch at a time goes in its detail file. *Why:* the whole index is downloaded every time the browser opens, so it must stay cheap as the library grows.
12. **The app bundles no library patches.** The built-in sub-patches stay in the app, because the module browser lists them as building blocks. *Why:* the library grows every week; the bundle should not grow with it, and one place for each patch means no copies to keep in step.

## Acceptance criteria

- [x] A patch with a `credit_to` list keeps it exactly through load and save, and a patch without one saves no empty field (`credits_survive_load_and_save_exactly`, `a_patch_without_metadata_writes_no_new_fields`).
- [x] Patch info shows **Credit to** with each credit's name, work, and link, and edits it one credit per card (`crates/loom-app/src/patch_info/credits/tests.rs`).
- [x] A sub-patch keeps its credits through insert, load, and save, and patch info shows them in full (`inserting_a_file_as_a_copy_makes_a_tile_with_its_ports`, `the_credits_of_parts_are_shown_and_kept`).
- [x] CI fails when a library patch does not load (`crates/loom-modules/tests/patches.rs`, `crates/loom-patch/tests/malformed.rs`), or lacks the library metadata (`crates/loom-patch/src/tests.rs`).
- [x] `loom picture` writes an SVG with the patch name as its title and a description in words, for a patch with saved positions and one without (`picture_writes_a_titled_svg` in `loom-cli`, `a_picture_needs_no_positions_and_is_stable` in `loom-picture`).
- [x] The picture has the same tiles as the canvas, at the same places and sizes, and joins the same pairs, for every library patch (`the_picture_has_the_tiles_of_the_canvas` in `loom-app`).
- [x] `loom library build` writes the index, and a detail file, patch file, and picture per patch (`the_library_build_writes_each_picture`); the Astro build writes a page per patch and the list page (the Pages workflow).
- [ ] The index holds only the fields listed above, and every detail file opens its patch with no index.
- [ ] Every credit on the site and in the app shows the fixed sentence of rule 3.
- [ ] The library browser lists the index, searches and filters it as described, and opens a patch as a new unsaved patch.
- [ ] Holding a row highlighted fetches its detail file and patch file once; moving through rows quickly fetches none of the rows passed over.
- [ ] A patch whose hash does not match does not open, and the browser says why.
- [ ] A patch whose detail names a module this build lacks shows the missing modules and does not open.
- [ ] With no network, the browser shows the cached index and opens cached patches.
- [ ] No network request is made before the library browser is opened.
- [ ] The browser reads the library from the address in preferences, including a folder on this computer.

## Out of scope

- **Saving or uploading to the library from the app** (rule 10).
- **Community submissions** from outside the project, and review of them. The library holds patches made by LoomDSP contributors for now.
- **Patches with embedded audio** (FR-SHARE-01). They join when self-contained files exist.
- **Lessons and guided steps** for the learning library (#240). This spec gives the shelf; #240 decides what a lesson adds to a patch.
- **Rendered audio previews** on the site.
- **Pictures of sub-patch insides.** The picture draws the top level only.
- **An Open in LoomDSP link** (`loomdsp://`) that starts the desktop app on a patch from the site. It needs a URL handler on each platform. The site's patch page offers a download instead.
- **Pages for each credited person.** A credit links to the work itself.
