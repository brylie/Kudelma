# The local test run: optimised UI and third-party crates

On 2026-12-15, a full local test run fell from **about 199 s to about 154 s**, and its CPU time from **1,390 s to 992 s** (29% less). Three changes did it: third-party and UI crates are optimised in test builds, the canvas no longer reads every style token for each model, and the example patch check runs in six parts. A clean build with no compile cache takes 112 s longer.

## What was measured

All runs were on macOS 27.0, an Apple M1 Pro with 10 cores and 32 GB of memory, with Rust 1.100. Other agents worked on the same machine, so each result gives its load average. User and system CPU time and instruction counts depend much less on the load than wall time does, so compare those first.

1. **Full runs:** `python3 scripts/test_run.py --all` with the tests already built, in the order before, after, before, after. None of them waited in the queue.
2. **A sample:** every 12th test of `loom-app` (288 tests), one process at a time, with `/usr/bin/time -l` for the instruction count. It compares profile settings.
3. **Rebuilds:** one constant added to `loom-app` or `loom-core`, then every test binary built.
4. **Clean builds:** `cargo nextest run --workspace --no-run` into an empty folder, with sccache off.

## Results

### Full runs

| Run | Load at start | Wall | User + system CPU | Tests |
|---|---:|---:|---:|---:|
| Before, 1 | 21 | 197.7 s | 1,391 s | 10,484 |
| After, 1 | 15 | 156.9 s | 991 s | 10,492 |
| Before, 2 | 21 | 199.8 s | 1,388 s | 10,484 |
| After, 2 | 53 | 151.4 s | 994 s | 10,492 |

Every test passed in all four. After has eight more tests: the parts of the example patch check, the test that the parts hold every patch, and two for the style.

### Profile settings

| Setting | `loom-app` sample, CPU | Instructions | Rebuild after a `loom-app` edit, CPU | After a `loom-core` edit, CPU |
|---|---:|---:|---:|---:|
| Before | 52.6 s | 525 G | 46 s | 102 s |
| The six UI crates at level 1 | 38.0 s | 333 G | 55 s | 107 s |
| **And third-party crates at level 2** | **22.5 s** | **246 G** | **50 s** | **105 s** |
| And `loom-app` at level 1 | 19.0 s | 227 G | 46 s | 103 s |
| The chosen setting, with the style change | 17.0 to 20.5 s | 222 G | 42 s | 91 s |

The load was 18 to 73 during these builds, so differences of a few seconds between rebuilds are noise.

### Clean build

| | Wall | User + system CPU | `debug` folder |
|---|---:|---:|---:|
| Before (load 26) | 179 s | 720 s | 8.5 GB |
| After (load 22) | 291 s | 1,324 s | 7.7 GB |

## Reading the results

- **The engine crates were already optimised.** `loom-core`, `loom-dsp`, `loom-modules`, and the others have built at level 3 in tests for a long time. Cargo still prints `unoptimized + debuginfo`, because that line describes the profile, not each crate.
- **UI tests had no single slow setup.** A test that opens no window takes about 5 ms. One that opens the headless window took about 0.25 s of CPU, spread over layout, text shaping, and drawing, all unoptimised.
- **The style fingerprint was 29% of the test thread's time** in the outline tests. The app sets its style on every canvas model, and each time the model read every token to make the key of its cached builds. Now a model that gets the style it already has keeps its key. The app saves the same work in each turn.
- **The example patch check** renders all 63 patches at four buffer sizes, and 92% of its time is rendering. It took 12 to 24 s as one test. In six parts, the slowest took 2 to 4 s.
- **The clean build's extra 600 s of CPU** pays for itself in about one and a half full runs. It is paid when the toolchain or a dependency changes, and sccache shares the result between worktrees.

## Waiting in the queue

From devtel, full runs per day:

| Day | Runs that asked for a slot | Waited, total | Full runs, total | Median full run |
|---|---:|---:|---:|---:|
| 2026-11-28 | 46 | 0 min | 19 min | 40 s |
| 2026-12-08 | 135 | 361 min | 301 min | 149 s |
| 2026-12-13 | 166 | 606 min | 415 min | 165 s |
| 2026-12-14 | 160 | 1,181 min | 570 min | 211 s |
| 2026-12-15 | 58 | 54 min | 296 min | 292 s |

On a busy day, runs wait longer than they test. A shorter run frees the slot sooner, so it shortens the waits too. Nearly every run was a full one (55 of 58 on 2026-12-15); why selection picks so few was not studied.

## Options not taken

- **`loom-app` at level 1.** It saved 3.5 s of the sample's 22.5 s, and it is the largest crate and the one edited most.
- **Fewer codegen units for the engine crates.** With one unit, the `loom-modules` sample ran 2% fewer instructions.
- **The module sweeps.** `non_finite`, `extreme`, `copy_state`, and `reset` are now the largest part of the run. They are limited by the modules' own work and by calling a module one frame at a time, which is what they check.
