# Generators Specification

Modules that make melodies and rhythms from a rule and a seed, so a living patch has material that varies but sounds the same each time it loads.

- **Kind:** living specification.
- **Status:** Each section gives its own status.
- **Decision behind it:** none of its own. It follows [ADR-0007](../adr/0007-polymorphic-signal-model.md) (signals), [ADR-0018](../adr/0018-clean-room-module-development.md) (clean room), [ADR-0043](../adr/0043-unpatched-means-normalled.md) (unpatched means normalled), [ADR-0066](../adr/0066-a-patched-phase-cable-always-wins.md) (a patched phase cable always wins), [ADR-0068](../adr/0068-gate-inputs-switch-with-hysteresis.md) (gate thresholds), and [ADR-0081](../adr/0081-a-module-does-its-job-once.md) (a module does its job once).
- **Requirements:** FR-LIB-28, NFR-SND-04. Catalogue entries MT-SEQ-04, MT-SEQ-08, MT-SEQ-09, and MT-SEQ-10.
- **Background:** [Cellular automata](../learn/cellular-automata.md), [Markov chains](../learn/markov-chains.md), [Repeatable randomness](../learn/repeatable-randomness.md), [Euclidean rhythms](../learn/euclidean-rhythms.md).
- **Issues:** [#998](https://github.com/brylie/LoomDSP/issues/998).
- **Code:** `loom_dsp::automaton` and `loom_dsp::markov`; `loom.seq.automaton` and `loom.seq.markov` in `loom-modules/src/gate/`, with the gate length in `gate/hit_length.rs`. The built-ins Scale melody and Changing melody in `crates/loom-app/library/`, listed in `crates/loom-app/src/builtin.rs`, with their behaviour tests in `crates/loom-modules/tests/melody_builtins.rs`.

## Goal

> I want a rhythm that keeps changing every bar, never quite the same, but the same every time I open the patch. I want to pick how wild it is with one number.

Each generator is one primitive with one job. Where a familiar device is a few existing modules wired together, it ships as a built-in sub-patch instead (ADR-0081, rule 6).

## Rules for all modules here

1. **Edges and seeds follow the rules for P2 modules** ([p2 modules](p2-modules.md#rules-for-all-modules-here), rules 1 to 3). A seeded module takes `seed`, declares its streams with `rand::Streams`, and restarts its stream on `reset`.
2. **No parameter is smoothed.** Each is read at an event, as the module's section says, so a turned knob changes the next event and never cuts one in half.
3. **Every module gives the same output at every block size,** after a reset, and after a state copy (live patching, ADR-0022).

## Automaton (MT-SEQ-09)

**Status:** Implemented. Agreed with the navigator on the plan for [#998](https://github.com/brylie/LoomDSP/issues/998) (2026-12-12). Brylie agreed the default rule (30) and the rule for a row that dies out (2026-12-13).

`loom.seq.automaton`: grows a row of steps from the row before it by a rule over each step and its two neighbours, one row each time round, and plays the newest row as gates.

The module is in the gate set in the code, beside Euclidean rhythm, whose step follower and gate length it shares.

Theory: an elementary cellular automaton (S. Wolfram, "Statistical Mechanics of Cellular Automata", *Reviews of Modern Physics* 55, 1983, pages 601 to 644). Each cell is live or dead. A cell's next state depends on itself and its two neighbours. The eight cases are numbered 0 to 7 by reading (left, centre, right) as a binary number, live as 1. The rule is a whole number from 0 to 255, and bit k of the rule is the next state in case k. So rule 30 is 00011110 in binary: cases 1, 2, 3, and 4 give a live cell.

| | |
|---|---|
| Inputs | `phase` (phase, default **bar phase**), `clock` (trigger, default 0), `reset` (trigger, default 0) |
| Outputs | `trigger`, `gate`, `grown` (trigger) |
| Parameters | `source` ("Source"): Phase (default) or Clock. `steps` ("Steps"): whole number 1 to 32, default 16. `rule` ("Rule"): whole number 0 to 255, default 30 (agreed with Brylie, 2026-12-13: rule 30 never settles from one cell). `start` ("Start"): One cell (default) or Random. `length` ("Length"): a share 0.01 to 1, shown as 1% to 100%, default 1. `seed` ("Seed"): in the inspector only. |
| Displays | `row`: steps 1 to 16 of the newest row as a readout, up to `steps`, in groups of four, 1 for a live cell and 0 for a dead one, step 1 first: "1000 0000 0000 0000" is one live cell on step 1. Steps 17 to 32 are not shown. `step`: the step it is on, counted from 1, and 0 before the first, for the face to come. |
| Panel | Select lists for `source` and `start`, numbers for `steps` and `rule`, a knob for `length`, and the `row` readout. No face yet: it takes the step grid or the Event lanes face ([#951](https://github.com/brylie/LoomDSP/issues/951)), which shows each step. |

- **Reading the row.** The module steps through the newest row exactly as [Euclidean rhythm](p2-modules.md#euclidean-rhythm-mt-gate-02) steps through its pattern: by `phase` or by `clock`, by `source`, with its rules for the first frame, a jump, a stopped transport, a patched phase cable, and the wait before step 1 in Clock mode. A live cell is a hit. *Why the same rules:* a player who knows one gate sequencer knows the other, and both land on the beat in the same way.
- **Outputs.** `trigger` is high for one sample on entering a live cell. `gate` rises on entering a live cell and falls after `length` of the step, or on leaving the step, by the Euclidean rhythm's length rule. `grown` is high for one sample on the frame a new row grows.
- **Growing.** A new row grows each time the playhead wraps, from the last step to the first or, when the phase runs backward, from the first to the last. With nothing patched, that is one row per bar. A phase wraps when it moves by more than half a cycle in one frame, as everywhere ([phase and cycles](../learn/phase-and-cycles.md)), so a patched phase that jumps that far also grows a row. A transport jump or stop clears the step, as on Euclidean rhythm, and the entry after it grows nothing. The new row is grown from the old one over `steps` cells, which close into a ring: the left neighbour of step 1 is step `steps`, and the right neighbour of step `steps` is step 1. On the frame of a wrap, the row grows first, `grown` fires, and then the step entered on that frame is read from the new row. *Why grow first:* a new row's step 1 then plays on its own downbeat. *Why a ring:* the row loops in time, so its two ends are neighbours. *Why on the wrap:* each pass round the loop plays one whole row, and a change never lands in the middle of one.
- **The first row played is the start row.** Entering step 1 at the start, after a reset, or after the Clock mode wait is not a wrap, so nothing grows.
- **`rule` and `steps` are read when a row grows.** When `steps` is longer than the row, the new cells at the end start dead, and then the rule runs over the longer ring. When it is shorter, the row is cut from the right, and then the rule runs over the shorter ring. A playhead past a lowered `steps` wraps at its next step, as on Euclidean rhythm, and that wrap grows a row. Until the next growth, the steps read follow `steps` and the row as it is: a step past the end of the row is dead.
- **The start row.**
  - One cell: step 1 is live and the others are dead. *Why step 1:* a single cell then plays on the downbeat, and rules that spread from one cell spread from there.
  - Random: each cell is live with even odds, from the module's stream.
- **A row that dies out.** When a row grows with no live cell, it is replaced by the start row, and `grown` still fires. *Why:* under every even rule, case 0 gives a dead cell, so a row with no live cell stays that way, and many of those rules (rule 0, rule 8, rule 32) reach it within a few rows. That would leave the module silent until a reset, as an all-low loop would on Shift Register. A rule that empties every row, such as rule 0, plays the start row, then grows an empty row that is replaced by the start row again: the start row plays every time round. A rule that empties every second row, such as one that turns the start row's single cell into an empty row, gives the start row and that row in turn. This departs from the theory, and the help page says so: a rule that empties the row starts again from the start row. *Agreed with Brylie (2026-12-13).*
- **`reset`** returns the module to the start row in every mode, also while a phase cable drives it, and draws the random start row again from the seed (rule 1). In Clock mode it also returns to the wait before step 1, so the next clock plays step 1 of the start row and grows nothing. A `reset` and a `clock` on one frame act in that order. A reset on the frame of a wrap grows nothing, so the start row plays the whole way round. *Why:* a phrase clock made from the bar lands on the bar's wrap, and the start row must not be grown away on the frame it comes back.
- **A changed `seed`,** while `start` is Random, gives a new start row and restarts the stream on the frame it changes, as a reset does, but keeps the playhead. With One cell, a new seed changes nothing.
- **A changed `start`** takes effect at the next reset, or when a row dies out. *Why:* a turned list should not throw away a row that is playing.
- **Each voice and each side has its own row and stream** ([polyphony](polyphony.md#the-voice-count), rule 16; [stereo](stereo.md), rule 27).
- **A state copy keeps the row, the step, and the gate.** Only the stream starts again from the seed, for the copy's own voice and side, as on Shift Register.
- **No latency.** The outputs change on the frame the step does.
- **The algorithm lives in `loom-dsp`** (`loom_dsp::automaton`), as a function from a row and a rule to the next row. A row is a bit mask of up to 32 cells, so a growth is shifts and a table lookup and allocates nothing. It is tested against the theory ([dsp algorithms](dsp-algorithms.md)).
- [Cellular automata](../learn/cellular-automata.md) explains the rule number, the four kinds of behaviour Wolfram describes, and a few rules to try: 30 and 45 never settle, 90 grows a nested triangle, 110 grows moving structures, 184 moves its live cells along like traffic, and 204 copies the row unchanged.

Acceptance criteria:

- [x] The step function matches the theory, on a ring wide enough that nothing wraps round in the rows tested: rule 90 from one cell gives Pascal's triangle mod 2, rule 30's centre column from one cell starts 1, 1, 0, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 1, 0, 1 (OEIS A051023), rule 184 keeps the number of live cells, rule 204 keeps the row, and rule 0 kills it (test, in `loom-dsp`).
- [x] On a 16-cell ring, rule 90 from one cell matches a row worked by hand after the pattern has wrapped round the ring (test).
- [x] Each of the 256 rules, applied to each of the eight three-cell rings with one cell set by case, gives the bit of the rule for that case (test).
- [x] With nothing patched, one row plays per bar, a new row grows on each bar wrap with `grown`, and the first bar plays the start row (test).
- [x] On the frame of a wrap, `grown` fires and the trigger for step 1 is read from the new row (test).
- [x] In Clock mode, the first clock enters step 1 of the start row, and the clock that wraps grows the next row and plays its step 1 (test).
- [x] A phase running backward grows a row on each wrap (test).
- [x] A row that dies out is replaced by the start row at that growth: with rule 0, the start row plays at each of three growths (test).
- [x] `rule` and `steps` change the next row, never the one playing (test).
- [x] A longer `steps` adds dead cells before the rule runs, and a shorter one cuts the row from the right (one test each).
- [x] Reset returns to the start row and the wait; a reset and a clock on one frame enter step 1 of the start row (test).
- [x] Random start with the same seed gives the same rows on every load, and each voice and side draws its own row (test).
- [x] A state copy keeps the row and the step (test).
- [x] The output is the same at block sizes 1, 77, and 512 (reference test).

## Markov (MT-SEQ-10)

**Status:** Implemented, as a prototype that learns. Agreed with the navigator on Brylie's handover of 2026-12-13: learning first, a table editor later ("C then A"), with what it learns kept in module state only. Saving waits for a module that writes into its own data ([#311](https://github.com/brylie/LoomDSP/issues/311)).

`loom.seq.markov`: counts which note follows which while Learn is on, and on each step picks the next note from the current note's counts.

The module is in the gate set in the code, beside Automaton, whose step follower and gate length it shares.

Theory: a first-order Markov chain. Each next state is picked from chances that depend only on the current state. The chance of a move from note `a` to note `b` is the number of times `b` followed `a` over all the moves out of `a`, the maximum-likelihood estimate (T. W. Anderson and L. A. Goodman, "Statistical Inference about Markov Chains", *Annals of Mathematical Statistics* 28, 1957, pages 89 to 110). C. Ames, "The Markov Process as a Compositional Model: A Survey and Tutorial", *Leonardo* 22, 1989, pages 175 to 187, describes the use for melody: a line keeps the moves it was taught, in their proportions, but never quite repeats.

| | |
|---|---|
| Inputs | `phase` (phase, default **bar phase**), `clock` (trigger, default 0), `reset` (trigger, default 0), `pitch` (pitch, default 0), `played` (gate, default 0) |
| Outputs | `pitch`, `gate`, `trigger` |
| Parameters | `source` ("Source"): Phase (default) or Clock. `steps` ("Steps"): whole number 1 to 32, default 8. `learn` ("Learn"): Off (default) or On. `clear` ("Clear"): a press, never saved ([transient](transient-params.md)). `length` ("Length"): a share 0.01 to 1, shown as 1% to 100%, default 0.5. `seed` ("Seed"): in the inspector only. |
| Displays | `notes`: how many notes it has learned, with a readout of notes and moves: "5 notes, 12 moves", "Full: 16 notes, 40 moves", or "Nothing learned". `moves`: how many moves. `note`: the learned note it is playing, counted from 1 in the order learned, and 0 before the first. `saved`: 1 while anything learned is not saved, with a readout that says "Learned, not saved yet", or "Turn on Learn and play" while nothing is learned; its hover text says what clears it. |
| Panel | A select list for `source`, a number for `steps`, a toggle for `learn`, a knob for `length`, a button for `clear`, and the `notes` and `saved` readouts. |

- **Learning.** While `learn` is On, each rising edge on `played` reads `pitch` as one note, and adds one count to the move from the note learned before it in the take. A note is its pitch rounded to the cent, so it plays back exactly as it was played. *Why notes, not scale steps:* a line played in a key is already in that key, and a first-order chain over the notes as played is the textbook form. Learning over scale steps, so that a key change moves the line, needs a root and the module's own scale (TR-08); it comes with the table editor, which shows steps. Agreed with the navigator on Brylie's handover of 2026-12-13.
- **A take.** Turning `learn` On starts a take: the first note learned has no move into it, so no move joins two takes. A held note when Learn turns on is not learned; the next rising edge is.
- **The table** holds up to 16 notes, and their moves. A 17th new note is not learned, and it breaks the chain: the next note learned has no move into it. The readout then starts with "Full:". A count stops at 65,535. A pitch more than 10 octaves from middle C, or not a number, is not learned, and the take goes on.
- **Playing.** It plays while it learns, so a new move counts at once. The steps come from `phase` or `clock` by `source`, exactly as on Automaton and [Euclidean rhythm](p2-modules.md#euclidean-rhythm-mt-gate-02): `steps` steps to a phase cycle, with nothing patched one cycle a bar. On each step it plays a note: the first note it learned on the first step after a start, a `reset`, or a Clear, and after that a pick from the current note's moves, weighted by their counts, from the seeded stream (rule 1). A note with no move out, such as the last of a take, plays again. `trigger` is high for one sample on each step, and `gate` rises on each step and falls after `length` of it. `pitch` holds the note between steps.
- **Before it learns anything** it is silent: `trigger` and `gate` stay low, and `pitch` is 0 until its first step with a note. *Why:* a note made up in code would be a default the module makes itself, which [ADR-0043](../adr/0043-unpatched-means-normalled.md) rules out. A silent module that has learned nothing reads as "teach me". Agreed with the navigator on Brylie's handover of 2026-12-13.
- **`reset`** goes back to the first note it learned, at the next step, and forgets nothing. In Clock mode it also returns to the wait, as on Automaton.
- **Clear** forgets every note and move, on the rising edge of its press, so a held button or a modulated value forgets once. It then goes silent, and `pitch` is 0.
- **Learned, not saved yet.** What it learns lives in the module's state while the patch is open. An edit elsewhere in the patch keeps it, as any module keeps its state on a new schedule. Closing the patch, reopening it, and Panic clear it: Panic returns every module to its start ([module test harness](module-test-harness.md#reset-returns-a-module-to-its-start)), with no exception for Markov. The second readout says "Learned, not saved yet", its hover text and the help page say what clears it. Saving it needs a module that writes into its own data, which is designed with recording ([#311](https://github.com/brylie/LoomDSP/issues/311)).
- **Each voice and each side is its own copy** ([polyphony](polyphony.md#the-voice-count), rule 16; [stereo](stereo.md), rule 27): `pitch` and `played` are per channel, so a polyphonic cable runs one copy per voice, and each copy learns its own voice. Learning chords is out of scope.
- **A state copy keeps the table, the note, and the stream.** A copy that runs on another channel starts that channel's stream when it first runs.
- **No latency.** The outputs change on the frame the step does. A note learned on the frame of a step is in the table for that step's pick.
- **The table lives in `loom-dsp`** (`loom_dsp::markov::Chain`): fixed counts, so learning and picking allocate nothing. A pick walks the row's running total to `u` times the row's total (inverse transform sampling). It is tested against the theory ([dsp algorithms](dsp-algorithms.md)).
- The example `examples/patches/markov-learner.ron` teaches it with the built-in Changing melody.
- [Markov chains](../learn/markov-chains.md) explains the table, the chances, and why the line keeps its character.

Acceptance criteria:

- [x] An even sweep of the pick gives each move exactly its share of the counts, a single move is always taken, an empty row has no pick, and counts saturate (test, in `loom-dsp`).
- [x] Before it learns anything, clocks fire no trigger and no gate, and `pitch` is 0 (`gate/markov/tests.rs`: `it_is_silent_until_it_learns`).
- [x] A line whose notes each have one move out plays back exactly, from the first note learned (`single_moves_play_back_exactly`).
- [x] Moves counted 3 to 1 are picked near 3 to 1 over 8,000 steps (`picks_follow_the_counts`).
- [x] A note with no move out repeats (`a_note_with_no_move_out_repeats`).
- [x] A new take does not join the last; with Learn off nothing is learned (`a_new_take_does_not_join_the_last`, `learn_off_learns_nothing`).
- [x] A 17th note is refused, breaks the chain, and the readout says "Full:" (`a_full_table_refuses_a_new_note_and_breaks_the_chain`).
- [x] Clear forgets once per press (`clear_forgets_once_per_press`).
- [x] `reset` goes back to the first note and keeps the table; `reset()`, as Panic calls it, forgets it (`the_reset_input_keeps_what_it_learned_and_panic_forgets`).
- [x] A non-finite pitch is not learned, and notes are learned to the cent (`a_non_finite_pitch_is_not_learned`, `notes_are_learned_to_the_cent`).
- [x] The same seed gives the same line, and another seed another (`the_seed_picks_the_line`).
- [x] An edit elsewhere in the patch keeps what it learned (`markov_learner.rs`: `an_edit_elsewhere_keeps_what_it_learned`).
- [x] The output is the same at block sizes 1, 77, and 512, after a reset, and after a state copy (reference test `markov_learning`).

## Scale melody and Changing melody (MT-SEQ-04)

**Status:** Implemented. Agreed with Brylie on 2026-12-13: the Generator ships as built-in sub-patches, not a new module, when each has a clear panel. Its jobs are chains of modules that exist already (ADR-0081, rule 6). Rewriting systems are their own entry, MT-SEQ-11.

Two built-in abstractions ([built-in abstractions](sub-patches.md#built-in-abstractions-agreed-2026-11-14)): each is a patch of existing modules with its own designed panel, listed first in the module browser and inserted as a copy. A player can open one to learn how it is made, or change it.

Both have the same outer ports and the same first steps:

- **Ports:** input `reset`; outputs `pitch` (0.1 per octave), `gate`, and `trigger`.
- **A Clock inside, locked to the transport,** sets the note length (`note`, default 1/8). Its trigger makes each new note; its gate and trigger go out with it, so a sound plays with three cables: pitch, a trigger or gate into an envelope, and out.
- **The range is in semitones:** `lowest` (Lowest, −36 to 36 st from middle C, default 0) and `span` (Span, 1 to 48 st, default 24). A value from 0 to 1 is multiplied by the span and raised by the lowest note, two Pitch Constants, and then Pitch Quantise snaps it to the patch scale. *Why semitones:* a player thinks of a range as "two octaves up from middle C", not as a number on a cable.
- **The patch scale decides the notes** (Pitch Quantise in Continuous mode, Patch scale), so a change of scale changes the melody at once.
- **`reset`** restarts the random choices from the seed, so a phrase clock in `reset` repeats the line.
- **The panel** shows Note with a Step light that flashes on each note, then the controls below.

### Scale melody

A new random note on each clock.

| Module | Kind | Values | Wiring |
|---|---|---|---|
| Clock | `loom.clock.clock` | note 1/8 | trigger into Notes `trigger` and Patch output `trigger`; gate into Patch output `gate` |
| Notes | `loom.mod.random` | low 0, high 1, Jump | Patch input `reset` into `reset`; out into Spread `a` |
| Span | `loom.pitch.constant` | 24 st | into Spread `b` |
| Spread | `loom.math.multiply` | | into Raise `a` |
| Lowest | `loom.pitch.constant` | 0 st | into Raise `b` |
| Raise | `loom.math.add` | | into Pitch Quantiser `in` |
| Pitch Quantiser | `loom.pitch.quantise` | Continuous, Patch scale | into Patch output `pitch` |

- **Surface, in order:** `note`, `lowest`, `span`, `mode` (Move: Jump or Walk), `walk size` (Walk: the largest move, as a share of the span), `seed`.
- **Jump** picks any note in the range each time. **Walk** moves at most Walk from the last note, which gives a line that wanders, as a random walk does.

### Changing melody

A loop of notes that slowly changes as it goes round.

| Module | Kind | Values | Wiring |
|---|---|---|---|
| Clock | `loom.clock.clock` | note 1/8 | trigger into Loop `clock` and Patch output `trigger`; gate into Patch output `gate` |
| Loop | `loom.logic.shift-register` | Values, Loop, length 8, change 10% | Patch input `reset` into `reset`; Out 1 into Spread `a` |
| Span, Spread, Lowest, Raise, Pitch Quantiser | as in Scale melody | | |

- **Surface, in order:** `note`, `length` (1 to 16 notes), `change` (the chance that the note coming round is replaced), `lowest`, `span`, `seed`.
- **At Change 0% the loop repeats** every Length notes for ever; above 0 it drifts away from itself, one note at a time.

### Acceptance criteria

- [x] Both read, flatten, credit LoomDSP contributors under CC0-1.0, hold no link, and equal their example patches (`builtin/tests.rs`: `every_builtin_reads_flattens_and_has_no_links`).
- [x] Inside and on the canvas, no tile overlaps another, and no caption on the panel is cut (`builtins_have_no_overlap_and_no_cut_caption`).
- [x] Scale melody plays a whole semitone within its range on each eighth, the same at buffer sizes 77 and 512, and another line from another seed (`melody_builtins.rs`: `scale_melody_plays_semitones_in_its_range`).
- [x] Lowest and Span set the range, and a walk moves at most Walk of the span (`scale_melody_follows_lowest_and_span_and_walks`).
- [x] Changing melody at Change 0% repeats every Length notes, and drifts above 0 (`changing_melody_repeats_then_drifts`), within Lowest and Span (`changing_melody_follows_lowest_and_span`).
- [x] A trigger in `reset` each bar makes both play the same eight notes every bar, even with Change at 50% (`reset_repeats_the_line`).

## Fugue (MT-SEQ-08)

**Status:** Waiting for the Note cycle ([#52](https://github.com/brylie/LoomDSP/issues/52)), in M4. Agreed with Brylie on 2026-12-13 as a built-in sub-patch, not a module.

The goal, in Brylie's words: "like a piano roll with multiple playheads bouncing back and forth", each moved by phase. It is several Note cycles read from one phase, each through Phase reverse, ratio, and shift, with Pitch math for transposition. Its panel matters more than how few modules it takes: the player sees the stored phrase once, as a piano roll, with every playhead moving over it. That view is specified with the Note cycle's editor.

## Out of scope

- A grid of cells in two dimensions: MT-FIELD-05 Grid automaton.
- Rules over more than two neighbours, or with more than two states.
- Rewriting systems (L-systems): MT-SEQ-11 Rewriting.
