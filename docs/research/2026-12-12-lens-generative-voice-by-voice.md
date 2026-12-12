# Lens Card: Generative, Voice by Voice

- **Kind:** Research snapshot (lens card). Non-normative.
- **Date:** 2026-12-12, on `main` after #1136 merged.
- **Derived from:** [Practitioner snapshot: generative ambient patching](2026-12-12-practitioner-omri-cohen.md). Every line below points to a numbered item or section there. A line with no pointer does not belong on this card.
- **Persona and use cases:** Ilmari; UC8, UC12. Live questions also use Ilmari and UC3.

A lens is a way of looking, not a person. Reviewers use this card to ask whether LoomDSP lets someone with this practice make what they make, quickly and live, and teach it. Reviewers never speak as the practitioner or guess what they would say. The card uses LoomDSP's own words for modules; the snapshot holds the names.

## The practice in one paragraph

Generative, self-evolving patches in a software modular, taught step by step on video.

A slow, self-playing ambient piece, built in one sitting from scratch, on a prepared start: a mixer with a send reverb and cables coloured by signal kind. A clock that changes its own rate each cycle is the heartbeat. One voice is added at a time, and each voice is a musical role: chords, arpeggio, bass, random notes, drone, noise texture. One harmony source feeds most voices, a quantiser keeps them in key, and counting, comparing, chance, and the sound itself change the music over time instead of a written form. Some random choices change every note; others change only when the piece starts, so each run differs. Reverb is part of every voice. The piece is heard the whole time it is built, then faded and left to play. The finished patch is shared so a learner can open it, and the lesson ends with homework. ([What they make](2026-12-12-practitioner-omri-cohen.md#what-they-make), [How a patch grows](2026-12-12-practitioner-omri-cohen.md#how-a-patch-grows-over-a-session))

## Questions for the patch challenges

Answer each with yes, no, or "yes, but" and the evidence: the patch line, the step count, or the render.

| # | Question | Snapshot |
|---|---|---|
| Q1 | From a prepared start (mixer, send reverb), how many steps until a voice plays random notes in key in a narrow range? | Grows: a prepared start; Technique 1 |
| Q2 | Can one chord source feed several voices, each taking a different job (held chord, arpeggio, bass on the lowest note an octave or two down, single random notes) without a second sequencer? | Techniques 2, 3 |
| Q3 | Does adding a quantiser after notes already play keep every later voice in key with one cable each, or does each voice need its own setup? Can the chord source and the quantiser share one scale? | Techniques 1, 2 |
| Q4 | Can a counter fade one voice out and the next in after N events, and reset itself for the next run? How many modules does it take? | Technique 9 |
| Q5 | Can a recording's or a voice's loudness, and its rising and falling, become control and gates for other voices, with no random source? Does an unpatched input do something sensible meanwhile? | Techniques 13, 14 |
| Q6 | Can one shift register feed three voices or chord notes, each a step behind, so they differ but belong together? | Technique 4 |
| Q7 | Can a drone run under everything from the first minute, and can voices join it later without a click? | Technique 21; Grows: heard all the time |
| Q8 | Is noise usable as its own voice, shaped by moving filter bands and placed in the stereo field, not only as a modulation source? | Technique 22 |
| Q9 | Can a burst of notes with random count, rate, and pitch sit over the slow parts without a second clock? | Technique 24 |
| Q10 | Can five voices share one reverb with a send level each, and can a wet-only copy of a voice sit on its own channel? Is the reverb long and smooth enough for this music? The second part is a listening judgement: the reviewer says so and Brylie confirms it. | Techniques 16, 17 |
| Q11 | Can the whole piece fade out from one control? Left alone, does it keep playing for an hour without drifting into silence or a stuck state? Check: render 60 minutes with `loom render`, then `loom analyze` with `--max-peak 0.8913 --max-dc 0.001` and no clipping. Silence means a stretch of 10 s or more below -60 dBFS. Stuck means the same set of quantised pitches for more than 32 bars. Where the command-line tool cannot measure one of these, log the missing check as a finding. | Technique 25; UC8, UC12 |
| Q12 | Can a fixed set of chosen controls from several modules sit on one panel or one controller page? | Technique 26 |
| Q13 | Can a looping envelope or slow oscillator change its own timing each cycle through a sample and hold, as the patch's clock? Does the feedback loop work without extra modules? | Technique 7 |
| Q14 | Can some random choices change every note while others change only per run? Can a player get a new variation per run by changing one seed, in one place, quickly and live, with the seed saved in the patch so a render reproduces it? This stays inside hard rule 3 (determinism): the question is about seed handling, never about unseeded randomness. | Technique 8; AGENTS.md hard rule 3 |
| Q15 | Can a chance gate rest a whole voice for long stretches (latched), and can chance decide whether a chord changes? | Techniques 5, 10 |
| Q16 | Can a change wait for a moment it cannot be heard, for example a chord change only while a filter is closed? | Technique 6 |
| Q17 | Does a shared patch start playing when it opens, with no manual trigger? | Technique 12 |

## Questions for the live run

Drive the build through the control channel and add one voice at a time, as the practice does. These come from the persona, not from the snapshot, because the snapshot has no evidence on live performance.

| # | Question | Source |
|---|---|---|
| L1 | Does each added voice, cable, or module change join without a click or dropout while the piece plays? | Ilmari, UC3; Grows: heard all the time |
| L2 | How many steps does each voice take to add, and which step costs the most? | Grows: one voice at a time |
| L3 | With five voices, can a listener find on the canvas which module makes which part? Do voices read as groups, and can mixer channels be named? | Grows: one voice at a time |

## Questions for the teaching check

| # | Question | Snapshot |
|---|---|---|
| T1 | Do the help pages for quantise, chord, shift register, counter, compare, and envelope follower each say what the module is *for* musically, not only what it computes? | Teach: glossary of building blocks |
| T2 | Is there an explainer that teaches one goal at several levels (for example, chord changes from a fixed sequence, then from a shift register)? | Teach: levels |
| T3 | Can a learner open a shared generative example patch and tell its voices apart from labels and layout alone? | Teach: the patch is shared |
| T4 | Does a beginner reach a playing, in-key patch in the help or an example within a few minutes? | Teach: less, so it can be digested; Grows: the first voice first |
| T5 | Do cable colours tell audio, modulation, pitch, and gates apart, so a teacher need not set colours by hand? | Teach: colour means signal kind |
| T6 | When a learner meets a surprise (a VCA opening halfway on a bipolar signal, an input already wired inside a module), does the app or its help explain it where it happens? Can a scope show a new source before it is used? | Teach: explain the surprise; see the signal first |
| T7 | Do our example patches and explainers end with tasks for the learner, as homework? | Teach: homework |

## Challenge patches

Two or three patches, each built from techniques on this card, never from one video's build. Each logs where it got stuck: a missing module, a default that fights the idiom, an awkward way to combine modules, an unpatched input that does not do what was expected, or a polyphony surprise.

1. **A slowly drifting generative bed.** A drone, one chord source feeding three voices in different roles, a quantiser, a shared reverb, and a counter that changes the chord. Answers Q1 to Q4, Q7, Q10, Q11, Q15, Q17.
2. **A patch that listens to itself.** A shift register spreads one changing value across voices, and an envelope follower and rise and fall gates on one sound drive the others. Answers Q5, Q6, Q8, Q13, Q14, Q16.
3. **Ornaments over a slow floor.** Bursts and ratchets over a slow clock, with a fixed control page for live use. Answers Q9, Q12. Optional for the pilot.

## Not on this card

- The course outline marked † in the snapshot.
- Any third-party module, product, or patch name.
- The practitioner's name, or "in the style of". Challenge patches and their docs describe the technique, for example "a slowly drifting generative bed".
