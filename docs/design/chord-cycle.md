# Chord Cycle Specification

A module that loops a short row of roots against a short row of chord qualities, so a player hears many chords from a few choices.

- **Kind:** living specification.
- **Status:** Agreed, 2026-12-28. Not built.
- **Decision behind it:** None of its own. Builds on [ADR-0043](../adr/0043-unpatched-means-normalled.md) (unpatched means normalled) and [ADR-0082](../adr/0082-chord-makes-one-chord.md) (voice leading belongs to the module that holds the row).
- **Use case and requirements:** UC10; FR-LIB-13, FR-LIB-14. Catalogue entry MT-SEQ-18.
- **Background:** [Chords and voicings](../learn/chords-and-voicings.md), [Polymeter](../learn/polymeter.md).
- **Related:** [Chord Sequencer](p2-modules.md#chord-sequencer-mt-seq-07), [Polyphony](polyphony.md), [Clock and transport](clock.md).

## Goal

> I pick four root notes: C, F, A, G. I pick three qualities: minor, minor, major. They loop side by side, so I hear twelve chords before anything repeats. I change one quality, and every chord that uses it changes at once.

The Chord Sequencer can hold the same twelve chords, but the player has to work out and write each one, and work them all out again after a change. Here the player sets the two rows, and the module joins them.

## The two rows

- **Roots:** 1 to 8 notes, each any of the twelve note names.
- **Qualities:** 1 to 8 chord qualities, each picked by name.

Both rows move one place at each chord, and each starts again after its own last cell. Chord `n`, counted from 0, takes root `n mod R` and quality `n mod Q`, for `R` roots and `Q` qualities.

**The loop** is the chords until both rows start together again. Its length is the least common multiple of `R` and `Q`:

| Roots | Qualities | Chords in the loop | |
|---|---|---|---|
| 4 | 3 | 12 | Every root meets every quality |
| 4 | 2 | 4 | Each root meets one quality only |
| 8 | 7 | 56 | The longest loop |
| 8 | 8 | 8 | |

Every root meets every quality only when the two lengths share no factor above 1. The module does not say that a pair is left out. It shows the loop, and the player hears it.

With roots C, F, A, G and qualities minor, minor, major:

| | C | F | A | G |
|---|---|---|---|---|
| Chords 1 to 4 | Cm | Fm | A | Gm |
| Chords 5 to 8 | Cm | F | Am | Gm |
| Chords 9 to 12 | C | Fm | Am | G |

## The module

| | |
|---|---|
| ID | `core.seq.chord-cycle` |
| Inputs | `trigger` (trigger, default: the song's own time, [Stepping](#stepping)), `reset` (trigger, default **transport reset**), `gate` (gate, default **play gate**). All `Downmix`. |
| Outputs | `pitch`, `gate` (`Channels::Voices`) |
| Parameters on the tile | `roots` and `qualities`: how many cells each row has, 1 to 8, defaults 4 and 3. `root_1` to `root_8`: C to B. `quality_1` to `quality_8`: the twelve shapes of the [Chord](p2-modules.md#chord-mt-note-02) module. `every`: a note length, 4 bars to 1/32, default **1 bar**. `octave`: whole number −4 to 4, default 0. `voices`: 1 to 16, default **8**. `voice_leading`: Off or On, default **On**. `voicing`: Close (default), Open, Drop 2, Drop 3, or Drop 2 and 4 |
| Parameters in the inspector | `mode`, shown at 1 voice: Legato (default) or Retrigger ([polyphony](polyphony.md#allocation), rule 20). `guide`: a scale or None, default **None**. `guide_root`: C to B, default C, shown when `guide` is a scale |

- **A new module plays at once:** roots C, F, A, G and qualities minor, minor, major. Cells 5 to 8 of the roots start as C, and cells 4 to 8 of the qualities as major.
- **Every cell is a parameter,** not module data. *Why:* a Scene, a MIDI mapping, and a front panel then reach each cell like any other control, so one Scene can hold the qualities of a verse and another those of a chorus. *The cost:* 16 cells in the descriptor.
- **The cells and the guide take no modulation.** *Why:* the two rows are something the player writes and reads. A root that slides by itself is a job for Chord, whose Root is an input.
- **Every, not "Note length",** though it holds the same choices as the controls with that name. *Why:* here it is the time from one chord to the next, not how long a chord sounds.
- **There is no velocity output,** as on the Chord Sequencer, because the rows hold none.

## Rules

### Stepping

1. **With no cable in Trigger, the module follows the song.** The chord is `n = floor(position / every) − floor(anchor / every)`, from the transport's position in each frame. `anchor` is the song position of the last reset, and 0 until there is one. Every row wraps `n` by its own length, to 0 or more. *Why:* the place is worked out and never added up, so it does not drift, and it is the same at every block size ([clock](clock.md#position)). So bar 1 is the first chord until a cable in Reset says otherwise, each chord starts on a line of the song, and stopping the transport holds the place.
2. **With a cable in Trigger, each rising edge moves one chord.** The first after the start or a reset plays the first chord, as on every module that a clock moves. Every is then not used, and it is hidden. Its place on the tile stays empty. *Why the space stays:* the tile must not jump when a cable goes in.
3. **Reset goes back to the first chord.**
   - **With no cable in Trigger,** a reset moves the anchor to the song position of its frame. The first chord strikes at once, and the next chord comes on the next line of the song. The transport's own reset is at position 0, so it puts the anchor back to 0.
   - **Any other jump of the song leaves the anchor.** A new song position gives the chord that belongs there, counted from the same reset.
   - **With a cable in Trigger,** the next trigger plays the first chord. Reset wins a tie with a trigger.
4. **A change to a row's length keeps `n`.** The two rows then point at `n mod R` and `n mod Q` with the new lengths, so a cell can jump. *Why:* the place depends only on the song, the last reset, and the rows, never on when the player made the change.

### Making a chord

5. **A chord is a root name and a quality,** resolved as a named chord of the Chord Sequencer is, in the patch's tuning ([Resolving a chord](p2-modules.md#resolving-a-chord)). The patch's scale changes nothing.
6. **A root is a note, not a place in a key.** Any four notes work, in a key or not. A key change does not move them. *Why:* the technique lets chords leave the key, and a player may want roots that belong to none. *Brylie's decision, 2026-12-28.*
7. **Edits apply at the next chord,** never in the middle of one.

### Playing it

8. **Every chord strikes all its notes,** also when it is the same chord as the one before. The gates are low on the frame of the step, and the whole chord rises on the next. A pitch that both chords have keeps its voice. *Why:* a player who hears a new chord expects all of it, and a voice that starts again needs one low sample ([polyphony](polyphony.md#rules), rule 21).
9. **Gate decides when chords sound.** Its rise strikes the whole chord that is due, and its fall releases it. With no cable, chords sound while the transport plays.
10. **With fewer voices than notes,** the lowest notes sound.

### Voice leading

With Voice leading On, each chord takes the inversion that keeps the notes moving as little as they can, all the way round the loop. With it Off, every chord is in root position.

The measure is the Chord Sequencer's ([Voice leading](p2-modules.md#voice-leading)): the same candidates, the same window of half an octave each way round the first chord, and the same sum of distances. One thing is different:

11. **The step from the last chord back to the first counts too.** The module knows the whole loop, so it chooses the inversions together: the first chord stays in root position, and the others are the set with the least movement in all, the way back included. On a tie, the set with the lower inversion wins, at the first chord where two sets differ. *Why:* a loop goes round many times, so a jump at its end is heard each time.
12. **The voicing depends only on the rows and the tuning,** never on what played before. A jump, a reset, or a trigger at any moment gives the same notes for the same chord of the loop. *Why:* determinism (AGENTS.md, hard rule 3). The same name can still sound in two inversions at two places of the loop.
13. **Octave and Voicing come after the choice.** They move or open every chord by one rule, and do not change which inversion is chosen. *Why this keeps the chords smooth:* a voicing moves the same notes of each triad, such as the second from the top, by whole octaves. Each note then moves as far as it did before.
14. **The choice is made once for each change** of the rows or the tuning, at the next chord, in a fixed store of 56 chords, with no allocation. It is at most 56 chords of 4 candidates, each measured against the 4 candidates before it.

### Voicing

A voicing takes the notes of the chord, in order from low to high, and moves some of them by an octave.

| Voicing | What it moves | C major (C4 E4 G4) | C dominant 7 (C4 E4 G4 Bb4) |
|---|---|---|---|
| **Close** | Nothing | C4 E4 G4 | C4 E4 G4 Bb4 |
| **Open** | Every second note from the lowest, up | C4 G4 E5 | C4 G4 E5 Bb5 |
| **Drop 2** | The second note from the top, down | E3 C4 G4 | G3 C4 E4 Bb4 |
| **Drop 3** | The third note from the top, down | C4 E4 G4 | E3 C4 G4 Bb4 |
| **Drop 2 and 4** | The second and the fourth from the top, down | C4 E4 G4 | C3 G3 E4 Bb4 |

- **One list.** *Why not the Drop and Spread of Chord:* all five answer one question, how the notes are spaced, and they have names that musicians use. *The cost:* a drop and a spread cannot be combined, and the wider spreads are not offered. A patch can still make them ([Where its job ends](#where-its-job-ends)).
- **The notes are the same as Chord's,** with the same code ([The voicing](p2-modules.md#the-voicing)). Open is Chord's Spread 1.
- **Drop 3 and Drop 2 and 4 need four notes,** so they leave a triad as it is. While no quality in the row has four notes, the list says "Needs four notes" beside them.

### The example, voiced

The example, close, in a 12-note tuning. "One by one" is the Chord Sequencer's way, where each chord only looks at the one before:

| Chord | One by one | Round the loop |
|---|---|---|
| 1. Cm | C4 Eb4 G4 | C4 Eb4 G4 |
| 2. Fm | C4 F4 Ab4 | C4 F4 Ab4 |
| 3. A | C#4 E4 A4 | C#4 E4 A4 |
| 4. Gm | D4 G4 Bb4 | D4 G4 Bb4 |
| 5. Cm | Eb4 G4 C5 | Eb4 G4 C5 |
| 6. F | F4 A4 C5 | F4 A4 C5 |
| 7. Am | E4 A4 C5 | E4 A4 C5 |
| 8. Gm | D4 G4 Bb4 | D4 G4 Bb4 |
| 9. C | E4 G4 C5 | **C4 E4 G4** |
| 10. Fm | F4 Ab4 C5 | **C4 F4 Ab4** |
| 11. Am | E4 A4 C5 | **C4 E4 A4** |
| 12. G | D4 G4 B4 | **B3 D4 G4** |
| Back to 1 | 800 cents | **400 cents** |
| All movement | 8,000 cents | **7,700 cents** |

## The tile

- **Qualities stand above Roots.** *Why:* the roots are then the column heads of the loop under them.
- **A cell** shows its note name or the short name of its quality, such as "m", "maj7", or "sus4".
- **"+"** follows the last cell of each row. It opens the same choices, and the pick is added at the end. With eight cells it goes away.
- **The loop** is a box under the rows with every chord the two rows make. A line is one pass of the roots, so each chord stands under its root. No loop needs more than eight lines, and the box keeps its size.
- **Now:** a green ring goes round the root, the quality, and their chord in the loop. The ring is a shape, so it does not depend on hue. No ring shows before the first chord.
- **Above the loop,** in the same box, are the full name of the chord that plays, such as "F minor", and "Repeats after 12 chords". With one chord, it is "Repeats after 1 chord".
- **Below the box:** Every, Octave, Voices, and the Gate light, then Voice leading and Voicing.
- **Zoomed out,** the names in the cells and the loop go when they are too small to read. The rings and the name of the chord stay.

### Folding the loop away

A long loop is a lot to look at, and a player who knows the rows may not need it.

- **A small triangle** stands before the chord's name, in the line above the loop. It points down while the loop shows, and right while it is folded away. A click on it, or Enter or Space with the focus on it, changes it. It follows the WAI-ARIA Authoring Practices' [disclosure](https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/) pattern, and its name is "Loop".
- **The line stands above the loop,** so the triangle stays under the pointer and the name of the chord stays in its place when the loop folds.
- **Folded, the tile gets shorter.** The rows, the name of the chord, and "Repeats after 12 chords" stay, so the player still sees what plays and how long the loop is.
- **Opening it follows the rule for [a tile that grows](free-places.md#a-tile-that-grows),** so it never covers another module.
- **A new module shows the loop.** *Why:* it is how a player sees what the two rows do.
- **It is saved with the patch, for each module,** and it is one undo step. *Why a step:* opening the loop can move the tile.
- **It changes no sound.** Voice leading works out the whole loop either way.

### Changing the rows

| | Pointer | Keys, inside the rows |
|---|---|---|
| Change a cell | Click it, then the choice | Enter, choose, Enter |
| Add a cell | Click "+", then the choice | The arrows to "+", Enter, choose, Enter |
| Remove a cell | Click it, then Remove | Delete or Backspace |
| Move a cell | Drag it | Alt with Left or Right |
| Go to the other row | | Up or Down |
| Leave the rows | | Escape |

- **A click on a root opens twelve keys,** as on a piano. The keys A to G go to that note.
- **A click on a quality opens the list of names.**
- **The last cell of a row cannot be removed,** so its menu has no Remove.
- **While a cell is dragged,** a white line shows where it lands.
- **Each change is one undo step.** Moving a cell moves its value. A MIDI mapping or a Scene stays with the place in the row.
- The keys for moving and removing follow the WAI-ARIA Authoring Practices' [rearrangeable listbox](https://www.w3.org/WAI/ARIA/apg/patterns/listbox/examples/listbox-rearrangeable/), turned sideways.

### The scale guide

The keys that open from a root also hold **Guide**: None, or a scale and its root. The root's list stands before the scale's, and is hidden with None. With a scale, dots mark the notes of that scale on the keys. The scales are Major (Ionian), Minor (Aeolian), Major pentatonic, Minor pentatonic, Dorian, Phrygian, Lydian, Mixolydian, and Locrian.

- **It helps the player choose, and it changes no sound.** Every key can be picked, and a root outside the scale looks like any other.
- **It is one setting for the module,** saved with the patch. It does not follow the patch's Scale and Tuning module. *Why:* the roots do not follow it either, so a guide that did would suggest that they do.

### Spoken

- **The tile:** "Chord Cycle. 4 roots, 3 qualities. Repeats after 12 chords."
- **A cell:** "Root 2 of 4, F" or "Quality 3 of 3, major". With a guide, a key says whether it is in the scale: "E flat, not in C major".
- **The loop** is one element, which reads its chords in order when the player asks for it. A new chord is not announced, so speech does not cover the music.

## Where its job ends

**Chord Cycle decides which notes sound and when.** What happens to the notes after that belongs to the modules that take them:

| To | Patch the outputs into |
|---|---|
| Give each note of the chord its own sound | [Chord Parts](../modules/core.voice.parts.md) |
| Make a chord very wide | [Chord Parts](../modules/core.voice.parts.md), then a [Pitch Math](../modules/core.pitch.math.md) on each part to move it by octaves |
| Play the notes one after another | [Arpeggiator](../modules/core.note.arpeggiator.md) |
| Spread the start of the notes, as a strummed guitar does | [Strum](../modules/core.note.strum.md) |

*Why voicing stays inside:* voice leading and voicings work on whole chords, and need the notes in order from high to low. On the cable, the tail of the last chord is among the notes of the next, so a module after this one would have to guess which notes belong together.

## Decisions

| Question | Decision |
|---|---|
| A module of its own, or a row in an existing sequencer? | Its own (Brylie, 2026-12-28). The Multi-Lane Sequencer and the Chord Sequencer have ideas, such as repeats, that mean nothing for a list of qualities. |
| Separate small blocks instead? | Not now (Brylie, 2026-12-28). Blocks that each know one list cannot voice the whole loop. |
| Roots as notes or as steps of a scale? | Notes, with a scale as a guide (Brylie, 2026-12-28). |
| Does it do voicings itself? | Yes, with one Voicing list in place of Chord's Drop and Spread (Brylie, 2026-12-28). |
| One trigger for both rows, or one each? | One. Voice leading needs to know which chord comes next, and two triggers could meet in any order. |
| The name | Chord Cycle, beside [Note Cycle](note-cycle.md) (Brylie, 2026-12-28, with the specification). |
| The look | The drawing with two rows and the whole loop, which folds away (Brylie, 2026-12-28). |

## Acceptance criteria

- [ ] Every pair of lengths from 1 to 8 gives a loop of the least common multiple, and chord `n` is root `n mod R` with quality `n mod Q` (test).
- [ ] The example plays the twelve chords of the table, with the notes of "Round the loop", over three rounds (test).
- [ ] With no cable in Trigger, each chord starts on the exact frame of its line for 1,000 chords, also across a tempo change (test).
- [ ] With no cable in Trigger, a cable in Reset partway through a chord length strikes the first chord on that frame, and the second chord starts on the next line. A new song position keeps the count from that reset, and the transport's reset clears it (tests).
- [ ] With a cable, the first trigger after the start and after a reset plays the first chord (test).
- [ ] For 1,000 pairs of rows from a seed, no other set of inversions with the same first chord moves less round the loop. Short loops are checked against every set (test).
- [ ] The same chord of the loop has the same notes after a jump, a reset, and a schedule swap (test).
- [ ] Octave and Voicing do not change the inversions, and each voicing gives the notes of the Chord module with the matching Drop or Spread (test).
- [ ] Two chords in a row with the same name both strike (test).
- [ ] The chord that sounds does not change when a row is edited. The next one does (test).
- [ ] Working out the longest loop allocates nothing and fits the block budget at 64 frames and 48 kHz (test and benchmark).
- [ ] The output is the same at block sizes 1, 77, and 512 (reference test).
- [ ] Each row of the table in [Changing the rows](#changing-the-rows) works, by pointer and by keys, as one undo step (tests).
- [ ] Folding the loop makes the tile shorter and changes no sample of the output. Opening it beside another module covers nothing. Undo restores both the fold and the place (tests).
- [ ] A Scene changes a quality, and the loop on the tile follows (test).
- [ ] 8 roots against 7 qualities can be read at 100% and at the zoom a new patch opens at (sheet, looked at).

## Out of scope

- **Rests, repeats, accents, and chances.** The [Chord Sequencer](p2-modules.md#chord-sequencer-mt-seq-07) and the Gate input cover rests.
- **A trigger for each row.** A row that should move more slowly repeats its cells: C, C, F, F holds each root for two chords, and voice leading still knows the whole loop.
- **A third row,** such as inversions or lengths.
- **Small blocks for the same technique:** a List module, and a Quality input on Chord.
- **A phase input,** which would let a loop run backward or at a bent speed. Trigger and Every are the only two ways to step, so the module stays easy to start with.
- **A signal when every pair has played.** The rows just loop.
- **Chords that hold their shared notes.** Every chord strikes.
- **Copying the loop into a Chord Sequencer** to change single chords.

## Background to write

A page in `docs/learn/` explains harmony where the roots and the qualities follow separate patterns, with sources that were read. It is written with the module.
