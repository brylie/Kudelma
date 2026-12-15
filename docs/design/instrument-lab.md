# Instrument Lab Specification

A developer tool to play, see, and measure a sound algorithm on its own, without the LoomDSP app.

- **Kind:** living specification.
- **Status:** Draft
- **Use case and requirements:** Developer tooling. It supports FR-SDK-02 and FR-SDK-06.
- **Evidence:** [Physical modelling of acoustic instruments](../research/2026-12-15-physical-modelling.md). A [prototype](../research/2026-12-15-physical-modelling-lab/README.md) shows that the live page works.
- **Related:** [DSP algorithms](dsp-algorithms.md), [module test harness](module-test-harness.md) (tests a finished module), [audio QA](audio-qa.md) (measures what the app plays).

## Goal

"I want to work on just the output of the algorithms. Let me set one in motion, and see and hear it at the same time, without starting the whole app."

Getting an instrument to sound right takes many small changes. Each should take seconds to hear, and a change that breaks the tuning should show at once.

## Behaviour

The lab has two parts that run the same algorithm code.

### The live page

One command builds the page and opens it in a browser. When the source changes, it builds again, and the page loads the new sound.

| Part | What it does |
|---|---|
| Instrument | A select list of the algorithms in the lab. |
| Controls | A slider for each control, with its name, value, and unit. |
| Play | Note buttons, the computer keyboard, and a MIDI keyboard. A note can be held. |
| LFO | Moves one control, with a rate and a depth. |
| Spectrogram | Scrolls as the sound plays, with a logarithmic frequency axis. |
| Harmonics | The level of each harmonic now. |
| Envelopes | The level of the whole sound and of each harmonic over time, so a harmonic that dies sooner than the rest can be seen. |
| Compare | Opens a recording from the computer, plays it at the same loudness, and shows it in the same views, beside the algorithm. |
| Settings | Saves and loads the controls as a small text file. |

### The command

The command renders named scenes to WAV files and prints a report. A scene is an algorithm, its settings, and its notes.

| Measurement | Why |
|---|---|
| Pitch error over the range | A model can sound fine at one note and be out of tune at others. |
| Onset time | An attack that speaks too late feels wrong to play. |
| Level, and whether it reached a limit | A model can build up when its controls move. |
| Random controls | The output stays finite and bounded. |
| Harmonic envelopes | The numbers behind the page's view, for a scene or a recording. |
| Cost of 1, 4, 16, and 64 copies, and memory for each | An ensemble runs many at once. |

It compares a run with a saved one, and says what changed.

## Rules

1. **The lab runs the real algorithm crates,** never a copy. *Why:* a sound tuned in the lab must be the sound in the app.
2. **It starts no app, graph, or engine.** *Why:* that is the point of it. How an algorithm behaves as a module is the module test harness's job.
3. **The measurements live in `loom-analysis`,** and the lab calls them. *Why:* tests, the command, and the page then agree, and other work can use them.
4. **The lab is its own crate, and no shipped crate depends on it.** *Why:* tooling must not reach users or the engine.
5. **Quiet to start.** The page opens silent, at a low volume, with a limiter before the speakers. *Why:* an algorithm under work can jump to full level.
6. **A recording stays on the developer's computer.** The page uploads nothing. Audio goes into the repository only if its licence allows that, with its credit beside it. *Why:* respect for the people who made it.
7. **A recording is for measuring.** Use our own recordings, or ones whose terms allow the use. A setting drawn from one names the recording and its licence. No recorded audio goes into an instrument. *Why:* the instruments are calculated, and where their numbers come from must be clear.
8. **Every view can be reached from the keyboard, and its numbers read as text.** *Why:* the [accessibility rules](canvas-accessibility.md) hold for tools too, and agents read numbers better than pictures.

## Acceptance criteria

- [ ] Given a change to an algorithm, when the source is saved, then the page plays the new sound with no manual step.
- [ ] Given a scene, when the page and the command play it at one sample rate, then their output agrees within a stated tolerance.
- [ ] Given a test tone of known pitch, harmonics, and decay, when it is measured, then each measurement is within its stated tolerance.
- [ ] Given a recording and an algorithm, when both are open, then their spectrograms and harmonic envelopes show on the same scales.
- [ ] Given random controls for 20 s, when the command runs, then it reports any value that is not finite and any sample at the limit.
- [ ] Given 64 copies, when the command runs, then it reports their share of real time and their memory.
- [ ] Given a keyboard alone, when a person uses the page, then they can play a note, change each control, and read each measurement.

## Out of scope

- Plotting modules, patches, or cables.
- Fitting settings to a recording automatically. It may come later, on the same measurements.
- A public page for players. The prototype suggests one could follow.

## Open points

1. **How large is "seconds"?** Leaning: under 5 seconds from saving to hearing.
2. **One crate or two?** Leaning: one, `loom-lab`, with the command and the page.
3. **MIDI in the page.** Not every browser offers it. Leaning: use it where it exists, with the computer keyboard everywhere.
