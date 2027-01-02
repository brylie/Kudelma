# Architecture Review: the whole workspace

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2027-01-01, on `main` at 103cc26 (after #1516).
- **Follows:** [Workspace maintainability review](2026-12-workspace-architecture-review.md) (2026-12-07, at 003f13d64).
- **Used by:** to be filled in after filing.

This is the monthly review of the whole workspace. It asks what changed since December: which findings are fixed, which issues that fed are still open, and what is new. The crates were named `loom-*` in the December snapshot and are `kudelma-*` now, so paths there have moved. The clone for this run holds only 50 commits (2026-12-28 to 2027-01-01), so the script's 90-day churn list shows the newest work, not a full quarter.

## Method

- Ran `python3 .claude/skills/review-architecture/scripts/measure.py` at 103cc26. It counts 909,301 Rust lines including tests. The biggest crates are `kudelma-app` (291,273), `kudelma-modules` (183,638), `kudelma-canvas` (109,238), `kudelma-core` (69,065), and `kudelma-dsp` (66,386). `rust-code-analysis-cli` is not installed here, so the script printed no function tables. Function lengths below come from reading the code.
- Read AGENTS.md, the lenses reference, the December snapshot (its Deliberate and Stale sections), and the open issue list. Checked the state of #1096 to #1105, #494, #626, and #889 through the API.
- Five read-only subagents each read one crate group: `kudelma-app`; the UI crates (`canvas`, `ui`, `ui-core`, `style`, `picture`); `core`, `rt`, `dsp`, `midi`, `theory`, `codecs`; `patch`, `host-desktop`, `cli`, `analysis`, `test`, `web`, `lab`; and `kudelma-modules`. Each returned candidates with a `path:line` and a consequence.
- **Re-read by me at this commit:** findings 2 (`scene.rs:585`), 3 (`input.rs:2404`, `grid_input.rs:436`), 4 (`subscriptions.rs:813-857`), 5 (`recovery.rs:255-300`), the pointer check in finding 1 (`schedule.rs:520`, `build.rs:195`), the `eq.rs` indices in finding 12, the harness line (`span.rs:241`), the `flatten_level` merge (`flatten.rs:1121`), and the `unsafe` at `engine.rs:1303`.
- **Rest on a subagent's read alone:** findings 1 (the `unread.rs` part), 6 to 11, 13 to 16, and every "fixed" or "still there" status for December findings that is not listed above.

## Summary

The engine side is still strong. No reviewer found a lock, allocation, print, clock, or unseeded random source on the audio path, and the portable crates build without `fs`, `process`, `thread`, or `time`. The registry-wide tests cover the new wind family, which was the largest change in the last month. Two December findings are fixed (pointer holds and message classes), and a third is half fixed (key routing in `kudelma-ui`). The weak spot is the same as in December: lists kept by hand where a missing entry still compiles, in `kudelma-canvas`, `kudelma-app`, and now `kudelma-core`'s pointer checks.

Do these first:

1. Make the schedule's pointer check and the new unread-output set one list that every engine reader must join (finding 1). The #1510 change added a second hand-kept list on the audio path.
2. Fix the recovery loop that never gives up and never tells the player when the host has no default output (finding 5). Add it to #1098.
3. Turn the negative widget list and the two face wildcard lists into exhaustive matches (findings 2 and 4), and give double-click one rule (finding 3).

## What to preserve

- **Typed parts behind a flat API (ADR-0034).** `Controller`, `InputSession`, `PatchSession`, and the new `Hold` enum in `kudelma-ui` (`pointer/holds.rs:15`) follow it. The `Hold` fix is a model for the other lists: one enum, one `end_hold` match with no wildcard.
- **One exhaustive classifier.** `message_class.rs` gives `keeps_patch`, `background`, and `frame` from one `Message::class()` with no wildcard. Copy this shape.
- **Shared wind plumbing.** All 18 wind modules share `Source<V,P,K>` and `Instrument`, and the DSP side shares `pipe_state!` and `brass_state!`. No copy with a missing fix was found. The registry-wide tests (`param_glide.rs`, `copy_state.rs`, `reset.rs`, `no_alloc/modules.rs`) cover a new module with no extra work.
- **Real-time discipline.** A full garbage queue leaks and counts instead of freeing on the audio thread (`engine.rs:1085`). Every `unsafe` in `kudelma-host-desktop` has a `// SAFETY:` comment.
- **Layering.** `kudelma-ui-core` has no dependencies, `kudelma-style` depends only on it, and the GPU caches key on scene generation and style (`kudelma-canvas/src/gpu.rs:214-237`).
- **One integration test program in `kudelma-modules`** (`Cargo.toml:15`, `:39-51`).

## Table of findings

| # | Crate | Lens | Finding | Priority | Size |
|---|---|---|---|---|---|
| 1 | kudelma-core | Rules, shape | Two hand-built pointer lists guard the schedule, and the debug check covers only one of them | Medium | M |
| 2 | kudelma-canvas | Shape | `is_control` is a negative list over 29 widget kinds, so a new display widget becomes operable | Medium | S |
| 3 | kudelma-canvas, kudelma-ui | Correctness in plumbing | Double-click is decided at about 14 sites with three rules | Medium | S-M |
| 4 | kudelma-app, kudelma-canvas | Shape | `swings`, `in_own_range`, and the face label and colour lists use wildcards over about 38 face kinds | Medium | S |
| 5 | kudelma-app | Correctness in plumbing | The default-device recovery loop never gives up or tells the player when there is no default output (extends #1098) | Medium | XS |
| 6 | kudelma-app | Hazard | `undo::is_edit` and the `forbidden` guard use `_ => false`, so a new canvas event can change the patch with no undo step | Low | S |
| 7 | kudelma-analysis | Duplication | Two WAV readers and a hand-written RIFF header accept different files | Low | S |
| 8 | kudelma-core | Shape | `process` sets the block length from six sources inline, and one relies on sorted MIDI with no assert | Low | S |
| 9 | kudelma-modules | Shape | Face values are written twice per sax, with two magic divisors | Low | XS |
| 10 | kudelma-modules | Hazard | Three `copy_state_from` idioms, two of them field by field | Low | S |
| 11 | kudelma-modules | Testability | Per-instrument lists for the 18 winds have no completeness test | Low | XS |
| 12 | kudelma-modules | Correctness in plumbing | `eq.rs` reads 11 params by bare position | Low | XS |
| 13 | kudelma-host-desktop, kudelma-cli, kudelma-lab | Correctness | A failed thread spawn reads as a timeout; `MidiIngress::replace` asserts on host state; spawns are unnamed in two places | Low | XS |
| 14 | kudelma-canvas | Performance | `DrawKey` clones and compares the whole `Style` on every sync (unmeasured) | Low | XS |
| 15 | kudelma-canvas | Decision | Escape cancels a drag for 4 of 19 interactions; the spec does not say which | Low | XS |
| 16 | kudelma-app | Correctness | `close_for_new_patch` resets the question counter, which can skip a focus effect | Low | XS |

## What changed since December

**Fixed:**

- **December 1, pointer holds** (#1096, closed). `kudelma-ui/src/pointer/holds.rs:15` has a `Hold` enum and `EndHolds`. `end_hold` (`:82`) matches every pair, and `(Hold::Slide, LayerRose)` and `(Hold::Thumb, LayerRose)` now end the drag (`:120`, `:103`). Callers go through `end_holds` (`runtime.rs:2119` and six more sites).
- **December 2, message classes** (#1097, closed). `kudelma-app/src/message_class.rs` is one exhaustive `Message::class()`. `lib.rs:2460` reads `keeps_patch()`.

**Partly fixed:**

- **December 6, key routing.** The `kudelma-ui` half is one ordered `KEY_ROUTE` (`runtime/key_route.rs:17`) with an exhaustive `key_step` (`runtime.rs:2264`). The canvas half is still a chain in `input/panel_input.rs:640-768`, and `handle.rs:154-190` adds a pre-chain. #494 still names it.
- **December 5, gestures.** Grid, Curve, Crossing, Handle, and Pad have their own `drag_*` and `release_*` files. Wiring, Selecting, Panning, Playing, Holding, and Expose are still inline in `handle` (about 960 lines). `Interaction` grew from 14 to 19 variants, and `drag_cancel.rs:10-40` is a fifth hand-kept site.
- **December 8, `runtime.rs`.** 3,113 to 2,899 lines. `key_route.rs` and `activation.rs` are split out, and widget kinds are one enum. Per-widget handlers (`select_action` `:1537`, `widget_key` `:1644`, `field_action` `:1145`) and `turn` (about 295 lines) are still there.
- **December 4, harness.** `ProcessContext` is built once now (`kudelma-test/src/span.rs:117-125`). But `.with_midi_config` is still applied only in the bundled branch (`span.rs:241`), and `midi_config()` falls back to a default (`kudelma-core/src/module.rs:217-229`). No live bug: the only readers (`kudelma-modules/src/midi.rs:235,332,409,414,455`) use the bundled path. See Already filed.
- **December 9, `Engine`.** `engine.rs` shrank from 1,670 to 1,543 lines because MIDI input-note tracking moved to `engine/input_notes.rs`. The transport driver and MIDI-map runner are still inline (`engine.rs:311-315`, `:613-655`, `:1159`).

**Still there, and worse:**

- **December 15, `check_panel`.** About 575 lines now (was 315), still `Result<(), String>` (`descriptor/panel.rs:1907`). `register` is about 362 lines (was 276).
- **December 10, `flatten_level`.** 389 lines (was 343). The child merge (`flatten.rs:1121-1135`) appends 9 fields by hand, and `Inner` has 16 fields, so about 5 are not merged and nothing marks them as level-local.
- **December 11, `build_with_clock`.** 518 lines (was 486), `scene.rs:2595-3113`. The display collectors are still separate, and `visible_owners()` is called about 20 times in `lib.rs:1798-2170`.
- **December 13, `CanvasInput`.** 58 fields (was 45). Seven `*_key` request fields and seven `last_*click` trackers (`input.rs:1842`).
- **December 16, `Hierarchy`.** 16 `Result<_, String>` signatures in non-test `kudelma-patch` (for example `hierarchy.rs:474`, `collapse.rs:16`, `exposed.rs:323`).

**Looks done, still open:** #889. `kudelma-modules/Cargo.toml:15` sets `autotests = false`, and `:39-51` declares three programs (`integration`, `no_alloc`, `polyphony`). All 112 other `tests/*.rs` files are declared in `tests/main.rs`. The issue also asks for build times in a pull request, which I could not check.

## Findings

### 1. Two hand-built pointer lists guard the schedule, and the debug check covers only one

- **Where:** `kudelma-core/src/compile/schedule.rs:520` (`fade_pointers_inside`), `compile/build.rs:195-199` (its only call), `compile/unread.rs:57-86`, `engine.rs:1330-1332`.
- **Problem:** `fade_pointers_inside` checks `cable_fades` and `reads` only. It does not check `probes`, `pairs`, `taps`, `outputs`, `TransportBuffers`, `active_scale`, or `sources`. #1510 added `unread.rs`, which builds a `HashSet` of every read pointer from twelve lists and skips output that nothing reads.
- **Consequence:** A compiler change that points a probe or pair outside its buffer is undefined behaviour with no debug test failing. A future engine reader that is not added to the `unread.rs` set gets stale output in release builds. The NaN fill that catches it runs only in debug builds (`engine.rs:1330-1332`). Compiles are on the control thread, but the skip and the reads run on the audio thread every block.
- **Evidence:** read (`schedule.rs:520-535`, `build.rs:195-199`). The `unread.rs` list and the NaN fill rest on a subagent's read. I did not run a test.
- **Direction:** Give `Schedule` one method that lists every pointer the engine reads, with its required length. Build the `unread.rs` set from it and have `fade_pointers_inside` check all of it. This also satisfies the pointer-check step noted on #626. Size M.

### 2. `is_control` is a negative list, so a new display widget becomes operable

- **Where:** `kudelma-canvas/src/scene.rs:585-607`, and the lists built on it: `is_focus_stop` (`:645`), `reads_live` (`:609`), `key_drags` (`input/hover_text.rs:314`).
- **Problem:** `is_control` is `!inert && !matches!(kind, 17 display kinds)`. `WidgetViewKind` has 29 variants (`scene.rs:162`).
- **Consequence:** Someone adds a display widget (the last two kinds added were Scenes and Curve) and forgets this list. The widget then takes Tab focus, becomes a modulation target, and can start a panel drag. It compiles, and nothing tests it.
- **Evidence:** read (`scene.rs:585-607`). The other three lists rest on a subagent's read.
- **Direction:** Replace the `matches!` with an exhaustive `match` on `WidgetViewKind` that returns a `Role` (Control, Display, Other). Derive the other lists from it. Copy the `impl PartialEq for WidgetKind` habit. No behaviour change. Size S.

### 3. Double-click is decided at about 14 sites with three rules

- **Where:** `kudelma-canvas/src/input.rs:2404` (time `<` 400 ms, slop `<`), `input/grid_input.rs:436-440` and `input/curve_input.rs:212-214` (slop `<=`), `select_popup.rs:464,474`, `crossing_input.rs:94`, `face_input.rs:392`, `handle.rs:1220` (no slop check), and `kudelma-ui/src/slider/sliding.rs:18` (its own constants).
- **Problem:** Each gesture keeps its own last-click state and its own test. Some check distance, some do not, and the boundary differs.
- **Consequence:** A fast click after a small drag counts as a double-click on a knob, crossing, or face handle (which reset or open an editor) but not on a grid cell. Changing the time or slop takes about 14 edits.
- **Evidence:** read at `input.rs:2404` and `grid_input.rs:436`. The other sites rest on a subagent's read.
- **Direction:** One `ClickTracker` in `kudelma-ui-core` with the time and slop constants, used by both crates. It fits the `CanvasInput` part split already in #1100. It changes behaviour at the edges, so settle the rule in `docs/design/panel-widgets.md` first. Size S-M.

### 4. Face lists use wildcards over about 38 face kinds

- **Where:** `kudelma-app/src/subscriptions.rs:813-840` (`swings`, `_ => false` at `:835`) and `:843-857` (`in_own_range`, a `matches!`), beside the exhaustive `band` match at `:164-205`. In the canvas: `face.rs:1183-1197` and `:1262-1278` (`_ => Vec::new()`), `face/strokes.rs:109-124` (`_ => text`), `face/layout.rs:31-38`.
- **Problem:** `FaceDraw` has about 35 variants and `FacePicture` 39. Adding one forces a choice in `band` and in no other list.
- **Consequence:** A moving face missing from `swings` is not held by the reduced-motion step, so it redraws on every reading. A face with its own range missing from `in_own_range` has its light compared in the display range, which is the wrong scale. A face with axis labels missing from the canvas lists draws with no labels or the wrong line colour. Faces are in the hot area (6 to 12 commits each in the window).
- **Evidence:** read (`subscriptions.rs:813-857`). The canvas lists rest on a subagent's read, and some wildcards there may be intended. I did not render any face.
- **Direction:** Make `swings` and `in_own_range` exhaustive, or add one test that loops over every face spec and checks both lists against its reads. Size S.

### 5. The default-device recovery loop never gives up when there is no default output

- **Where:** `kudelma-app/src/settings/rig/recovery.rs:255-300` (`check_audio`), and the twin at `:60-145`.
- **Problem:** `lost.attempts` rises only inside `if let Ok(outputs) = ... && let Some(new_default) = outputs.default`, in the `Ok` and `Err` arms of the open. If `outputs()` fails or returns `default: None`, nothing increments it, so `attempts >= 10` (the branch that builds the "could not reopen" message) is never reached.
- **Consequence:** A player on the system default whose device goes away and whose host then reports no default output gets a retry once a second with no end and no message. This case is new evidence for #1098, which covers the two copies and the dropped rate and buffer size (`:95`, `:267`, both `sample_rate: None, buffer_size: None`).
- **Evidence:** read (`recovery.rs:255-300`). I did not reproduce it, and I do not know how often hosts return `default: None`.
- **Direction:** Count the attempt before the lookup. Fold it into the shared retry code that #1098 asks for. Add a test with a host that reports no default. Size XS.

### 6. A new canvas event can change the patch with no undo step

- **Where:** `kudelma-app/src/undo.rs:341-369` (`is_edit`, `_ => false`), `canvas_events.rs:73-77` (`forbidden`, three connect events, `_ => false`), and the arms that take their own step (`scene_lists.rs:505`, `chord_lists/add_step.rs:16`, `phrases.rs:228`).
- **Problem:** Two ways for an event to be an edit, and no test that lists them. The `forbidden` guard names three events.
- **Consequence:** A new `CanvasEvent` that edits the patch, and is in neither place, has no undo step and no error. A fourth wiring event would bypass "Cannot connect to an unknown module". The subagent traced the current handlers and found no miss.
- **Evidence:** reviewer's read. Not re-read.
- **Direction:** Make `is_edit` exhaustive over `CanvasEvent`. Size S.

### 7. Two WAV readers and a hand-written RIFF header accept different files

- **Where:** `kudelma-analysis/src/lib.rs:123-157` (`read_wav`, `read_float_wav`: 32-bit float and 16 or 24-bit int, no limit on rate, channels, or length), `review/read.rs:147-185` (8 to 32-bit int, rate 8 to 192 kHz, at most 2 channels, a duration cap), `review/notebook.rs:72-84` (hand-written header).
- **Consequence:** A file one path accepts, the other rejects. `read_wav` can allocate a whole huge file. It is reached from `kudelma-cli/src/analyze.rs` and the harness.
- **Evidence:** reviewer's read. The script's Seams section also lists the two readers and two writers.
- **Direction:** One reader with limits behind both. Size S.

### 8. `process` sets the block length from six sources inline

- **Where:** `kudelma-core/src/engine.rs:482-597` (`max_block`, panic fade `:501`, transport grid `:511`, mapped controls `:515-521`, MIDI clock `:523-547`, `until_scene` `:549`), `:524-527`, `:545`, `scenes.rs:211`.
- **Consequence:** `event.frame as usize - position` assumes `self.midi` is sorted by frame. It holds today because ingress inserts in order and released notes go in at frame 0 (`input_notes.rs:74,83`). A future source with a later frame would underflow: a debug panic, or a wrap hidden by `.min(n)` in release. `deadline - self.frame` and `wake - self.frame` rely on other code clearing them. Low likelihood.
- **Evidence:** reviewer's read. Not re-read.
- **Direction:** A `debug_assert!` on sortedness after `collect_midi`, then the transport driver split already asked for in #626. Size S.

### 9. Face values are written twice per sax, with two magic divisors

- **Where:** `kudelma-modules/src/acoustic/wind/baritone_sax.rs:12,65` (`/ 35.0`, the max of `jaw_vibrato` in `saxophone.rs`), `trombone.rs:58,124` (`/ 620.0`, the range at `:21`).
- **Consequence:** Change a range and the face picture is mis-scaled with no failing test. The four sax files are about 67 lines and identical apart from IDs and the knob. UI only, once per block.
- **Evidence:** reviewer's read.
- **Direction:** A `normalised(spec, value)` helper. Size XS.

### 10. Three `copy_state_from` idioms

- **Where:** field by field in `drum.rs:371-392`, `cymbal.rs:306-320`, `plucked.rs:306-325`, `bowed.rs:175-189`; `clone_from` in `shaker.rs:323`; `kudelma_core::copy_state` in `bars.rs:635` (the one CONTRIBUTING step 9 recommends).
- **Consequence:** A field added later is dropped silently on a swap. The reviewer compared fields for cymbal, drum, and plucked and all are complete today. `tests/copy_state.rs` catches it only if the field matters in its scenario.
- **Evidence:** reviewer's read.
- **Direction:** Move the field-by-field copies to `copy_state`, or derive it. Size S.

### 11. No completeness test for the wind lists

- **Where:** `kudelma-dsp/src/wind/tests.rs:103-120`, `acoustic/wind/tests/wiring.rs`, `tests/acoustic_knobs.rs`, `tests/reference/acoustic_set.rs`, and each module's `GLIDING` list against its `.smooth(GLIDE)` params.
- **Consequence:** A 19th wind module would skip the wiring, hand-over, and reference tests with no failure. A name in `GLIDING` that is not smoothed is unverified. The `param_glide.rs` test catches the other direction.
- **Evidence:** reviewer's read.
- **Direction:** One test that compares each list with the registry, and `GLIDING` with the descriptor. Size XS.

### 12. `eq.rs` reads 11 params by bare position

- **Where:** `kudelma-modules/src/eq.rs:453-469` (`params[0]` to `params[10]`), built from named constants at `:425-437`.
- **Consequence:** Reordering that array crosses bands silently. It is the only bare-index site in the crate outside `test_modules.rs`. On the audio thread, per sample. AGENTS.md asks for named indices.
- **Evidence:** read (`eq.rs:453-458`).
- **Direction:** A struct or a named destructure. Size XS.

### 13. Host spawn and ingress edges

- **Where:** `kudelma-host-desktop/src/opening.rs:173-181` (`started.ok().and_then(...)` turns a failed spawn into `TOO_LONG`), `lib.rs:1258-1265` (`assert!(sender.seed_config(..).is_ok())` with the mutex held), `kudelma-cli/src/play.rs:16` and `kudelma-lab/src/serve.rs:126,148` (unnamed spawns, the last one per connection).
- **Consequence:** Under thread exhaustion the player is told a file took too long. Misuse of `MidiIngress::replace` panics on a host or UI thread, and the poison recovery at `:1290` hides it from later senders. Rare.
- **Evidence:** reviewer's read.
- **Direction:** A shared `spawn_named` helper, and `Result` from `replace`. Size XS.

### 14. `DrawKey` clones and compares the whole `Style`

- **Where:** `kudelma-canvas/src/input.rs:770` (`style: (*style).clone()`), `:719` (`style_key: _`), `kudelma-app/src/canvas.rs:332`. A `fingerprint()` exists at `kudelma-style/src/lib.rs:165`.
- **Consequence:** A full struct copy and compare on each app sync, on the ADR-0010 path. Unmeasured, so the cost depends on how large `Style` is.
- **Evidence:** reviewer's read. No benchmark.
- **Direction:** Key on the fingerprint, with a bench to show the gain first. Size XS.

### 15. Escape cancels a drag for 4 of 19 interactions

- **Where:** `kudelma-canvas/src/input/drag_cancel.rs:10-40` (`cancels_back`: Curve, Grid, Crossing, Moving), `handle.rs:179` (comment: "Escape during a value drag puts it back").
- **Consequence:** A knob, pad, range, handle, turn, or grid-bar drag may not put the value back on Escape. `panel-widgets.md:774` covers only the grid. This is a spec gap or a missing cancel, so it needs a decision and not a guess.
- **Evidence:** reviewer's read. Unverified in the running app.
- **Direction:** Decide in the spec, then make `cancels_back` exhaustive. Size XS.

### 16. `close_for_new_patch` resets the question counter

- **Where:** `kudelma-app/src/overlays.rs:143-152` (`..Self::default()` sets `asked` to 0), compared at `lib.rs:2388`.
- **Consequence:** If the counter before a message is N and a question asked after the reset makes it N again, the focus effect for the new question is skipped. Rare, for example a save failure right after Open.
- **Evidence:** reviewer's read.
- **Direction:** Never reset `asked`. Size XS.

## Deliberate

| Looks like | Is |
|---|---|
| `PatchSession` with 70 fields, `App` with 58, `impl App` in 126 files | After #624 the lifetimes are split, and `file_commands/tests.rs` names every field. The count grew, so judge each view's handlers and the `try_replace_on` resets (`file_commands.rs:512-556`), which reset App-level fields one by one. The December note still holds. |
| `Message` with 128 variants, `CanvasEvent` with 84 | Now classified by one exhaustive `class()`. Flat dispatch is the design. |
| `CanvasModel` with `impl` blocks in 57 files | Read-only props beside `&mut CanvasInput`, and `draw_key` destructures it. Unchanged. |
| `Role` with 31 variants, `FacePicture` with 39 | A mirror of ARIA roles, and a picture per face. Findings 2 and 4 are about lists beside them. |
| `WidgetKind` mirrored as `WidgetViewKind` | ADR-0010. `kudelma-canvas` has no dependency on `kudelma-core`. |
| `OnceLock::get_or_init` in `kudelma-dsp/src/plucks.rs:81` and `bowed.rs:98` | Primed in the control-thread constructors (`plucks.rs:830-832`, `bowed.rs:1277-1279`). The risk is a future caller, and no test asserts the priming. Cost not grown. |
| `unsafe fn PortIo::new` without a `// SAFETY:` line (`kudelma-core/src/module.rs:446`) | It has a `# Safety` doc section (`:429-442`), which is the right form for an `unsafe fn`. |
| `std::fs` and `Instant` in `kudelma-modules/benches/` | Benches, not portable code. |

## Already filed

- **#1098, output-loss recovery.** Still open. New evidence: the loop never gives up without a default output (finding 5). The duration literals `1` and `10` appear at `recovery.rs:258,260,295,311,313,339`, while `input_session.rs:29` has a named `RETRY_EVERY`. `docs/design/device-changes.md:66-68` says the named branch restores the saved rate and buffer and is silent on the default branch, so the intent for the default branch is undecided.
- **#1099, harness builds `ProcessContext` twice.** Partly done: one build in `Score::context` now. Still open: `with_midi_config` only on the bundled branch (`span.rs:241`), and `module.rs:217-229` falls back to a default. The fix is one call inside `context()`.
- **#1100, UI crates list owners.** Still open. New evidence: gestures and key routing as above, `CanvasInput` at 58 fields, `Interaction` at 19 variants with a fifth site (`drag_cancel.rs`), and the select copy is unchanged (`select_popup.rs:501` `SELECT_PAGE = 10` and `kudelma-ui/src/select.rs:355` `PAGE = 10`, type-ahead of one character against a string over 500 ms, and the specs `panel-widgets.md:242` and `ui-layer.md` still disagree). `kudelma-canvas/Cargo.toml:20` has a normal dependency on `kudelma-ui`, so the copy is not the price of a boundary. Findings 2 and 3 fit this umbrella.
- **#1101, `flatten_level` and `Hierarchy` refusals.** Still open. New numbers: 389 lines, 9 fields merged, about 5 of 16 not, 16 `String` results.
- **#1103, `kudelma-app` lib.rs and `build_with_clock`.** Still open. `build_with_clock` is 518 lines. `lib.rs` churn has dropped (10 commits in the window), so the merge-conflict cost has moved to `scene.rs` (14), `subscriptions.rs` (11), `pane.rs` and `canvas_events.rs` (10 each). The `was_*` flags are still at `lib.rs:2463-2466` and the chain at `:2681-2738`, though `Overlays` now has one `panel` and an `owner()`.
- **#1104, descriptor checks.** Still open. `check_panel` is about 575 lines.
- **#1105, small copies.** Not re-read.
- **#626, split the largest files.** Still open. Sizes now: `kudelma-canvas/src/controls.rs` 3,107 (was 2,578), `kudelma-canvas/src/scene.rs` 1,868 (was 1,782), `kudelma-core/src/engine.rs` 1,543 (was 1,670), `kudelma-host-desktop/src/lib.rs` 1,482 (was 1,489), `kudelma-cli/src/main.rs` 1,070 (was 979, with `Stressor` at `:845-950`), `kudelma-app/src/lib.rs` 3,420, `kudelma-app/src/scene.rs` 3,165, `kudelma-ui/src/runtime.rs` 2,899. The render reclaim `*Box::from_raw(render_ptr)` is written four times (`host-desktop/src/lib.rs:641,654,667,959`, each with a `SAFETY` comment). `RenderPtr::render` (`:886`) is an `unsafe fn` with no `# Safety` section.
- **#494, one keymap.** The canvas key chain is still as described (`panel_input.rs:640-768`).
- **#618, `kudelma-analysis` depends on all of `kudelma-core`.** Still open. The only uses are `safety::CEILING` at `lib.rs:251` and `:291`. `kudelma-test/Cargo.toml:24` works around a cycle. Moving `CEILING` to `kudelma-dsp`, which analysis already uses, would remove the edge. A `kudelma-core` edit rebuilds analysis, lab, and the harness.

## Stale or wrong

- The script flagged `kudelma-core/src/engine.rs:1303` as `unsafe` with no `// SAFETY:` comment. The comment is at `:1297-1302`, directly above it. It is the same kind of miss as in December. A subagent's scan with a 12-line lookback found no other `unsafe` in the six engine crates without a comment.
- The script's function tables are missing here (see Limits). The December tables cannot be compared.
- A reviewer's note that `swings` is a gap is about future faces. Today's faces all have entries that I read.

## Limits

- Read only. Nothing was built, run, or benchmarked. Findings 1, 5, and 8 are traced from the code, not reproduced. Each needs a failing test first.
- `rust-code-analysis-cli` is not installed, so the script printed no complexity or function-length tables. Line counts for named functions come from reading the files.
- The clone has 50 commits from 2026-12-28, so the 90-day churn list covers about four days and the weights in the reviewers' notes are rough. The 909,301-line total is the script's count including tests, and the December snapshot's 511,561 used the same wording, so I cannot say how much of the growth is a change in how the script counts.
- Not examined: the sequencers (`seq/lanes.rs`, `phrases.rs`, `note_cycle.rs`) and scenes beyond `ui/scene.rs`, the `osc/face.rs` family beyond its size, the runtime split of `kudelma-ui/src/runtime.rs` line by line, the module users of the #1510 "at rest" shortcuts (`EdgeDetector::stays_low`, `WrapDetector::between`, `MemberFade::rests_at`, `pitch::to_hz_lanes`) for block-size invariance, and the `OnceLock` in `kudelma-core/src/data/wavetable.rs:129`. The #1510 tests (`tests/settings_at_rest.rs`, `unread_outputs.rs`) were not checked for block sizes 1, 77, and 512.
- The inline style numbers in arithmetic (`face/number_line.rs:483-499`, `input/paint.rs:1302`) were not separated from glyph geometry, so they are not a finding.
- The claim that `wasm32` stubs behave as the lenses describe was not run.
- Real-time and determinism results for `kudelma-core` and `kudelma-dsp` are a reviewer's search for locks, prints, `format!`, `Instant`, `fs`, threads, and `HashMap` on the `process` path, not a full trace.

## What to do next

1. **One `kudelma-core` issue, P1 for the current milestone:** finding 1 (one pointer list, checked in debug) with finding 8's `debug_assert`. It guards a release-only silent failure on the audio path.
2. **Comment on #1098** with finding 5 and ask that its fix count attempts before the lookup.
3. **Comment on #1099** with the one-line fix (`with_midi_config` in `context()`).
4. **Add findings 2, 3, 4, 6, 14, and 15 to #1100**, or file one "exhaustive lists in the canvas and app" issue with a checklist. Finding 3 and 15 need a spec line first.
5. **One good-first issue:** findings 9, 11, 12, and 16 (each XS).
6. **Finding 7 and #618 together:** one analysis cleanup, with `CEILING` moved to `kudelma-dsp`.
7. **Update #626** with the sizes above, and update #1101, #1103, and #1104 with their new line counts.
8. **Check and close #889**, which looks done at `kudelma-modules/Cargo.toml:15`, `:39-51`. Check the build-times item first. Also consider closing #1096 and #1097 as already done.
