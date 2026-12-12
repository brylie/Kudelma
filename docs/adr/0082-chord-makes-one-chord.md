# ADR-0082: Chord makes one chord; the key and the sequence live elsewhere

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related requirements:** FR-LIB-13, FR-LIB-29, FR-VOICE-01, UC10
- **Builds on:** [ADR-0017](0017-primitives-traits-and-abstractions.md) (small modules do one job each), [ADR-0072](0072-math-modules-are-single-purpose.md) (math modules are single-purpose), and ADR-0081 (a module does its job once), which is in review on its own branch
- **Related decisions:** [ADR-0033](0033-one-scale-and-tuning-per-patch.md) (one scale and tuning per patch), [ADR-0038](0038-notes-travel-as-per-voice-signals.md) (notes travel as per-voice signals), [ADR-0043](0043-unpatched-means-normalled.md) (unpatched means normalled), [ADR-0067](0067-music-theory-lives-in-loom-theory.md) (music theory lives in `loom-theory`)
- **Evidence:** [Chord module: UX review and a proposal to make it one chord](../research/2026-12-12-chord-module-ux-review.md)
- **Specification:** [Chord](../design/p2-modules.md#chord-mt-note-02), to be rewritten from this decision

## Context

The Chord module (`loom.note.chord`, MT-NOTE-02) does four jobs on one tile:

- It voices a chord: a root and a shape, with inversion and spread.
- It reads the key: a root or a shape can count steps of the patch scale.
- It sequences: a lane of up to 64 chords, read by phase, clock, or select, with its own division and step count.
- It allocates voices: it is a note source, with `voices`, `mode`, and five note outputs.

The review found that the tile shows none of the relations a player needs. A scale-step chord reads as a bare number, with no key and no shape. A chord that does not fit its cell loses its shape. Every cell is one step wide, however long the chord plays. The key a scale step counts from is named nowhere in the app.

On 2026-12-12 Brylie set the direction: Chord should specify one chord, its root and its voicing, and nothing else. It does not care about the key; the root is the key. Its output is a polyphonic pitch signal, one voice per chord note. Other modules, or abstractions made from them, sequence chords.

## Options considered

1. **Keep Chord and fix its cells.** Show shapes and lengths, and name the key. Nothing breaks. The tile keeps four jobs, and its sequencer and allocator copy the Multi-lane sequencer and Voice assigner.
2. **Split it in two: a voicer, and a progression module with a lane.** Each is smaller. But the progression module still holds the key and the timing, and is designed before the primitives it needs exist.
3. **One chord per module.** Chord voices one chord. Following the key is a second module. Sequencing comes from existing modules now, and from a later abstraction.

## Decision

Option 3. Brylie accepted the five recommendations of the review on 2026-12-12.

1. **Chord voices one chord.** It takes a root (a `root` pitch input, normalled to a `root` note and `octave`), a shape (the interval shapes of today), an inversion, a drop voicing (None, Drop 2, Drop 3, Drop 2 and 4), and a spread. Its output is `pitch`, with the lowest note on voice 1. It does not read the patch scale, and it has no lane, no timing, and no note allocation.
2. **Chord is not a note source.** It makes pitch values, as Pitch math does. A player turns them into notes with a gate, straight into an oscillator and an envelope, or through a Voice assigner.
3. **Its width is fixed at its widest shape, with an `active` gate.** The `pitch` output is always as wide as the largest shape the module offers, four voices today. A second output, `active`, is high on the voices that hold a note and low on the spare ones. *Why:* the width is fixed when the patch compiles, so a width that followed the shape would stop the shape from being modulated, and a triad beside a seventh would pad its spare voice with middle C.
4. **A held chord changes legato.** When a new chord arrives while the gate stays high, a shared note on the same voice keeps ringing, and a moved note changes pitch with no new attack. Striking a voice again when its pitch changes is a job of its own, for a separate per-voice module that serves any pitch source. *Why:* voices sorted by pitch keep a shared note on its voice whenever a smooth voicing keeps it in the same place, and a strike on change is useful well beyond Chord.
5. **Chords that follow the key are a second module, Scale chord.** It takes a step of the patch scale and builds the chord from the scale's own notes, so its quality follows the key: step 2 of C major is D minor, and of D major is E minor. It gives the same `pitch` and `active` outputs, with the same voicing controls, and its tile names the key and the step. *Why:* UC10 asks for a chord written as a scale step that follows a key change, which a chord of fixed intervals cannot do. A separate module keeps Chord free of the key, as asked, and gives each kind of chord a name that says how it behaves.
6. **Chord moves to the pitch category,** as `loom.pitch.chord`, since it no longer plays notes. During the early alpha this needs no alias (AGENTS.md, Project stage).

The words used from here on: a **fixed-shape chord** is a root plus fixed intervals, the same in every key (Chord). A **diatonic chord** is built from the notes of the key, so its quality changes with the key (Scale chord).

## Consequences

- **Chord sequencing has no design yet.** Several Chords into a Selector in Step or Select mode, with `fade` at 0, step through a progression, because a Selector runs once per voice on a polyphonic cable. That is enough for the library item. A Selector in Random mode scrambles a chord, since each voice draws its own number, and a Shift Register delays a chord rather than choosing one. A proper way to write and play a progression, with chord lengths, roman numerals in the patch key, and a player-friendly editor, is open and needs its own design before anything is built.
- **The Chord sequencer library item** (MT-SEQ-07) becomes an abstraction: Chords, a Selector at fade 0 stepped by the Transport's bar trigger, and the play gate masked by `active`, into a Voice assigner.
- **Breaking.** The chord lane (`Chords`), the chord picker, its words, the step grid's chord cells, the example patch, the library item, the reference render, and every test that names `loom.note.chord` change or go in the pull request that replaces the module. The [review](../research/2026-12-12-chord-module-ux-review.md#what-breaks) lists them. The patch format stays at version 1.
- **UC10 changes:** its chord steps use Chord and Scale chord, and its step 2 (shared notes keep sounding) holds through the legato rule of item 4.
- **New catalogue entries:** Scale chord, and the per-voice strike on a pitch change.
- **`loom-theory` keeps its chord code** and gains drop voicings, with tests against published theory (ADR-0067).
- **A key name is needed.** Scale chord, and any later roman numerals, must name the key on the tile. Scale and Tuning names none today. This is worth doing first, and serves Pitch math and the quantiser too.
- **The `level`, `velocity`, `pressure`, and `timbre` ports go,** and with them Chord's exception to the voice count's default of 1 (polyphony, rule 12), since Chord no longer has a voice count.

## Prior art

Tonal harmony writes a chord as a root and a quality, and builds diatonic chords by stacking every other note of a scale (E. Aldwell, C. Schachter, and A. Cadwallader, *Harmony and Voice Leading*, 5th edition, 2019; S. Kostka, D. Payne, and B. Almén, *Tonal Harmony*, 8th edition, 2018). Drop voicings are a standard arranging practice. Modular systems commonly build chords from a root voltage and interval offsets, and leave the sequencing to a separate sequencer. We take the ideas, not any product's design ([ADR-0018](0018-clean-room-module-development.md)).
