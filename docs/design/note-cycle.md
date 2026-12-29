# Note Cycle Specification

A module that plays one phrase of notes, by itself, from a trigger, or along a phase.

- **Kind:** living specification.
- **Status:** Agreed. Built, except what says "Not built yet".
- **Decision behind it:** [ADR-0111](../adr/0111-a-note-cycle-plays-one-phrase.md). Builds on [ADR-0012](../adr/0012-arrangement-from-phase-driven-primitives.md), [ADR-0043](../adr/0043-unpatched-means-normalled.md), and [ADR-0066](../adr/0066-a-patched-phase-cable-always-wins.md).
- **Use cases and requirements:** UC10; FR-LIB-19, FR-LIB-20.
- **Background:** [Phase and cycles](../learn/phase-and-cycles.md).
- **Issue:** [#52](https://github.com/brylie/Kudelma/issues/52).
- **Related:** [Phrase Sequencer](phrase-sequencer.md), [note editor](note-editor.md), [stored notes](module-data.md#notes), [arrangement](arrangement.md).

## Goal

> I draw a phrase, and it plays. I start it with a trigger, or I drive it with a phase: faster, backward, or later.

## The module

| | |
|---|---|
| Inputs | `phase` (default own phase), `play` (gate, default high), `reset` (trigger, default the Transport's reset) |
| Outputs | `pitch`, `gate`, `velocity` (bundles), `end` (trigger) |
| ID | `core.seq.note-cycle` |
| Parameters | `length`: 1 to 64 whole bars, default 2. `loop`: on (default), off. `voices`: 1 to 16, default 8. In the inspector: `mode`, with Legato and Retrigger at 1 voice, and hidden with more, where the oldest note gives way ([polyphony](polyphony.md#allocation), rule 20), and `seed`, for the chances |
| Data | One clip of [notes](module-data.md#notes) |

## The tile

- **The face** is [the phrase picture](module-faces.md#the-phrase-picture). Under it stand Length (Number), Loop (switch), and Voices (Number).
- **Opening the editor** from the face, by a double-click, by the keys, or by [the mark under it](note-editor.md#where-it-opens).
- **Copy phrase and Paste phrase** in the menu of the face take the notes and the length, also to and from a phrase of a [Phrase Sequencer](phrase-sequencer.md#the-tile).
- **A new Note Cycle holds a two-bar phrase,** so it plays as soon as it reaches a synth. It is a small tune over two long bass notes, nine notes in all. Beats count from 1 in each bar, and a length is in beats:

  | Bar | Tune | Bass |
  |---|---|---|
  | 1 | E4 on 1 for 1, G4 on 2 for ½, A4 on 2½ for 1½, G4 on 4 for 1 | C3 on 1 for 4 |
  | 2 | E4 on 1 for 1, D4 on 2 for ½, C4 on 2½ for 2½ | F3 on 1 for 3 |

  Its velocities run from 0.7 to 0.9.
- **Spoken:** "Note Cycle. 2 bars, 9 notes. Loops." With Loop off: "Plays once."

## Rules

1. **One turn of the phase is the whole phrase.** The place is `phase × length`.

2. **With no cable, it runs its own phase:** one turn for each Length, in time with the song.

   - Its place is the transport's position less its anchor. The anchor is bar 1, or the last rise of Play or Reset, by the rule of the [Phrase Sequencer](phrase-sequencer.md) (rule 2 there).
   - The hover text says "Not connected, its own phase, one turn in 2 bars.", with the real Length.
   - **A cable can give the same:** a Phase Span in Repeat, with Bars at the same Length. With nothing in Play, both are the same function of the song's position.
   - *Why not the bar phase as the default:* the input would say "bar phase" and play the phrase over 4 bars, while a cable from the Transport's Bar phase would play it in 1 bar. The name would be wrong. Own phase is on ADR-0043's list of switched inputs, for oscillators.

3. **A cable in Phase drives it, forward and backward.**

   - While the transport is stopped, the place follows the cable and nothing plays, End included ([clock](clock.md#rules), rule 12). At the start, the note under the place sounds, as with no cable.
   - Notes sound while the place is inside them. Backward, a note starts at its end.
   - Play opens and closes the notes. Loop and Reset say "Not used while a phase cable is connected".
   - A step of more than half a turn is a wrap.
   - The Reset input does nothing. The Transport's own reset still starts the chances again. *Why:* the song then plays the same notes each time from bar 1, as with no cable (rule 2).
   - When the cable is taken out, the module's own phase takes over, and Play counts as it is then: nothing sounds while Play is low. If Play rose under the cable and is still high, the phrase starts from its beginning.

4. **With no cable in Phase, a trigger plays the phrase once, and Loop says what a gate does.**

   | | Play rises | Play falls |
   |---|---|---|
   | **A trigger,** Loop on or off | The phrase starts from its beginning, and plays once. | Nothing. It plays to its end. |
   | **A gate, Loop on** | The phrase starts from its beginning, and goes round. | The notes end. |
   | **A gate, Loop off** | The phrase starts from its beginning, and plays once. | Nothing. It plays to its end. |

   - A new rise while it plays starts it again.
   - Loop turned on after a run has ended, with Play still high, goes on with the next round. *Why:* the switch then says what is heard.
   - When the song jumps, a phrase that goes round stays on its own bar lines. One that plays once starts again if the jump is to before its start, and ends, with End, if it is past its end.
   - With nothing in Play, it starts at bar 1 and after each Reset.
   - A rise while the transport is stopped waits at the beginning.
   - The Transport's reset starts it again if Play is high. If not, it ends a run.
   - **It was a trigger if Play falls 1 ms or less after it rose** (48 frames at 48 kHz, rounded down at other rates), with no reset between the two. Until then the two sound the same, so nothing waits to find out. *Why 1 ms:* a trigger is one frame, and no gate that a player hears as a gate is so short.
   - *The cost:* a gate that is high for a frame by accident plays the whole phrase. Patched logic can make one where a feedback loop has its delay in an unlucky place, so the [worked example](arrangement.md#worked-example) places its delays by hand.

5. **End fires each time the phrase comes to its end while it plays,** and also when a cable wraps, either way. A Length that changes on a line where the old and the new one both end does not lose the End. *Why only while playing:* [arrangement](arrangement.md#rules), rule 3.

   **With a cable in Play, a new loop waits 0.2 ms after the line** (rounded up to whole frames: 9 at 44.1 kHz, 10 at 48, 39 at 192) before it starts its notes, and starts them if Play is still high then. A note that begins inside the wait starts at its end. Notes of the old loop end on time.

   - *Why:* logic that hears End answers one frame late for each feedback delay on its way (ADR-0002), and a song made of parts can have more than one. Without the wait, a cycle whose turn is over would strike its first note again. The wait covers as many delays as it has frames, so 9 at 44.1 kHz. The worked example has one. The [Phrase Sequencer](phrase-sequencer.md#what-plays-next) waits as long, for a cable in Select.
   - *The cost:* 0.2 ms at each loop start. It does not add up, because the anchor is the line. A rise of Play does not wait. With no cable in Play, nothing waits.

6. **To join the song in the middle of the phrase,** patch a Phase Span into Phase. Play then only opens and closes the notes. See [arrangement](arrangement.md#rules), rule 2.

7. **Chance is drawn once for a note each time the place comes to it,** from the seed. A Reset starts the draws again, except in the Reset input while a cable is in Phase (rule 3). *Why:* the same patch gives the same notes.

## Acceptance criteria

- [x] With nothing in Play, a Phase Span with the same bars strikes the same notes on the same frames as no cable (`a_phase_span_is_the_same_as_no_cable`).
- [x] One slow ramp plays the whole phrase once, and a falling ramp plays it backward (`a_ramp_plays_the_phrase_either_way`).
- [x] Each cell of rule 4 has a test (`play_starts_the_phrase`). A gate of 48 frames at 48 kHz counts as a trigger, and one of 49 as a gate. A Reset between the rise and the fall makes it a gate (`a_gate_of_one_millisecond_is_a_trigger`).
- [x] Two Note Cycles that start each other through End, 100 times, end on the exact frame of their bar lines (`cycles_that_start_each_other_stay_on_the_line`).
- [x] In the [worked example](arrangement.md#worked-example) of the arrangement, no cycle strikes a note after its last loop, and no Play gate is 1 ms or shorter (`cycles_take_turns_and_strike_no_note_twice`). The test reads the number of delays from End to Play in the compiled schedule.
- [x] A new Note Cycle into a synth sounds with no other cable and no edit (`a_new_cycle_plays_a_synth`).
- [x] A chance of 0.5 plays the same notes again after a Reset (`chance_is_the_same_after_a_reset`).
- [x] Reset does nothing with a cable in Phase (`a_reset_does_nothing_under_a_phase_cable`), and Play counts when the cable is taken out (`the_own_phase_hears_play_under_a_cable`).
- [x] End fires where Length changes on a line that both lengths share (`a_new_length_on_a_shared_line_keeps_the_end`).
- [x] The output is the same at block sizes 1, 77, and 512 (`seq_note_cycle_own_phase`, `seq_note_cycle_swept`).
- [x] A jump of the song, and Loop turned on after a run, do what rule 4 says (`a_run_that_plays_once_follows_a_jump`, `a_run_that_goes_round_keeps_its_lines`, `loop_turned_on_goes_on_with_a_held_gate`).

## Out of scope

- Recording from a keyboard (OQ-15).
- Several phrases that take turns ([Phrase Sequencer](phrase-sequencer.md)).
