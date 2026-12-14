# Patch Library Specification

A growing set of patches, kept in this repository and published on the project site, that players browse on the web and open in the app, each with a small picture of the patch and credit to the people whose work inspired it.

- **Kind:** living specification.
- **Status:** Draft
- **Decision behind it:** [ADR-0084](../adr/0084-the-patch-library-is-served-as-static-files-from-the-project-site.md) (where the library lives), [ADR-0085](../adr/0085-a-patch-credits-a-real-person-as-inspiration-never-as-author.md) (credit as inspiration).
- **Use case and requirements:** UC7, UC9, FR-SHARE-02, FR-SHARE-04, FR-SHARE-07, FR-SHARE-08, FR-SHARE-09.
- **Background:** [Licences for shared patches](../learn/patch-licences.md).
- **Prior art:** package registries publish a static index file that clients download and search locally. Academic citation separates who wrote a work from whose work it builds on. We use both ideas in our own words.
- **Issues:** [#240](https://github.com/brylie/LoomDSP/issues/240) (learning library), [#247](https://github.com/brylie/LoomDSP/issues/247) (library filters).
- **Code:** not built yet.

<!-- Spec first: agree on this before building. Keep it true as the code is
     built. See README.md in this folder. -->

## Goal

"I watched a tutorial about a self-playing patch and want to try the idea in LoomDSP. I find a patch inspired by that tutorial on the LoomDSP site, I see a picture of how it is wired, and I open it in the app with one click. The page tells me whose tutorial inspired it and links to their channel."

And for the project: "We build a patch after a tutorial, to test that LoomDSP can do what that patch maker does. The patch joins the library the day it merges, with credit to the person whose idea it was, and without saying they made it."

## Terms

- **Library:** the `library/` folder of this repository, and its published copy on the project site.
- **Library patch:** a patch file in `library/patches/`.
- **Creator:** a real person or group whose published work inspired a library patch.
- **Inspiration:** a credit in a patch that names a creator and the work that inspired it. It is not authorship.
- **Index:** one file on the site that lists every library patch with its metadata.
- **Picture:** a small drawing of a patch, made when the site is built: the modules as tiles with their family icons and names, and the cables between them, with no controls.

The player's own folder of patches is "your patches" in this spec, as in [patch metadata](patch-metadata.md#your-patches-browser), so it is not confused with this library.

## Behaviour

### In the repository

```text
library/
  patches/
    fm-feedback.ron
    drifting-drone.ron
    ...
  creators.ron
```

A library patch is a normal patch file. Its metadata follows these rules:

- `name`, `description`, `tags`, and `license` are filled in. The licence is `CC0-1.0`, as the examples have today (ADR-0023).
- `authors` is `["LoomDSP contributors"]`.
- `inspiration` is filled in when the patch was built after someone's published work, and left out otherwise.

### The inspiration field

A new field of `Metadata`, next to `authors`. It is a list, left out of the file when empty, as the other metadata fields are:

```ron
metadata: Metadata(
    name: "Drifting drone",
    description: "Three slow oscillators that tune each other, so the chord never settles.",
    authors: ["LoomDSP contributors"],
    inspiration: [
        Inspiration(
            creator: "ada-example",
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
| `creator` | The creator's key in the library's creators file. Optional: a patch outside the library may leave it out. |
| `name` | The creator's name, as they publish under it. Required. |
| `work` | The title of the published work that inspired the patch, as its creator titled it. Optional. |
| `url` | A link to that work, on a channel the creator runs. Optional. |

The name and link are in the patch itself, so the credit survives when the file travels. The app shows the field in patch info, under the authors, as **Inspired by** with the name, the work, and the link as text. It is edited there like the authors: one credit per row.

### The creators file

`library/creators.ron` holds one entry per creator:

```ron
[
    Creator(
        key: "ada-example",
        name: "Ada Example",
        links: [
            ("Video channel", "https://video.example/@ada-example"),
            ("Website", "https://ada.example"),
            ("Supporter page", "https://support.example/ada-example"),
        ],
    ),
]
```

Only official links go here: channels and pages the creator runs, in the order they list them. No photos, logos, or text of theirs.

### The published site

The site build runs the `loom` command-line tool over `library/` and writes:

| Path | What it holds |
|---|---|
| `/library/index.json` | The index (below). |
| `/library/patches/<stem>.ron` | Each patch file, unchanged. |
| `/library/pictures/<stem>.svg` | Each patch's picture. |
| `/library/<stem>/` | A page for each patch: its name, picture, description, tags, licence, the modules it uses, its credits, a download link, and an **Open in LoomDSP** link. |
| `/library/` | A page listing every patch, with picture, name, and short description, and the same author, tag, and licence filters as [patch metadata](patch-metadata.md#patch-browser-filters). |
| `/library/creators/<key>/` | A page for each creator: their name, their official links, and the library patches their work inspired. |

Every page that shows a credit shows it the same way:

> Inspired by *Patches that tune themselves* by [Ada Example](/library/creators/ada-example/). Ada Example did not make this patch and does not endorse LoomDSP.

A creator's page starts with: "LoomDSP patches inspired by the work of Ada Example. Ada Example did not make these patches and does not endorse LoomDSP. Find their own work here:", then their links.

### The index

`index.json` is one JSON object:

```json
{
  "format": 1,
  "built": "2026-12-14T10:00:00Z",
  "patches": [
    {
      "stem": "drifting-drone",
      "name": "Drifting drone",
      "description": "Three slow oscillators that tune each other, so the chord never settles.",
      "authors": ["LoomDSP contributors"],
      "inspiration": [{"creator": "ada-example", "name": "Ada Example", "work": "Patches that tune themselves", "url": "https://video.example/watch/abc123"}],
      "tags": ["drone", "generative"],
      "license": "CC0-1.0",
      "modules": ["loom.osc.sine@1", "loom.io.audio-out@1"],
      "file": "patches/drifting-drone.ron",
      "picture": "pictures/drifting-drone.svg",
      "bytes": 2310,
      "sha256": "…"
    }
  ],
  "creators": [
    {"key": "ada-example", "name": "Ada Example", "links": [["Video channel", "https://video.example/@ada-example"]]}
  ]
}
```

Paths are relative to the index, so the library can move to another host unchanged.

### The picture

`loom picture <patch> -o <file.svg>` draws the top level of a patch as the [map](canvas-accessibility.md) draws it: each module as a tile with its [family icon](visual-system.md#family-icons) and name, and each cable as a line from tile to tile. It draws no knobs, jacks, or faces. Modules without a saved position are placed by [automatic placement](auto-placement.md), as the app places them. Colours and sizes come from the style tokens.

The SVG carries a title (the patch name) and a description in words, from the patch map's structure: "5 modules. MIDI Note to Add to Sine to Amplifier to Audio Out. Sine feeds back to Add through Scale." A sub-patch is one tile with its name.

### In the app

The library browser opens from File > Browse library. It looks and works like [your patches browser](patch-metadata.md#your-patches-browser): the same search, filters, keys, and screen reader names, with the dialog named "Library". Each row adds the picture and the **Inspired by** names.

- **Loading:** opening the browser downloads the index, off the UI thread. Rows appear when it arrives. The status line says "Reading the library" while it loads.
- **Opening a patch** downloads the patch file, checks its hash against the index, and opens it as Open does, asking first about unsaved changes. The patch opens as a new, unsaved patch with no file, so Save asks where to keep it.
- **A patch this app cannot open** (it uses modules this build does not have) is listed with "Needs a newer LoomDSP" and the missing modules, and does not open.
- **No network:** the browser shows the last index it cached, and says when it was read. A patch already downloaded opens from the cache. A patch not yet downloaded shows "Not downloaded" and does not open. With no cache at all, the browser says "The library could not be reached" and offers **Try again**.
- **An Open in LoomDSP link** on the site opens the app with that patch, through a `loomdsp://library/<stem>` link the app registers. The app reads the stem, then downloads as above.

## Rules

1. **The library is tested with the code.** CI loads every library patch, as it loads the examples today, and fails when one does not load or uses a module the build lacks. *Why:* a module rename in the alpha must not break the library unseen.
2. **Authors are who made the LoomDSP patch.** A creator is never listed in `authors` for a patch they did not make. *Why:* listing them would say they made it, which is false (ADR-0085).
3. **Every inspiration in a library patch names a creator in the creators file.** CI fails on an unknown key or a creators entry no patch credits. *Why:* every credit then links to a page with the creator's own links, and no page credits no one.
4. **Every credit says the creator did not make the patch and does not endorse LoomDSP.** The same sentence everywhere it is shown on the site. *Why:* a credit must never read as authorship or endorsement.
5. **Only official links, and nothing of theirs but the title.** No photos, logos, artwork, video stills, or text from the creator's work, and the description is in our own words. *Why:* credit points to their work; it does not copy it (ADR-0018).
6. **Role-played reviews stay internal.** A review written in the voice of a real person is a working note. It is never published or quoted as their opinion. *Why:* putting words in a real person's mouth misleads readers and can harm them.
7. **A creator who asks not to be named is removed in one change**, from the creators file and every credit. *Why:* credit is for their benefit; they decide whether they want it.
8. **The app reads the library only when asked.** No request goes out until the player opens the library browser or a library link. The request carries no data about the player. *Why:* the app is used offline and on stage, and it collects nothing about the player.
9. **A downloaded patch is checked against its hash** and parsed like any other untrusted file. *Why:* a file that changed in transit or in a cache must not open as if it were the library's.
10. **The index is versioned.** `format` starts at 1. An app that reads a higher format says "This library needs a newer LoomDSP". *Why:* the index can grow without breaking older apps in silence.

## Acceptance criteria

- [ ] A patch with an `inspiration` list keeps it exactly through load and save, and a patch without one saves no empty field.
- [ ] Patch info shows **Inspired by** with each credit's name, work, and link, and edits it one credit per row.
- [ ] CI fails when a library patch does not load, credits an unknown creator key, or when a creator entry is credited by no patch.
- [ ] `loom picture` writes an SVG with the patch name as its title and a description in words, for a patch with saved positions and one without.
- [ ] The site build writes the index, every patch, every picture, a page per patch, the list page, and a page per creator.
- [ ] Every credit on the site shows the fixed sentence of rule 4.
- [ ] The library browser lists the index, filters it as your patches browser does, and opens a patch as a new unsaved patch.
- [ ] A patch whose hash does not match does not open, and the browser says why.
- [ ] A patch that needs a module this build lacks is listed with the missing modules and does not open.
- [ ] With no network, the browser shows the cached index and opens cached patches.
- [ ] No network request is made before the library browser or a library link is opened.

## Out of scope

- **Community submissions** from outside the project, and review of them. The library holds patches made by LoomDSP contributors for now.
- **Patches with embedded audio** (FR-SHARE-01). They join when self-contained files exist.
- **Lessons and guided steps** for the learning library (#240). This spec gives the shelf; #240 decides what a lesson adds to a patch.
- **Rendered audio previews** on the site.
- **Pictures of sub-patch insides.** The picture draws the top level only.
- **Uploading from the app.**

## Open points

1. **The site build.** The site is plain HTML with no build step today. The library needs one: either the Pages workflow runs `loom` to write the pages from templates, or the site moves to a static site generator that reads the index. Leaning: let `loom` write the index and pictures, and choose the page generator separately, since either can read the index.
2. **The creators file format.** RON matches the patches and needs no new parser. YAML was the first idea. Leaning: RON.
3. **Tell creators first?** We could write to each creator before naming them, or name them and honour rule 7 on request. Leaning: name them, with a contact line on each creator page; Brylie to decide.
4. **Which patches move.** Leaning: all of `examples/patches` moves to `library/patches`. Tests that load a fixed example read it from its new path.
5. **The link scheme.** `loomdsp://` needs the desktop app to register a URL handler on each platform. The web build opens the patch directly. Until the handler exists, the site's button is a plain download.
6. **Where the app reads from.** A fixed URL on the project site, or a preference that names it so a fork or a school can host its own. Leaning: a preference with the project site as its default.
