# Cables That Set a Choice Specification

Plugging a cable into an input that only one choice uses sets that choice, so a new cable always does something.

- **Kind:** living specification.
- **Status:** Agreed (Brylie, 2026-12-31). Not built yet, except Key track on the filters.
- **Decision behind it:** none. It builds on [ADR-0066](../adr/0066-a-patched-phase-cable-always-wins.md), whose rule for `phase` stays as it is.
- **Related:** [Key track](filters.md#key-track), rule 9, does this for a filter's Pitch. [Rules for all modules](p1-modules.md#rules-for-all-modules-here), rule 8, says when a module has a port. [Undo](undo.md).

## Goal

> I add a Euclidean Rhythm and plug a Clock Divide into its Clock input. The rhythm steps with the divided clock at once. I do not have to find out that Source was still on Phase.

## Behaviour

1. The player plugs a cable into Clock on a Euclidean Rhythm whose Source is Phase.
2. The cable appears, Source shows Clock, and the module steps on each clock.
3. The status bar says "Euclidean Rhythm: Source is now Clock." A screen reader hears the same words.
4. One undo takes back the cable and the choice.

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

*Why Trigger on the Selector, the Distributor, and Scale and Tuning:* those three work with Trigger as they are added. But once Mode is Select, a cable in Trigger does nothing, which is the same surprise the other way round.

## Rules

1. **A new cable sets the choice.** When the player plugs a cable into an input of the table, and the choice on the module does not use that input, the choice changes to the one in the last column. *Why:* a cable that does nothing makes a player look for a fault.
2. **A choice that already uses the input stays.** A cable in Trigger on a Selector in Random leaves it in Random. *Why:* the player chose it, and the cable works.
3. **The last cable wins.** With a cable in Clock on a Chord Sequencer, a new cable in Select sets Source to Select. The cable in Clock stays. *Why:* the newest cable is what the player is trying out.
4. **A cable in `phase` still wins over both** (ADR-0066). While one is connected, a new cable in Clock or Select does not change Source, and the status bar says "Clock is not used while a phase cable is connected.", with the input's own name. *Why:* the change would do nothing now, and it would surprise the player later, when the phase cable is pulled.
5. **The cable and the choice are one undo step.** *Why:* the player did one thing.
6. **Pulling a cable changes no choice.** *Why:* a player who pulls a cable to plug in another one does not want the module to go back and forth. The choice shows on the tile, and undo of the pull or of the plug takes the player back.
7. **The player can change the choice back** with the cable still in, to compare the two. Only the next new cable sets it again.
8. **Every way to make one cable by hand counts:** a drag, the keyboard, and [Join](join.md). A cable moved to one of these inputs, or one that replaces another there, is a new cable.
9. **Nothing else changes a choice.** Opening a patch, paste, duplicate, undo, redo, and an upgrade of an old patch keep the choices as they are saved or copied. *Why:* a saved patch must sound as it did.
10. **In a sub-patch,** a cable from the sub-patch's own input to a module inside counts, because the player plugs it into the module. A cable plugged into the sub-patch from outside changes nothing inside. *Why:* it goes to the port of the sub-patch, and what is inside was decided when it was built.
11. **The change is an ordinary edit of the parameter.** While the song plays, the module changes over by its own rules for a change of Source or Mode.

## How it works

The descriptor says which input needs which choices, beside the parameter's other words about its inputs (`ParamSpec::unplugged`), so the app holds no list of modules. The app applies it where Key track's rule 9 is applied today. The engine knows nothing of it: it only gets a cable and a parameter change.

## Acceptance criteria

- [ ] For each row of the table and each choice that does not use the input, a new cable sets the choice in the last column (rule 1).
- [ ] A choice that uses the input stays, Random included (rule 2).
- [ ] With a cable in Clock, a new one in Select sets Select, and the first cable stays (rule 3).
- [ ] With a cable in `phase`, a new one in Clock or Select leaves Source, and the status bar says why (rule 4).
- [ ] One undo takes back the cable and the choice, and one redo brings both back (rule 5).
- [ ] Pulling the cable leaves the choice (rule 6).
- [ ] A drag, the keyboard, and Join each set the choice (rule 8).
- [ ] Opening, pasting, and duplicating keep the choices (rule 9).
- [ ] A cable into a sub-patch from outside leaves the choices inside (rule 10).
- [ ] The status bar's words are announced to a screen reader.
- [ ] A test over the registry finds every input that changes no output on a module as it is added, however it is wired. Each one is in the table, or on a list with its reason, such as an input past the set count.

## Out of scope

- **Level on MIDI Note and Voice Assigner.** It serves the Quietest choice only. That cable closes a feedback loop, and the choice is offered only with more than one voice, so it needs rules of its own.
- **Inputs past a set count,** such as In 5 to In 8 on a Selector whose Count is 4. They are shown as past the count ([module faces](module-faces.md)).
- **Hiding an input that the choice does not use.** The jack stays, so the cable can be plugged in to begin with.

## Open points

None.
