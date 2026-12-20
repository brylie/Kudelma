# ADR-0098: The interface is set in a bundled font

- **Status:** Accepted
- **Date:** 2026-12-20
- **Related requirements:** NFR-OSS-01, NFR-OSS-02, NFR-UX-04
- **Related:** [ADR-0006](0006-dependency-and-licence-policy.md) (licences; this ADR is the written review it asks for a licence not on its list), [ADR-0041](0041-own-ui-layer.md) (our own UI layer), [ADR-0054](0054-one-style-definition-in-its-own-crate.md) (one style definition)
- **Specification:** [UI layer, section 8, rule 6](../design/ui-layer.md#8-text-input-and-ime), [Visual system, The style definition](../design/visual-system.md#the-style-definition)

## Context

The UI set its text in the system's interface font: SF on macOS, Segoe UI on Windows, and whatever fontconfig calls `system-ui` on Linux. The web build has no system fonts at all. Text widths differed by a few percent from one machine to the next, so layout, cut labels, and hit tests did too. Tests that check whether a text fits could only check relations, or use a fixed measure that reads no font. The calmer controls (#1293) failed on Linux CI for this reason: a status bar and a menu note that fit on macOS did not fit in the Linux font.

Brylie asked to bundle a font, "one that perhaps supports i18n" (2026-12-20).

## Options considered

The need: a permissive licence, Latin with Latin Extended, Greek and Cyrillic, good legibility at 12 to 14 px, tabular figures (the UI sets `tnum`), and a size that suits a portable build, wasm included.

1. **Keep the system font.** No cost in size, and the app matches the platform. Text measures differently on every machine, and the web build has no font to fall back to.
2. **Inter 4.1** (SIL OFL 1.1). Drawn for screen interfaces at small sizes. Latin with Latin Extended and Vietnamese, Greek, Cyrillic. Tabular figures. One variable file covers every weight: 880 KB.
3. **Noto Sans 2.015** (SIL OFL 1.1). The same scripts, plus IPA. One variable file: 1.6 MB. Its sister families cover most other scripts, but each is a file of its own (CJK alone is over 15 MB), so Noto Sans by itself covers no more than Inter.
4. **Source Sans 3, IBM Plex Sans** (SIL OFL 1.1). Both cover Latin, Greek and Cyrillic. Neither is tuned for small UI sizes as Inter is; Plex is wider and has more character than a calm UI wants.
5. **Atkinson Hyperlegible Next** (SIL OFL 1.1). Very legible, but Latin only.

## Decision

Option 2: **the interface is set in Inter 4.1, bundled with LoomDSP.**

- **One variable file,** `InterVariable.ttf`, compiled into `loom-ui` with `include_bytes!`, unmodified: no subsetting, no renaming. It gives the UI's three weights (400, 500, 700) from its weight axis. Its optical size axis stays at its default, the text design.
- **The file is committed to the repository,** with its licence and its credit, not downloaded when the code builds (Brylie, 2026-12-20). *Why:* a download in a build script fails with no network, in sandboxed and packaged builds, and when a URL moves, and it would need a pinned checksum and a cache of its own. The file is 880 KB, under the repository's 1 MB limit for a file, and changes only when we choose another font. The credit is in `crates/loom-ui/fonts/inter/README.md` and in the main README.
- **It goes first in `system-ui`,** the generic family the typesetter asks for. The system's own interface families stay after it, so a letter Inter lacks falls back to the system's fonts as before.
- **The family is a style token,** `type_scale.family`, of a new kind, font family. A test in `loom-app` holds it equal to the family `loom-ui` bundles.
- **All text uses tabular figures.** Inter's default digits are proportional, so the typesetter turns on `tnum` for every run, and a number that changes keeps its width wherever it shows (designer, 2026-12-20; module-faces.md, rule 8). Text styles have no switch for it.
- **No monospace face is bundled.** Only code spans in help use one, and they keep the system's monospace. A screen whose layout depends on monospace widths would need one.
- **No italic is bundled.** The UI sets no italic.

### The licence review (ADR-0006)

The SIL Open Font License 1.1 is not on ADR-0006's allow list, which was written for code. This is the written review that ADR asks for.

- The OFL lets anyone use, bundle, and redistribute the font with any software, commercial or not. Its copyleft covers only the font itself: a changed font must stay under the OFL. It does not reach the program that bundles it, nor a patch, a plugin, or a picture made with it.
- The conditions: the font may not be sold by itself, the licence and copyright notice ship with it, and a changed version may not use a Reserved Font Name. Inter's licence reserves no name. We ship the file unmodified, with `OFL.txt` beside it in `crates/loom-ui/fonts/inter/`.
- Exported plugins that draw text with `loom-ui` carry the font too, so they carry its licence. The licence file and the credit in the fonts' README go with any build that bundles the file.
- OFL 1.1 is allowed for font files that LoomDSP bundles, unmodified, with their licence. It is still not allowed for code. `cargo-deny` checks crates only, so this rule is checked by review.

## Consequences

- Text measures the same on macOS, Windows, Linux, and the web, for every letter Inter covers. A test pins exact widths, and passes on macOS and on Linux CI alike. Fit tests can measure real text.
- The look changes on every platform: text no longer matches the system's own apps. Brylie accepted this with the request.
- `loom-ui` grows by 880 KB, and so does the wasm build.
- Letters outside Inter's scripts still come from system fonts: CJK, Arabic, Hebrew, Devanagari, Thai, and other scripts, and symbols Inter lacks. Their widths still differ by platform. The web build has no system fonts, so those scripts show no glyphs there until a fallback font is bundled for them. This matters once the UI is translated into such a script.
- A theme may name another family only once `loom-ui` bundles it.
