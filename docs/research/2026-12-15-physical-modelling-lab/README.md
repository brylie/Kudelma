# Instrument Lab Prototype

Throwaway code behind the [physical modelling snapshot](../2026-12-15-physical-modelling.md): eight instrument prototypes, their checks, and a page that plays them live. It is evidence, not a design, and not part of the workspace. It uses only Rust's standard library. The [instrument lab](../../design/instrument-lab.md) has since taken its place; use that.

To run it, outside the repository:

1. Make a crate named `lab` whose `[lib]` has `crate-type = ["cdylib", "rlib"]`. Put `lib.rs` and `main.rs` in its `src`, and make a folder `wav`.
2. `cargo run --release` prints the checks and costs, and writes the sounds to `wav`.
3. `cargo build --release --lib --target wasm32-unknown-unknown` builds the browser part.
4. In `page.html`, replace `@@WASM@@` with the built `lab.wasm` as base64, and open the page in a browser.
