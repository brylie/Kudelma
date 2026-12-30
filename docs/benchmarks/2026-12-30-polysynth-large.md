# Layered polysynth: back within its budget

On 2026-12-30 the layered polysynth, the second reference patch of [NFR-PERF-01](../product/non-functional-requirements.md#performance-perf), took 33.7% of real time, over the budget of 25%. With the change this record belongs to, it takes **19.0%**, and every patch gives the same samples as before, bit for bit.

- **Machine:** Apple M1 Pro, MacBookPro18,1 (10 cores, 32 GB). The maintainer's laptop, the same machine as [the first record](2026-11-16-polysynth-large.md).
- **Build:** `cargo bench`, the release profile, Rust 1.100.1. "Before" is `main` at `dcdf560db`.
- **Engine:** `EngineConfig::default()`: 48 kHz, 128-frame blocks, output safety at Low latency, as the app plays.

## Results

The mean per block with 8 notes held ([polyphony rule 29](../design/polyphony.md#cost)). The old and the new build ran in turns, three times each. The table gives the slowest of the three.

| Patch | Before | After | Share before | Share after |
|---|---:|---:|---:|---:|
| Polysynth, as shipped | 120.7 µs | 74.9 µs | 4.53% | 2.81% |
| Polysynth, Quietest with the `level` loop | 150.1 µs | 103.4 µs | 5.63% | 3.88% |
| Layered polysynth | 898.1 µs | 507.7 µs | 33.68% | 19.04% |

Over the 82 patches of the patch library, a render takes 20% fewer instructions on average (the geometric mean). The layered polysynth takes 44% fewer. No patch takes more than 0.2% more.

## Why it had grown

No single change did it. The same patch on this machine, built from older commits and measured on the same busy evening:

| Commit from | Share of real time |
|---|---:|
| 2026-11-16 | 19.5% |
| 2026-12-05 | 22.7% |
| 2026-12-15 | 31.0% |
| 2026-12-30 | 33.2% |

Between those dates modules gained features, such as four outputs on the LFO, key track on the filters, and a pitch conversion that gives the same bits on every machine. Each did its work on every frame, also when nothing used it.

## What changed

The modules skip work that changes no sample ([architecture](../dev/architecture.md#describing-a-module)):

- An LFO works out only the waves that something reads.
- A pitch, a cutoff, or a curve that stays the same is converted once.
- One that moves on every frame is converted eight frames at a time.
- A module whose settings are at rest reads them once per call.
- The Phase Generator runs its phase and its trigger in a loop each while Reset stays low.

## How the sound was checked

All 134 patches of the library, the examples, the built-in sub-patches, and the website were rendered with both builds, four notes one after another, at 128 and at 37 frames per buffer. Every file was the same, byte for byte. 25 of them are silent when played alone. `tests/settings_at_rest.rs` compares the shorter loops with the full ones, also while a knob turns. `tests/unread_outputs.rs` patches into a skipped LFO wave while it plays.

## How much to trust it

The laptop was busy: the load average was between 9 and 15. The three rounds agree within 1%. Processor cycles for a fixed number of blocks tell the same story and depend less on other work: 3,100 to 3,460 thousand per block before, and 1,860 to 1,970 after.

## How to run it

```sh
cargo bench -p kudelma-modules --bench engine -- polysynth
```

The lines print after criterion's results.
