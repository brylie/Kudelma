# ADR-0121: An example patch shows an arrangement, and no built-in makes one

- **Status:** Accepted
- **Date:** 2026-12-28
- **Related requirements:** FR-LIB-21, FR-LIB-22, FR-LIB-24
- **Related decisions:** [ADR-0081](0081-a-module-does-its-job-once.md) (a module does its job once), [ADR-0111](0111-a-note-cycle-plays-one-phrase.md) (a Note Cycle plays one phrase, and a Phrase Sequencer plays several)
- **Supersedes:** [ADR-0012](0012-arrangement-from-phase-driven-primitives.md) in part: "Groups, parts, and song structure ship as **built-in abstractions**: patches made from those primitives, usable as one module and open to inspect and change. They use the same format as user abstractions." An example patch shows them. Everything else in it still holds.
- **Specification:** [Arrangement](../design/arrangement.md)

## Context

ADR-0012 plans three built-in abstractions: a Looper Group, a Part, and a Song Sequencer. It was written before the modules existed. A group was then many tiles: a loop player for each phrase, an OR, a divider, a counter, and a step select.

For notes, one tile now does most of that. A Phrase Sequencer holds the phrases, takes turns, counts its own rounds or bars, and fires Done when its part is over. A State Machine holds which part plays. So an arrangement of two parts needs one cable from each Done to the State Machine, and one cable back to each Play.

## Options considered

1. **Build the three abstractions as planned.** A Looper Group and a Part would do for notes what a Phrase Sequencer does. A Song Sequencer would be a State Machine in a box, with a fixed number of parts.
2. **Build only the Song Sequencer.** The box hides the two cables that a player most wants to change: what ends a part, and what comes after it.
3. **Show it in one example patch.** Two parts take turns, and every cable is in view.

## Decision

Option 3. The library has one patch, "Two parts that take turns". It is made from Phrase Sequencers, Note Cycles, and a State Machine.

*Why:* the abstractions would hide less than they add. A player who opens the patch sees the whole rule, and can change it. A player who wants a part as one tile can make a sub-patch of it, as with any other tiles.

## Consequences

- **The catalogue marks MT-ARR-03 to MT-ARR-05 as not made,** with a link to this decision.
- **The primitives stay as they are.** The worked example in the arrangement specification still shows groups made from single cycles, for loops that each need a synth of their own.
- **Audio loops are open.** An Audio Cycle does not exist yet. A group of them can need a tile of its own, and that is a new decision.
- **No tile says "Part B, bar 5 of 16".** The State Machine shows which state it is in, and each Phrase Sequencer shows its own phrase.
