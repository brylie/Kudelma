# Lens Card: Generative, Voice by Voice

- **Kind:** Research snapshot (lens card). Non-normative.
- **Date:** 2026-12-12, on `main` after #1136 merged.
- **Derived from:** [Practitioner snapshot: generative ambient patching](2026-12-12-practitioner-omri-cohen.md). Every line below points to a numbered item or section there. A line with no pointer does not belong on this card.
- **Persona and use cases:** Ilmari; UC8, UC12. Live questions also use Ilmari and UC3.

A lens is a way of looking, not a person. Reviewers use this card to ask whether LoomDSP lets someone with this practice make what they make, quickly and live, and teach it. Reviewers never speak as the practitioner or guess what they would say. The card uses LoomDSP's own words for modules; the snapshot holds the names.

## The practice in one paragraph

Generative, self-evolving patches in a software modular, taught step by step on video.

A slow, self-playing ambient piece, built in one sitting from scratch. The first sound arrives within a minute. One voice is added at a time, and each voice is a musical role: chords, arpeggio, bass, random notes, drone, noise texture. One harmony source feeds most voices, a quantiser keeps them in key, and counting, comparing, and the sound itself change the music over time instead of a written form. Reverb is part of every voice. The piece is heard the whole time it is built, then faded and left to play. The finished patch is shared so a learner can open it and take it apart. ([What they make](2026-12-12-practitioner-omri-cohen.md#what-they-make), [How a patch grows](2026-12-12-practitioner-omri-cohen.md#how-a-patch-grows-over-a-session))

## Questions for the patch challenges

Answer each with yes, no, or "yes, but" and the evidence: the patch line, the step count, or the render.

| # | Question | Snapshot |
|---|---|---|
| Q1 | From an empty patch, how many steps until a voice plays notes in key? Is it under a minute of work? | Grows: first sound fast; Technique 4 |
| Q2 | Can one chord source feed several voices, each taking a different job (held chord, arpeggio, bass note, single random note) without a second sequencer? | Technique 3 |
| Q3 | Does adding a quantiser after notes already play keep every later voice in key with one cable each, or does each voice need its own setup? | Technique 4 |
| Q4 | Can a counter and a comparison change the chord, or bring a voice in, after N bars? How many modules does it take? | Technique 5 |
| Q5 | Can one voice's loudness or slope become control for another voice, with no random source? Does an unpatched input do something sensible meanwhile? | Technique 6 |
| Q6 | Can one shift register feed three voices, each a step behind, so they differ but belong together? | Technique 7 |
| Q7 | Can a drone run under everything from the first minute, and can voices join it later without a click? | Technique 8; Grows: heard all the time |
| Q8 | Is noise usable as its own voice, shaped and placed in the stereo field, not only as a modulation source? | Technique 9 |
| Q9 | Can short bursts or ratchets sit over a slow clock without a second clock? | Technique 10 |
| Q10 | Can five voices share one reverb with a send level each? Is the reverb long and smooth enough for this music? The second part is a listening judgement: the reviewer says so and Brylie confirms it. | Technique 1 |
| Q11 | Can the whole piece fade out from one control? Left alone, does it keep playing for an hour without drifting into silence or a stuck state? Check: render 60 minutes with `loom render`, then `loom analyze` with `--max-peak 0.8913 --max-dc 0.001` and no clipping. Silence means a stretch of 10 s or more below -60 dBFS. Stuck means the same set of quantised pitches for more than 32 bars. Where the command-line tool cannot measure one of these, log the missing check as a finding. | Technique 11; UC8, UC12 |
| Q12 | Can a fixed set of chosen controls from several modules sit on one panel or one controller page? | Technique 12 |
| Q13 | Can control be patched before the voice that uses it, and does the canvas show what it will drive? | Grows: control before voices |

## Questions for the live run

Drive the build through the control channel and add one voice at a time, as the practice does. These come from the persona, not from the snapshot, because the snapshot has no evidence on live performance.

| # | Question | Source |
|---|---|---|
| L1 | Does each added voice, cable, or module change join without a click or dropout while the piece plays? | Ilmari, UC3; Grows: heard all the time |
| L2 | How many steps does each voice take to add, and which step costs the most? | Grows: one voice at a time |
| L3 | With five voices, can a listener find on the canvas which module makes which part? Do voices read as groups? | Grows: chapters named by role |

## Questions for the teaching check

| # | Question | Snapshot |
|---|---|---|
| T1 | Do the help pages for quantise, chord, shift register, counter, compare, and envelope follower each say what the module is *for* musically, not only what it computes? | Teach: glossary of building blocks |
| T2 | Is there an explainer that teaches one goal at several levels (for example, chord changes from a fixed sequence, then from a shift register)? | Teach: levels |
| T3 | Can a learner open a shared generative example patch and tell its voices apart from labels and layout alone? | Teach: the patch is shared |
| T4 | Does a beginner reach a playing, in-key patch in the help or an example within a few minutes? | Teach: less, so it can be digested; Grows: first sound fast |

## Challenge patches

Two or three patches, each built from techniques on this card, never from one video's build. Each logs where it got stuck: a missing module, a default that fights the idiom, an awkward way to combine modules, an unpatched input that does not do what was expected, or a polyphony surprise.

1. **A slowly drifting generative bed.** A drone, one chord source feeding three voices in different roles, a quantiser, a shared reverb, and a counter that changes the chord. Answers Q1 to Q4, Q7, Q10, Q11.
2. **A patch that listens to itself.** A shift register spreads one changing value across voices, and an envelope follower on one voice drives another. Answers Q5, Q6, Q8, Q13.
3. **Ornaments over a slow floor.** Bursts and ratchets over a slow clock, with a fixed control page for live use. Answers Q9, Q12. Optional for the pilot.

## Not on this card

- What the learner is left to discover. The snapshot has no evidence.
- Course outlines and module roles marked † in the snapshot.
- Any third-party module, product, or patch name.
- The practitioner's name, or "in the style of". Challenge patches and their docs describe the technique, for example "a slowly drifting generative bed".
