# Cables That Set a Choice Specification

Plugging a cable into an input that only one choice uses sets that choice, so a new cable always does something. A module on Clock with an empty Clock input follows the song, so it plays with no cable too.

- **Kind:** living specification.
- **Status:** Implemented. Agreed by Brylie, 2026-12-31.
- **Decision behind it:** none. It builds on [ADR-0066](../adr/0066-a-patched-phase-cable-always-wins.md), whose rule for `phase` stays as it is.
- **Related:** [Key track](filters.md#key-track), rule 9, does this for a filter's Pitch. [Rules for all modules](p1-modules.md#rules-for-all-modules-here), rule 8, says when a module has a port. [Undo](undo.md).

## Goal

> I add a Euclidean Rhythm and plug a Clock Divide into its Clock input. The rhythm steps with the divided clock at once. I do not have to find out that Source was still on Phase.

## Behaviour

1. The player plugs a cable into Clock on a Euclidean Rhythm whose Source is Phase.
2. The cable appears, Source shows Clock, and the module steps on each clock.
3. The status bar says "Euclidean Rhythm: Source is now Clock." A screen reader hears the same words.
4. One undo takes back the cable and the choice.
5. When the player pulls the cable out, Source stays on Clock, and the rhythm goes on with the song.

### The inputs

| Input | Modules | The choice it needs | Set when none of these is on |
|---|---|---|---|
| `clock` | Clock Quantise, Euclidean Rhythm, Arpeggiator, Chord Sequencer, Growing Pattern, Multi-Lane Sequencer, Melody Chain | Source: Clock | Clock |
| `select` | Chord Sequencer, Multi-Lane Sequencer | Source: Select | Select |
| `select` | Selector, Distributor, Scale and Tuning | Mode: Select | Select |
| `trigger` | Selector, Distributor | Mode: Step or Random | Step |
| `trigger` | Scale and Tuning | Mode: Step | Step |
| `in` | Shift Register | Source: Input | Input |
| `trigger` | Pitch Quantiser | Mode: On trigger | On trigger |
| `start` | Phase Span | Mode: Once | Once |

*Why Trigger on the Selector, the Distributor, and Scale and Tuning:* those three work with Trigger as they are added. But once Mode is Select, a cable in Trigger does nothing, which is the same surprise the other way round.

## Rules

1. **A new cable sets the choice.** When the player plugs a cable into an input of the table, and the choice on the module does not use that input, the choice changes to the one in the last column. *Why:* a cable that does nothing makes a player look for a fault.
2. **A choice that already uses the input stays.** A cable in Trigger on a Selector in Random leaves it in Random. *Why:* the player chose it, and the cable works.
3. **The last cable wins.** With a cable in Clock on a Chord Sequencer, a new cable in Select sets Source to Select. The cable in Clock stays. *Why:* the newest cable is what the player is trying out.
4. **A cable in `phase` still wins over both** (ADR-0066). While one is connected, a new cable in Clock or Select does not change Source, and the status bar says "Clock is not used while a phase cable is connected.", with the input's own name. *Why:* the change would do nothing now, and it would surprise the player later, when the phase cable is pulled.
5. **The cable and the choice are one undo step.** *Why:* the player did one thing.
6. **Pulling a cable changes no choice.** (Brylie's decision, 2026-12-31.) *Why:* a player who pulls a cable to plug in another one does not want the module to go back and forth.
7. **The player can change the choice back** with the cable still in, to compare the two. Only the next new cable sets it again.
8. **Every way to make one cable by hand counts:** a drag and the keyboard. [Join](join.md) fills sound and note inputs, and none of those is in the table. A cable moved to one of these inputs, or one that replaces another there, is a new cable.
9. **Nothing else changes a choice.** Opening a patch, paste, duplicate, and an upgrade of an old patch keep the choices as they are saved or copied. Undo and redo put back what the undone step changed: for a cable that set a choice, that is both (rule 5). *Why:* a saved patch must sound as it did.
10. **In a sub-patch,** a cable from the sub-patch's own input to a module inside counts, because the player plugs it into the module. A cable plugged into the sub-patch from outside changes nothing inside. *Why:* it goes to the port of the sub-patch, and what is inside was decided when it was built.
11. **The change is an ordinary edit of the parameter.** While the song plays, the module changes over by its own rules for a change of Source or Mode.

### An empty Clock follows the song

12. **On Clock with no cable in Clock or in `phase`, a module follows the song.** A cable in `phase` still drives the voices it reaches, by rule 4. (Brylie's idea, 2026-12-31.) Its steps come from the bar, exactly as on Phase with no phase cable, at the module's own Steps or Division. Clock Quantise takes its grid from its Note length, as on Notes. *Why:* an input with no cable plays something useful ([ADR-0043](../adr/0043-unpatched-means-normalled.md)). A module that waits for a clock that never comes looks broken.
13. **Any cable in Clock ends that,** also one that is silent. Then each clock moves one step. *Why:* a player who stops a clock on purpose wants the steps to stop.
14. **Plugging and pulling are changes of source,** by each module's rules for a change between Phase and Clock. *Why:* those rules already say when the first step after a change plays, so no note plays twice.
15. **It goes voice by voice.** A voice past a narrower cable counts as having none there (ADR-0043, rule 1), so a voice on Clock follows the song when no cable in Clock and none in `phase` reaches it.
16. **The port says it.** On Clock, the empty input reads "Not connected, follows the song". With a cable in `phase` it says "Not used while a phase cable is connected", as before. This makes `clock` a switched input on these seven modules. The tile shows what plays, as it does on the choice that follows the song.

An empty Select stays as it is: it reads its default and picks one step.

## How it works

The descriptor says which input needs which choices, beside the parameter's other words about its inputs (`ParamSpec::input_choices`), so the app holds no list of modules. The app applies it where Key track's rule 9 is applied today. The engine knows nothing of it: it only gets a cable and a parameter change.

## Acceptance criteria

- [x] For each row of the table and each choice that does not use the input, and with no cable in `phase`, a new cable sets the choice in the last column (rule 1; `a_new_cable_sets_the_choice`).
- [x] A choice that uses the input stays, Random included (rule 2; the same test).
- [x] With a cable in Clock, a new one in Select sets Select, and the first cable stays (rule 3; `the_last_cable_wins`).
- [x] With a cable in `phase`, a new one in Clock or Select leaves Source, and the status bar says why (rule 4; `a_phase_cable_keeps_the_choice`).
- [x] One undo takes back the cable and the choice, and one redo brings both back (rule 5; `the_cable_and_the_choice_are_one_step`).
- [x] Pulling the cable leaves the choice (rule 6; `pulling_a_cable_leaves_the_choice`).
- [x] A drag and the keyboard each set the choice, and Join makes no cable into these inputs (rule 8; `a_drag_sets_the_choice`, `the_keyboard_sets_the_choice`, `a_join_reaches_none_of_these_inputs`).
- [x] Opening, pasting, and duplicating keep the choices (rule 9; `opening_and_duplicating_keep_the_choice`).
- [x] A cable into a sub-patch from outside leaves the choices inside, and one from the sub-patch's own input sets the choice (rule 10; `a_cable_into_a_sub_patch_keeps_the_choices_inside`).
- [x] On Clock with no cable in Clock or in `phase`, each of the seven modules gives the same output as on its choice that follows the song, bit for bit (rule 12; `an_empty_clock_follows_the_song`).
- [x] On Clock with a cable in `phase` and none in Clock, the voices that the cable reaches follow it, and the others follow the song (rules 12 and 15; `a_voice_past_a_narrower_cable_follows_the_song`).
- [x] With a silent cable in Clock, no step moves (rule 13; the same test).
- [x] Plugging a clock and pulling it change Euclidean Rhythm over as a change of Source does, and a voice past a narrower clock cable follows the song (rules 14 and 15; `plugging_and_pulling_a_clock_are_changes_of_source`, `a_voice_past_a_narrower_cable_follows_the_song`).
- [x] The tile follows the song too: Clock Quantise shows Note length, Euclidean Rhythm's ring turns with the bar, and the Multi-Lane Sequencer counts in bars (`an_empty_clock_shows_what_it_follows`, `a_clock_mode_euclid_with_an_empty_clock_follows_the_bar`, `each_source_counts_in_its_own_unit`).
- [x] The empty Clock input says "Not connected, follows the song" on Clock with no cable in `phase`. With a cable there, and on the other choices, it says what it said before (rule 16; `an_empty_clock_shows_what_it_follows`, `an_input_names_the_choices_that_use_it`, `euclids_ports_follow_its_source_and_a_phase_cable`).
- [x] The status bar's words are announced to a screen reader (`a_new_cable_sets_the_choice`).
- [x] A test over the registry finds every input that changes no output on a module as it is added, however it is wired. Each one is in the table, or on a list with its reason, such as an input past the set count (`a_new_cable_is_heard`, `an_input_is_heard_under_its_choices_only`).

## Out of scope

- **Level on MIDI Note and Voice Assigner.** It serves the Quietest choice only. That cable closes a feedback loop, and the choice is offered only with more than one voice, so it needs rules of its own.
- **Inputs past a set count,** such as In 5 to In 8 on a Selector whose Count is 4, or Trigger on a Scale and Tuning with one scale. They are shown as past the count ([module faces](module-faces.md)).
- **A Reset cable.** Reset sends a pattern or a random order back to its start, so with nothing to send back it does nothing. No one choice would make it useful.
- **Hiding an input that the choice does not use.** The jack stays, so the cable can be plugged in to begin with.

## Open points

None.
