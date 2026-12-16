# ADR-0089: The website plays a patch with the real engine, before any web editor

- **Status:** Accepted
- **Date:** 2026-12-16
- **Related requirements:** FR-APP-02, NFR-PORT-01, NFR-PORT-02, NFR-WEB-02, NFR-WEB-03, NFR-WEB-04
- **Related decisions:** [ADR-0003](0003-single-worklet-web-runtime.md) (one WebAssembly instance in one AudioWorklet)
- **Specification:** [Web player](../design/web-player.md)
- **Refines:** [ADR-0026](0026-browser-demo-feasibility.md): its option 4, the small engine-only page, is built now and not after P3.

## Context

There is no release to download yet, so most visitors of the website cannot try LoomDSP. Brylie asked on 2026-12-16 for a web version on the site where possible, also to move the WebAssembly work forward.

ADR-0026 planned a small page that runs one fixed patch in an AudioWorklet with a few plain controls, as a spike after P3. Two things have changed since. The instrument lab runs our algorithms in an AudioWorklet, so the way to do it is known. And a patch can be read from text and prepared with no files, so the engine needs no change.

A browser version of the patch canvas is a different and much larger task. It needs a web driver for the UI layer, with the accessibility tree in the page ([#911](https://github.com/brylie/LoomDSP/issues/911)).

## Options considered

1. **Wait for the canvas.** One web version, done once. Visitors try nothing until then, and the engine stays untested in browsers.
2. **The engine only, on the website.** Real sound that visitors can change, with HTML controls. It is not an editor, and the page must say so.
3. **More recorded clips.** The site has these too. They show how a patch sounds, but not that it is alive.

## Decision

Option 2. The front page of the website plays one patch of the library with the whole engine and every module, compiled to WebAssembly, in one AudioWorklet as ADR-0003 describes. A few sliders turn the patch's own parameters.

It is a demonstration, not a supported runtime. Nothing else may come to depend on its calls. ADR-0003 stays deferred for the browser app and for export.

## Consequences

- A visitor can play a living patch with no install.
- Every publish of the site builds and ships the engine for the web, so a change that breaks it there shows early.
- The engine's file, about 1.3 MB compressed, is inside the 2 MB of NFR-WEB-03 with every module in it. It is downloaded only when a visitor presses Start.
- The sound is not bit-identical to the desktop's. Over 24 seconds the largest difference of a sample was 0.009 for this patch and 0.12 for another. The likely cause, not tested, is that the platforms' maths functions differ in their last digits. This conflicts with [vision](../product/vision.md) principle 15, the same patch giving the same sound bit for bit on any computer. The player does not keep that promise yet, and the principle stands. `loom_dsp::exact`, which gives the same bits on every machine, is the existing way to close the gap.
- `loom-web` is one more crate to keep building.
