# Chord module: UX review and a proposal to make it one chord

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-12, on `main` at 8e0f09e38 (after PR 1146).
- **Question:** how does the Chord module (`loom.note.chord`, MT-NOTE-02) read and work for a player, and how should it change so that it does one job?
- **Used by:** [ADR-0082](../adr/0082-chord-makes-one-chord.md), which records the five decisions, and the rewrite of the [Chord spec](../design/p2-modules.md#chord-mt-note-02) that follows it. Decisions go there, not here.

Do not update this snapshot later; write a new one.

## Method

- Drew the module sheet (`--module-sheet`) and the driven window of `loom.note.chord`, and the sheet of `loom.pitch.scale` as its sibling, with `.claude/skills/ux-review/scripts/module-pictures.sh`.
- Wrote a patch with six chords: scale-step roots with Scale triad and Scale seventh shapes, one chord with an inversion, one Bb major 7 with a spread, and two empty steps. Drew it with `--screenshot-window` and read its words with `--dump-ui`.
- Read the Chord spec, the [chord lane](../design/module-data.md#chords), [polyphony](../design/polyphony.md) (rules 4 to 7, 12, 16, 23, 28 and the Voice assigner), [scale and tuning](../design/scale-and-tuning.md), the [Selector](../design/p2-modules.md#selector-mt-route-01), the [Shift Register](../design/logic-and-gate-tools.md#shift-register-mt-logic-06), [Pitch math](../design/note-effects.md#pitch-math-mt-pitch-01), the [theory catalogue](../product/theory-catalogue.md), UC10, and ADR-0017, ADR-0033, ADR-0067, and ADR-0072. ADR-0081 ("A module does its job once") is in flight on the branch `claude/one-job-adr` and was read there; it is not on `main`.
- Listed every file that names the module, its lane, or its library item.

**Limits.**

- No audio was heard (`--fake-audio`). No assistive technology was used, and no real player was watched.
- The specs were read before the first look, so the first look below is not a fresh one.
- The sheet always draws an empty lane, so filled cells were judged from one driven window and one patch of my own, not from every state.
- No keyboard-only walk of the live picker was made in this run. The picker's keys are covered by tests in `crates/loom-app/src/chord_lists/picker_tests.rs`, and the proposal below removes the picker, so a walk would judge a part that goes.
- The claims about Selector and Voice assigner carrying a chord are read from their specs (rules 4, 6, and 16 of polyphony). No patch was rendered to check them. They are marked **read, not seen**.

## Summary

Chord works, and its picker is careful about words and keys. But one tile holds four jobs: a chord's shape and voicing, the key it is read in, a step sequencer with its own timing, and a voice allocator. The tile shows none of the relations a player needs: a cell says "6" with no key, no shape, and no length, and the key it is relative to is named nowhere in the app.

Brylie's direction, given during this review, is to make Chord one chord: a root, a shape, and a voicing, out as a polyphonic pitch cable. Sequencing, timing, and the key move to other modules. This snapshot answers the first-look points, then works that direction through, with what it costs and what must be settled first.

## First look

From the driven window and the six-chord patch:

- The eye goes first to the seven inputs and the nine controls at the top. The chords, the reason the module exists, sit in the lower third, under a gap.
- The cells read "1 4 6", two blank cells with a line, "2 5 Bb". I cannot tell what the numbers count, which chords are minor, or that step 3 lasts three steps.
- "Chords" is a caption between the grid and the lists, so it reads as the lists' title, not the grid's.
- Source, Division, and Steps say this is a sequencer. Mode and Voices say it is a voice allocator. Octave, Inversion, and Spread say it is a voicer. That is three modules' controls on one tile.

## Findings on the module as it is

| # | Area | Lens | Finding | Priority |
|---|---|---|---|---|
| 1 | Cells | Usability | A scale-step cell shows a bare number; its key and shape are not shown | High |
| 2 | Cells | Function | A cell drops its shape when the symbol does not fit: Bb major 7 reads "Bb" | High |
| 3 | Key | Usability | The key a scale step counts from is named nowhere: not on Chord, not on Scale and Tuning | High |
| 4 | Scope | Gestalt | One tile holds a voicer, a sequencer, and an allocator | High (the cause of 5 to 7) |
| 5 | Cells | Usability | Equal-width cells hide how long each chord plays | Medium |
| 6 | Voicing | Function | Inversion is per chord; spread is per chord only in the file; no drop voicings | Medium |
| 7 | Layout | Gestalt | The chords sit low, under a gap, and their caption sits under the grid | Low |

### 1. A scale-step cell shows a bare number

- **What a player meets:** cells "1", "4", "6", "2", "5". Step 3 is a Scale seventh in first inversion and reads "6", exactly as a Scale triad on 6 would.
- **Why it matters:** the cell is the only view of the progression. A player cannot read the harmony back without opening each cell. Usability, and the spec's own aim that the cell shows "its chord's short symbol".
- **Evidence:** seen, `degrees-window.png`, the grid row. The words for a screen reader do name the shape ("step 3, scale step 4, scale triad, root position", read in the spec), so a sighted player gets less than a screen reader user.
- **Direction:** see [Labels](#labels). In the proposal the cell goes away with the lane.

### 2. A shape that does not fit is dropped

- **What a player meets:** Bb major 7 with spread 2 reads "Bb". G 7 in the driven window reads "G 7", so the shape is drawn only when it fits.
- **Why it matters:** "Bb" reads as Bb major. The cell then names a different chord from the one that plays. Function: it misleads.
- **Evidence:** seen, `degrees-window.png`, cell 8.
- **Direction:** a cell that cannot fit its symbol shows a shorter form that keeps the quality, in our own words (such as "Bb M7"), or the cell widens. Moot if the lane goes.

### 3. The key is named nowhere

- **What a player meets:** the Root list offers "Scale step 1" and up. Nothing says which scale. With no Scale and Tuning module, the patch scale is every note in (chromatic, root 0), so "Scale triad" on step 1 plays C, D, E. The inspector says "Scale root: Not used in Patch", which hides the relation more than it shows it.
- **Why it matters:** "relative to what" is the first question about any scale step. ADR-0033 reads the scale through the context, with no cable, so the tile must show the relation. Brylie's first-look point 2.
- **Evidence:** seen, the inspector in `degrees-window.png`; seen, the Scale and Tuning sheet, where the roots are numbers (0 to 63) and no key name appears; read, [scale and tuning](../design/scale-and-tuning.md#following-the-scale), "A patch with no Scale and Tuning module gives 12 equal divisions, every class in, root 0".
- **Direction:** any module that counts scale steps names the active scale on its tile ("C major" in a 12-note tuning, "Scale 1, root 0" otherwise). Note names (TH-INT-01) are planned; a key name needs TH-HARM-01. This finding stands whatever happens to Chord, because Pitch math and the quantiser count scale steps too.

### 4. Four jobs on one tile

- **What a player meets:** seven inputs, five outputs, nine controls, a 64-step grid, and three lists on an 18 × 18 tile.
- **Why it matters:** ADR-0017 asks for primitives with one job, ADR-0072 applied it to math, and ADR-0081 (in flight) says a module does its job once. Chord's step reading copies the Multi-lane sequencer's rules, and its allocator copies Voice assigner's. A player who knows those modules has to learn them again inside Chord.
- **Evidence:** read, the spec's port and parameter table; seen, the driven window.
- **Direction:** the proposal below.

### 5. Equal cells hide length

- **What a player meets:** step 3's chord plays steps 3 to 5, but its cell is as wide as the others, followed by two cells with a thin line.
- **Why it matters:** a chord chart is read by length. Brylie's point 5.
- **Evidence:** seen, `degrees-window.png`.
- **Direction:** in the proposal, length belongs to whatever steps the chords (a clock, a sequencer). A later progression editor that holds lengths draws each chord as wide as it plays.

### 6. Voicing per chord is partial

- **What a player meets:** the picker sets inversion per chord. Spread per chord exists in the file (`octave_spread`) but has no control. There is no drop voicing.
- **Why it matters:** Brylie's point 7. Drop voicings are a common way to open a four-note chord for a keyboard or guitar range.
- **Evidence:** read, the chord lane fields and the picker's three lists; seen, the picker.
- **Direction:** in the proposal each Chord module is one chord, so every voicing control is per chord by construction.

### 7. Layout

- **What a player meets:** a gap of about four units between the Octave row and the grid, and "Chords" under the grid.
- **Evidence:** seen, the sheet and the driven window.
- **Direction:** moot if the lane goes. Otherwise, put the caption above the grid and close the gap.

## Accessibility

- **What works:** the picker's words are complete and consistent. Each list names its step ("Root, step 4"), inert lists stay in the Tab order and say why, Continue says what now plays, and every pick is one undo step (read, spec; covered by the picker tests).
- **Finding 1 is partly an accessibility gap the other way:** a screen reader hears "scale step 4, scale triad", while a sighted player sees "4". The visual cell carries less than the spoken one.
- **The `--dump-ui` summary** reads "Chords set on 6, rests on 0 of 8 steps", which is clear.
- **Not checked:** focus visibility on filled cells, and the live keyboard walk (see Limits).
- **For the proposal:** a one-chord tile has select lists and numbers only, which follow the existing select list pattern ([select list keys](../design/panel-widgets.md#select-list)). Its face must give its resolved chord as text, not only as dots on a keyboard.

## Brylie's first-look points, answered

1. **Mixed levels of abstraction.** Agreed, finding 4. The tile is a voicer, a key reader, a sequencer, and an allocator.
2. **"Root: Scale step 1" says nothing about what it is relative to; no scale input.** Agreed, finding 3. There is no scale input by design (ADR-0033: one scale per patch, read through `ctx.scale_at`), so the relation must be shown, and today it is shown nowhere. In the proposal Chord does not read the key at all, so the question goes away for Chord.
3. **Chord shapes mixed with tonality.** Agreed. The Shape list mixes interval shapes (Major, Minor 7) with Scale triad and Scale seventh, and the Root list mixes note names with scale steps. Four combinations follow, each with its own rule, including "a root not in the scale counts from the scale note below it". See [Fixed shape and diatonic](#fixed-shape-and-diatonic).
4. **Division and Steps put timing inside it.** Agreed. They copy the Multi-lane sequencer's reading rules. The proposal moves timing out entirely.
5. **Equal-width cells hide each chord's length.** Agreed, finding 5.
6. **Cells "1 4 6 2 5 3" do not say what they are relative to.** Agreed, findings 1 and 3. See [Labels](#labels).
7. **Per-chord inversion, drop, and spread.** Partly there (inversion), partly hidden (spread), missing (drop). One chord per module gives all three per chord.

## The proposal: Chord makes one chord

Brylie's direction (2026-12-12, in this session): Chord specifies one chord, its root and its voicing (such as drop 2 or first inversion), and nothing else. It does not know the key: the root is the key. It outputs a polyphonic pitch signal, three voices for a triad, in the order the voicing gives. Chords are sequenced by other modules, from a Shift Register or a Selector up to higher-level abstractions with a better experience.

This fits ADR-0017 (primitives, with abstractions for familiar devices), ADR-0081 rule 4 (voices belong to polyphonic cables), and rule 5 (higher-order uses ship as abstractions).

### What the module does

- **In:** `root` (pitch). Unpatched, it reads the `root` parameter (unpatched means normalled, ADR-0043).
- **Out:** `pitch`, one voice per chord note, lowest note on voice 1.
- **Parameters:** `root` (a note name select list, C to B, plus `octave`), `shape` (select list: the twelve interval shapes of today), `inversion` (number), `drop` (select list: None, Drop 2, Drop 3, Drop 2 and 4), `spread` (number, today's formula).
- **Order:** shape, then inversion, then drop, then spread, then the pitch-range fold and the merge of duplicates, all in `loom-theory`.
- **Drop voicings:** from a close voicing, move the second note from the top (Drop 2), the third (Drop 3), or the second and fourth (Drop 2 and 4) down one octave. This is standard arranging practice (M. Levine, *The Jazz Theory Book*, 1995, the chapters on voicings; check the chapter before the spec cites it). Drop 3 and Drop 2 and 4 need four notes; on a triad they are hidden or act as None (the spec decides).
- **Face:** the resolved chord as text ("D minor 7, drop 2") and its notes on a small keyboard or pitch line. The text is what a screen reader hears.
- **Gone:** `phase`, `clock`, `reset`, `select`, `division`, `steps`, `read`, the lane and its picker, `voices`, `mode`, `level`, `velocity`, `pressure`, `timbre`, and the Patch/Own scale setting.

### What must be settled before the spec

These are the points where "a polyphonic pitch signal" meets rules the engine already has. Each needs Brylie's call; a recommendation is given.

1. **Source or per-voice values.** Today Chord is a source (polyphony rules 18 to 28): it allocates voices and gives five outputs. A one-chord module that outputs pitches is not a source: it makes values, like Pitch math. **Recommend:** not a source. It outputs a `Voices`-width pitch cable with no allocator. A player who wants notes puts a gate beside it and a Voice assigner after it, or patches pitch and gate straight into an oscillator and an envelope (polyphony: "a 4-voice pitch bundle with a mono gate gives a 4-note chord on each edge", read, not seen).
2. **How wide the cable is.** Widths are found when the graph compiles (polyphony rule 8), and a voice count that changes the graph cannot be modulated (rule 12). So either the width follows `shape`, and `shape` cannot be modulated or sequenced without a recompile, or the width is fixed. **Recommend:** fixed at the widest shape the module offers (4 today), with the spare voices marked silent (point 3). Then `shape` can be modulated, and a triad and a seventh can share one Selector.
3. **What a spare voice plays.** A narrower cable is padded with the port default (rule 6), which for a pitch is middle C. A triad on a 4-wide path would sound a C under every chord once a mono gate reaches voice 4. **Recommend:** Chord also outputs `active`, a per-voice gate that is high on voices that hold a note. A patch multiplies its own gate by it, or joins the two with a logic AND. *Alternative:* a `gate` input passed through per voice and held low on spare voices. That keeps one cable for the player but gives Chord a second job; the spec should weigh it.
4. **Keeping shared notes ringing.** Today Chord sends note-offs only for pitches that leave (rule 23), so a shared note keeps its envelope. With a pitch cable, voice *i* is "the *i*-th note from the bottom". When a gate stays high across a change, every voice moves to its new pitch with no new attack: shared notes keep ringing (good) and moved notes glide or jump without a strike (a change from today). Because voices are sorted by pitch, a shared note stays on the same voice whenever the voicing keeps it in the same rank, which a smooth inversion does: G4 C5 E5 to A4 C5 E5 keeps C5 and E5 on voices 2 and 3. **Recommend:** accept legato as the default, and make "strike a voice whose pitch changed" a separate per-voice job (a small note effect, or a mode of Gate shaper), so it serves any pitch source, not only Chord. Needs its own catalogue entry.
5. **The diatonic case.** See below. This is the main conflict with UC10.

### Fixed shape and diatonic

Two kinds of chord need two clear names, because they behave differently when the key changes.

- **A fixed-shape chord** is a root plus fixed intervals: "D minor 7" is D, F, A, C in any key. Moving its root moves every note by the same amount, so I, IV, V on a moving root are three major chords (parallel harmony).
- **A diatonic chord** is built from the notes of a key: "the chord on step 2" stacks every other scale note from step 2, so in C major it is D minor and in D major it is E minor. Its quality follows the key.

Brylie's one-chord module is the fixed-shape kind. UC10 needs the diatonic kind: step 1 writes "the fifth chord of the scale", and step 6 says a scale-step chord follows a scale change. So the proposal must not drop it silently. Options:

- **A. A second module, Scale chord.** Its input is a scale step, and its output the same pitch cable, built from the patch scale (ADR-0033) with the same inversion, drop, and spread. It shows the key it reads ("C major, step 2: D minor"). One job: a diatonic chord. **Recommended.** It keeps Chord key-free, as Brylie asked, and gives the diatonic case a module whose name says it.
- **B. Chord, then a quantiser per voice.** A fixed shape on a moving root, snapped to the scale by Pitch quantise, which runs per voice. With the lower note on a tie, a major 7 shape snapped to C major gives the diatonic seventh on all seven steps (worked by hand, not run). It is fragile: it rests on the tie rule and fails for other shapes and scales. Not recommended as the answer, but worth knowing.
- **C. A root from Pitch math and fixed shapes chosen by hand.** The player picks the quality of each chord. This is how a lead sheet is written, and needs nothing new, but a key change does not change the qualities, so UC10 step 6 fails.
- **D. Drop the diatonic case.** UC10 changes. Not recommended; following the key is a stated goal (FR-LIB-29).

### Sequencing chords

- **Selector** (read, not seen). Several Chords into a Selector's inputs make the Selector run once per voice (polyphony rule 4), so it picks one whole chord. Step mode on a bar trigger steps through them; Select mode with a phase picks by position. Three cautions:
  - Set `fade` to 0. Its default of 5 ms crossfades values, which on a pitch is a glide between chords.
  - Do not use Random mode. A seeded module mixes the voice into its seed (rule 16), so each voice would draw its own chord and the chord would scramble.
  - Up to eight chords per Selector.
- **Shift Register** (read). It delays one input down its stages on each clock. It does not choose among chords; it can delay a chord line, or, in Loop mode with values, recycle a chord it was given. So it is not the way to step through a written progression.
- **The Chord sequencer library item** becomes an abstraction: four Chords, a Selector at fade 0 stepped by the Transport's bar trigger, the play gate masked by `active`, into a Voice assigner. It opens to show how it works (ADR-0017).
- **A progression module later.** A higher-level module with its own editor can hold chords with lengths, draw each as wide as it plays, show roman numerals in the patch key, and step by clock, select, or phase. TH-HARM-02 (roman numerals) and TH-HARM-12 (progression walker) are its theory. It earns its place from its own spec, after the primitives exist.

### Labels

- **Chord's face:** the resolved name, written in our one vocabulary: "D minor 7, first inversion, drop 2". In a 12-note tuning the root is a note name. In other tunings the root is the nearest 12-note name with its cents ("D +14¢"), or the class number when no name is near; TH-PITCH-09 covers names in other tunings later.
- **Scale chord's face:** the key and the step first, then the resolved chord: "C major, step 2: D minor". A roman numeral ("ii") can follow once TH-HARM-02 is built; it needs a key, so it belongs to Scale chord and to a progression module, never to Chord.
- **A key name** for the Scale and Tuning tile (finding 3) is the prerequisite for any of these, and is worth doing first.

## What breaks

Every item below changes in the pull request that replaces the module, during the early alpha (AGENTS.md, Project stage).

- **The module:** `crates/loom-modules/src/note/chord.rs` and its tests; `crates/loom-modules/tests/chord.rs`; `tests/no_alloc/modules.rs`; `tests/normals/lists/note.rs`; `tests/reference/note_set.rs` and its `note_chord` reference render; `src/tests/lists/note.rs` and `src/tests/panels.rs`.
- **The lane:** the `Chords` pattern lane in `crates/loom-core/src/data/pattern/chord.rs` and its tests, its grid descriptor (`descriptor/panel/grid.rs`), and its file form in `crates/loom-patch/src/data/inline/` and `fit.rs`. If no other module uses the lane, it goes. A later progression module brings back what it needs from its own spec.
- **The app:** `crates/loom-app/src/chord_lists.rs` (992 lines) and its picker tests (1,129 lines), `chord_words.rs`, the chord cells in `data_widgets.rs` and `canvas/access.rs`, the gallery files `chord-cells.txt` and `chord-cells-empty.txt`, `module_view/sources.rs`, and the tests that name Chord in `builtin`, `module_sheet`, `targets`, `subscriptions`, `control`, `a11y/tests/grid*.rs`, and `snapshot`.
- **Patches and library:** `examples/patches/chord-sequencer.ron`, `examples/dev/all-modules.ron`, and `crates/loom-app/library/Chord sequencer.ron` (rebuilt as an abstraction), with the test that keeps the two equal.
- **Docs:** the Chord and Chord sequencer sections of `p2-modules.md`; the chord lane in `module-data.md`; the chord row of a step grid and the select list notes in `panel-widgets.md`; the Chords section, rule 12's mention, and "A chord sequencer into the same synth" in `polyphony.md`; `sub-patches.md`; `docs/modules/loom.note.chord.md` and the README; the explainer `docs/learn/chords-and-voicings.md`; MT-NOTE-02 and MT-SEQ-07 in the module catalogue; TH-CHORD entries in the theory catalogue; UC10.
- **Not broken:** Strum and Arpeggiator only mention Chord in their help text. `loom-theory`'s chord code (`crates/loom-theory/src/chord.rs`: shapes, inversion, spread, the pitch-range fold, the merge) stays and gains drop voicings.

## Migration order

1. **Decide.** Brylie settles the five points above. An ADR records "Chord makes one chord; sequencing and the key live elsewhere", building on ADR-0017 and ADR-0081.
2. **Key name on Scale and Tuning** (finding 3). Independent and useful now.
3. **Spec:** rewrite Chord, add Scale chord if option A is chosen, add the "strike on change" job to the catalogue if point 4 goes that way, and rewrite MT-SEQ-07 as an abstraction. Update UC10.
4. **Theory:** drop voicings in `loom-theory`, with tests against the source.
5. **Build Chord** in one pull request that removes the old module, its lane, its picker, and its words, and rebuilds the example patch, the library item, and the reference render. The module may take a new ID (`loom.pitch.chord`), since it no longer plays notes; in the alpha that needs no alias.
6. **Scale chord**, then the per-voice strike, each in its own pull request.
7. **Later:** a progression module with lengths and roman numerals, from its own spec.

## What works well

Keep these in whatever replaces the module:

- `loom-theory` resolves a chord in one tested place, for any tuning (ADR-0067).
- Rule 23's idea, that a shared note keeps ringing, is worth keeping as a goal. The proposal keeps it through pitch-sorted voices and a held gate.
- The picker's single vocabulary: one table of words for lists, hover text, and the screen reader, with spoken forms for signs and suspensions.
- The library item's progression, which is voice-led by inversion and teaches the common-tone rule.

## Sources

- E. Aldwell, C. Schachter, A. Cadwallader, *Harmony and Voice Leading*, 5th edition, Cengage, 2019. Triad and seventh qualities, inversion, diatonic chords on each scale step, common tones. Already cited by the Chord spec.
- S. Kostka, D. Payne, B. Almén, *Tonal Harmony*, 8th edition, McGraw-Hill, 2018, chapters 3 and 4: chord symbols, roman numerals, diatonic triads and sevenths.
- M. Levine, *The Jazz Theory Book*, Sher Music, 1995: drop 2 and drop 3 voicings. Not opened in this review; confirm the chapter before a spec cites it.
- [WAI-ARIA Authoring Practices, select-only combobox](https://www.w3.org/WAI/ARIA/apg/patterns/combobox/), for the select lists the new tile uses.
