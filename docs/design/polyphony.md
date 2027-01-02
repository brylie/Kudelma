# Polyphony and Voice Allocation Specification

How a cable carries one value per voice, how notes are given to voices, which modules make, merge, and spread voices, and what a module author has to do to become polyphonic (nothing, in most cases).

- **Kind:** living specification.
- **Status:** Agreed. Settled with the maintainer on 2026-11-06. The bundle rules, allocation, and the four voice modules are M2. The three sources followed [end to end](#three-sources-end-to-end) are the test of the model; the chord sequencer and the note cycle themselves are M3. The shared allocator and bundle engine are implemented. Note input, Voice merge, Voice split, Voice spread, and Voice assigner are implemented. Refined on 2026-11-14 and 2026-11-15 for [#675](https://github.com/brylie/LoomDSP/issues/675) and [#677](https://github.com/brylie/LoomDSP/issues/677): Voice split, Voice spread, and the shipped 8-voice example with its benchmark. Agreed with the maintainer on 2026-11-16 for [#676](https://github.com/brylie/LoomDSP/issues/676), [#793](https://github.com/brylie/LoomDSP/issues/793), [#794](https://github.com/brylie/LoomDSP/issues/794), and [#787](https://github.com/brylie/LoomDSP/issues/787): how Voice assigner identifies and follows a note, Voice merge's `gate` output and its non-finite ranking, and the second reference patch.
- **Decision behind it:** [ADR-0124](../adr/0124-the-engine-gives-notes-their-voices.md) (the player sets no voice count). [ADR-0038](../adr/0038-notes-travel-as-per-voice-signals.md) (per-voice signals, bundle as inferred width), refining [ADR-0020](../adr/0020-inferred-channel-count.md) (inferred channel count) and [ADR-0007](../adr/0007-polymorphic-signal-model.md) (every cable is `f32`). [ADR-0022](../adr/0022-copies-take-state-from-the-running-instance.md) for the state of a new copy. [ADR-0030](../adr/0030-panels-hide-controls-a-mode-does-not-use.md) for the allocator's panel. [ADR-0045](../adr/0045-a-seeded-value-of-a-voice-is-the-same-on-both-sides.md) for Voice spread's random offsets on a stereo voice.
- **Use case and requirements:** UC10 (sequence chords and note clips), UC2 (live play). FR-SIG-08, FR-VOICE-01 to FR-VOICE-05, FR-MIDI-03 (MPE), FR-LIB-13, FR-LIB-20, NFR-RT-01, NFR-PERF-01, NFR-PERF-03.
- **Builds on:** [Stereo cables](stereo.md) (widths, copies, downmix), [Changing a running patch](live-patching.md) (schedule swaps), [Sub-patches](sub-patches.md) (stack mode is not voices), [Module data](module-data.md) (stored notes and chords), [Scale and tuning](scale-and-tuning.md) (chords as scale steps), [Arrangement](arrangement.md) (the note cycle).
- **Background:** [Voices and polyphony](../learn/voices-and-polyphony.md): what a voice is, why stealing exists, why a bundle is inferred, and why a gate carries the timing. [Notes and chords in a patch](../learn/notes-and-chords.md): why ends come before starts, and why a chord is a symbol.
- **Prior art:** per-voice signals are how a modular grid such as Bitwig's Grid carries polyphony. Hardware polysynths settled oldest-note and quietest-note stealing decades ago. Named only to explain the ideas; the rules and modules below are our own.
- **Issues:** [#665](https://github.com/brylie/LoomDSP/issues/665) (this spec), [#666](https://github.com/brylie/LoomDSP/issues/666) (the note model), [#675](https://github.com/brylie/LoomDSP/issues/675) (Voice merge, split, and spread), [#677](https://github.com/brylie/LoomDSP/issues/677) (the 8-voice example and its benchmark), [#676](https://github.com/brylie/LoomDSP/issues/676) (Voice assigner), [#793](https://github.com/brylie/LoomDSP/issues/793) and [#794](https://github.com/brylie/LoomDSP/issues/794) (Voice merge's `gate` output and non-finite values), [#787](https://github.com/brylie/LoomDSP/issues/787) (the large reference patch). Users: [#510](https://github.com/brylie/LoomDSP/issues/510) (MIDI out), [#307](https://github.com/brylie/LoomDSP/issues/307) (multi-lane sequencer), [#50](https://github.com/brylie/LoomDSP/issues/50) (stored notes).
- **Code:** `crates/kudelma-dsp/src/voice.rs` (allocator); `crates/kudelma-core/src/width.rs` and `compile.rs` (bundles and copies), `width/adding.rs` (mixers that add voices). `crates/kudelma-modules/src/test_modules.rs` supplies the bundle test source. `crates/kudelma-modules/src/midi.rs` (Note input), `voice.rs` (Voice merge, Voice split, Voice spread, and Voice assigner), and `crates/kudelma-core/src/mpe.rs` (per-input MPE configuration). Voice split's tests are in `crates/kudelma-modules/tests/voice_split.rs`, its reference render in `tests/reference/`, and its engine tests (a modulated `first`, a stereo bundle) in `tests/polyphony/voice_modules.rs`. Voice spread's Even offsets come from `kudelma_dsp::blend::spread_offset`, which the stack's spread already uses. Its tests are in `crates/kudelma-modules/tests/voice_spread.rs`, its reference render in `tests/reference/`, and its engine test for ADR-0045 in `tests/polyphony.rs`. The shipped example is `patch-library/patches/polysynth.ron`. Its reference render is tested in `crates/kudelma-modules/tests/patches.rs`, its compile report and headroom in `tests/polyphony/examples.rs`, what the app and a screen reader show of it in `crates/kudelma-app/src/polysynth_tests.rs`, that `kudelma check` accepts it in `crates/kudelma-cli/tests/check.rs`, and its share of real time is printed by `crates/kudelma-modules/benches/engine.rs` ([the record](../benchmarks/2026-11-15-polysynth.md)). Voice assigner is `ASSIGN` in `crates/kudelma-modules/src/voice.rs`, sharing its `mode` parameter with Note input. Its tests are in `crates/kudelma-modules/tests/voice_assign.rs`, its reference render in `tests/reference/`, and its 8-voice allocation check in `tests/no_alloc.rs`. The rule that hides `unison` in the one-voice modes is `ModuleDescriptor::is_shown` in `crates/kudelma-core/src/descriptor.rs`, tested in `descriptor/tests.rs`. What the app and a screen reader show of it is tested in `crates/kudelma-app/src/polysynth_tests.rs`. It is in the all-modules patch, built from the registry, and listed in the widget lists in `crates/kudelma-modules/src/tests/lists/`. Voice merge's `gate` output and non-finite ranking are tested in `crates/kudelma-modules/tests/voice_merge.rs`. The large reference patch is `patch-library/patches/polysynth-large.ron`: its reference render in `tests/patches.rs`, its compile report and headroom in `tests/polyphony/examples.rs`, `kudelma check` in `crates/kudelma-cli/tests/check.rs`, the app in `crates/kudelma-app/src/polysynth_tests.rs`, and its benchmark line in `benches/engine.rs`. `scripts/gen-polysynth-large.py` writes it.

## Goal

> I cable Note input to an oscillator, a filter, an envelope, and a Voice merge into Audio Out. That is a polysynth: I did not change one module. I hold a chord and play over it, and I never say how many voices there are. Later I replace the keyboard with a chord sequencer, and the notes two chords share keep ringing on their voice. I patch one LFO into the filter, and every voice follows it.

## Terms

| Term | Meaning |
|---|---|
| **Voice** | One note's worth of signal: a pitch, a gate, a velocity, and expression, and everything a patch makes from them. |
| **Bundle** | A cable that carries one value per voice. Its **voice count** is from 1 to 16. A cable with one voice is an ordinary cable. |
| **Width** | A cable's voice count together with its stereo side count ([stereo](stereo.md)). A cable can be 8 voices of stereo: 16 channels. |
| **Copy** | One instance of a module, running one voice (and, inside that, one stereo side). Voices are numbered from 1; voice 1 is the module's original instance. The code may index from 0. |
| **Source** | A module that makes a bundle from notes: Note input, Voice assigner, and in M3 the note cycle, the chord sequencer, and the note effects. |
| **Allocator** | The rule that gives an incoming note a voice. One algorithm in `kudelma-dsp`, used by every source. |

## Behaviour

What the player sees.

| The player does | What happens |
|---|---|
| Cables Note input to an instrument | A chord sounds as a chord. Every cable from Note input, and every module after it up to a Voice merge or Audio Out, is polyphonic. Hover text on a port says `Polyphonic`. The canvas draws such a cable thicker ([FR-CANVAS-12](../product/requirements.md)). No number of voices shows anywhere. |
| Plays a ninth note while eight still sound | The oldest note's voice is taken: its gate drops for one sample and rises again with the new pitch, so its envelope restarts. |
| Patches an LFO (mono) into the filter cutoff of a polyphonic chain | Every voice gets the same LFO. Nothing to set. |
| Patches Voice spread after the bundle into the oscillator's detune | Each voice gets its own offset from the one knob. |
| Cables a polyphonic chain straight into Audio Out | The voices are summed. A Voice merge gives other choices: average, last, lowest, highest. |
| Patches the pitch bundle into a Voice merge set to Lowest, and the gate bundle into its `gate` | One pitch from a chord: the lowest held key. When that key is released, the next lowest held key takes over. When every key is up, the pitch stays on the last note, so a release after it does not jump. Voice merge's `gate` output goes to the bass envelope: it is high while the chosen key is held, stays high when the next lowest key takes over, and falls when every key is up. So the bass plays legato, as Note input does in Legato. With **Retrigger** on, the gate drops for one sample when the next key takes over, so the bass envelope starts again. |
| Patches a mono sequencer's pitch and gate into a Voice assigner | Each new step takes its own voice, so the release tails of earlier steps keep ringing under the new one. |
| Sets **Unison** to 2 on a Voice assigner and patches Voice spread after it to detune | Each key takes two voices, detuned from each other. |
| Sets **Mode** from Poly to Legato while a chord sounds | The note on voice 1 keeps sounding. The others stop at the swap. |
| Sets **Mode** to Legato or Retrigger | One note plays at a time, and the last key that is held wins. |
| Opens the inspector on a polyphonic module | The module has one set of controls, as a stereo module does. Displays and lights show voice 1. |
| Looks at a Voice merge | A cell for each note that is held, and a bar under a cell says that Out carries it ([module faces](module-faces.md#the-voice-cells)). A voice with no note is nothing, so nothing shows for it. |

## Rules

### Bundles

1. **A cable carries 1 to 16 voices, each mono or stereo.** *Why 16:* the allocator is a fixed table, and sixteen voices is more than the M2 exit criterion and the reference patch need. The sub-patch stack has the same limit, for the same reason. A wider need is a later change to one number.

2. **A cable's width is the width of the output it comes from.** It is computed when the graph compiles and never stored in a patch ([stereo](stereo.md), rule 2). *Why:* a stored width goes stale. What a patch stores is the source's Mode, which sets its room (rule 12).

3. **Ports gain two more channel behaviours.** The `channels` field of a `PortSpec` ([stereo](stereo.md), rule 3) takes `Channels::Voices` on either side, and `Channels::FixedVoices(n)` on an output. The three stereo values keep their stereo meaning, and for voices they all behave alike:

   | Value | On an input | On an output |
   |---|---|---|
   | `Channels::PerChannel`, `Channels::Downmix`, `Channels::Stereo` | A bundle arriving here makes the module run once per voice. Inside each voice the stereo meaning is unchanged: `PerChannel` copies per side, `Downmix` reads one value from the two sides, `Stereo` reads both sides of its voice. | As many voices as the module runs; sides as the stereo rules say. |
   | `Channels::Voices` | The module reads every voice of the bundle itself, and is not copied per voice. | The output has as many voices as the module has room for (rule 12). The module is a source and is never copied. A module may have both: it then runs as one instance (Voice assigner). |
   | `Channels::FixedVoices(n)` | Not allowed: the registry refuses it. | Always `n` voices, 1 to 16, whatever reaches the module's inputs. The module runs as one and is never copied, as with `Voices`, but it is not a source (rule 12). |

   *Why a width of its own:* a module that makes a set of pitches, such as Chord, knows the most voices it can fill. A width found from a setting such as its shape would make that setting change the graph, so it could not be modulated, and a triad and a seventh chord could not share a cable. *Why voices do not follow the stereo split:* the stereo rules make control inputs `Downmix` so a stereo patch does not pay twice for a control signal that is the same on both sides ([stereo](stereo.md), rule 4). A voice's pitch and gate are the opposite case: they differ per voice by definition, and an envelope that read the maximum of eight gates could not play eight notes. The oscillators, Phase generator, Envelope, and Amplifier keep their `Downmix` control inputs and become polyphonic with no change. *Why one name for both sides of `Voices`:* it mirrors `Stereo`, which also means "reads both" on an input and "writes both" on an output.

4. **A module runs as one copy per voice when any input other than a `Voices` input receives a bundle.** Its voice count is the largest voice count among those inputs. A module with any `Voices` port never runs per voice, whatever its other inputs receive, and a `FixedVoices` output counts as a `Voices` port here. A bundle into one of its `Downmix` inputs is read from its first voice. Its inputs must all be `Voices` or `Downmix`; the registry refuses other input declarations. A mixer that adds voices runs as one (rule 31). Inside each voice, the stereo rules apply unchanged, so a voice can run as two copies. *Why the largest:* a 4-voice pitch and an 8-voice gate into one oscillator should give 8 oscillators, not 4; the narrower cable is padded (rule 6).

5. **Output widths.** A `Voices` output has the module's voice count. A `FixedVoices(n)` output has `n` voices, whatever the patch does. Any other output has as many voices as its module runs. For a bundle-aware module, a `PerChannel` output takes its stereo sides from the first declared `Voices` input, the signal input; later control inputs do not widen it. A `Stereo` output is stereo per voice. So a module with no inputs is one voice wide unless it declares a `Voices` output, and voices flow only from sources, as stereo flows only from stereo sources ([stereo](stereo.md), rule 7).

6. **A narrower cable into a wider module is padded with the port's default.** Copies past the cable's last voice read the input's default: zero for a gate, the default pitch for a pitch. Padded value inputs keep their declared default and still report that a cable exists. An input whose default is a normal of 1 (Amp `level`, Multiply `b`, Divide `b`) pads with 1, so a voice past the end of a narrower level bundle plays at unity, as the module does with no cable. When an input chooses an alternate source, its missing voice uses that source: OwnPhase runs its phase, and Dynamics keys from its own signal. These fallbacks use `uses_default`, while `is_connected` remains cable-only. *Why:* missing value inputs should not invent a playing signal; alternate-source inputs already define what replaces a missing source. Mono cables are the common case: a mono cable into a polyphonic module feeds every copy, as it feeds both stereo sides. That is the fan-out FR-VOICE-03 asks for, and it costs no module.

7. **Voices are never downmixed by the engine.** A module that wants one signal from a bundle has a `Voices` input, or sits after a Voice merge, which offers sum, average, last, lowest, and highest. There are three exceptions: Audio Out (rule 9), a mixer with a one-voice sound beside the bundle (rules 31 and 33), and a chain that no gate ends, which reads the newest note (rule 32). *Why:* the stereo downmix exists so that a mono module can sit on a stereo cable without a thought. There is no one right way to fold eight voices into one, and an averaged pitch is never what a player meant, so the choice stays with the player.

   A modulation assignment from a bundle follows the same rule and the stereo one ([stereo](stereo.md), rule 17, [modulation](modulation.md)): an assignment never makes its target run per voice. When the target already runs per voice, each copy reads its own voice of the source; when the target runs as one, it reads voice 1, or the newest note where rule 32 says so. *Why:* an assignment is not a cable, so it cannot decide a module's width, and this rule rules out a mean. A player who wants eight voices of modulation into one parameter patches a Voice merge first.

8. **Widths are found with the stereo work queue, to a fixed point.** Start with every module at one voice, queue every module with a `Voices` or `FixedVoices` output, and apply rules 4 and 5 outward until nothing changes. A module's voice count only grows, so each module is queued at most 16 times in theory and once in practice. *Why:* [stereo](stereo.md), rule 8, for the same reason: inside a feedback loop the widths depend on each other.

9. **Audio Out sums the voices** of a bundle on each side, before the output safety stage. Probes, scopes, meters, lights, displays, and modulation live values read voice 1, as they read stereo copy 0 ([stereo](stereo.md), rule 16). There are two exceptions. A face that shows every voice: in a module with a copy for each voice, it watches one display value from each ([telemetry](telemetry.md#voice-values), Agreed, Brylie 2026-12-18), and a module that sees every voice itself, such as Voice merge, reads them all out ([telemetry](telemetry.md#module-read-outs)). Audio Out's own meter reads the sum it plays ([the meter in a port row](module-faces.md#the-meter-in-a-port-row)), since a chord can pass 0 dB when no voice does. Hover text on a port names the width (`8 voices`, `8 voices, stereo`). *Why sum:* a chord played into the output should be a chord. The mean would make one note of eight 18 dB quiet. *Why voice 1:* the module has one panel, and voice 1 always exists.

10. **Unit delays and inserted delays take the width of the cable they break,** with state per voice and side, carried across swaps by key, voice, and side ([stereo](stereo.md), rule 9).

11. **A patch with no source and no `FixedVoices` output wider than one voice compiles to the same schedule as before this feature.** *Why:* [stereo](stereo.md), rule 24: most patches are mono, and the inference pass is the only cost they pay.

### Mixers that add voices

31. **A mixer adds the voices of an instrument that is mixed with a one-voice sound.** This is for the [Mixer](p1-modules.md#mixer-coremixmixer) and the [Stereo Mixer](p1-modules.md#stereo-mixer-coremixstereo), and for what rule 33 adds to them. When one of its cables carries one voice and another carries several, the mixer runs as one and not once per voice, and each input reads the sum of its voices, per side. So its output is one voice. *Why:* with one copy per voice, a mono cable feeds every copy (rule 6), and the copies are added together later. So a drum beside a four-voice harp would play four times, 12 dB too loud.

    - **The mixer keeps the voices apart when something after it needs them apart.** That is when its sound reaches, through any number of modules:
      - a module other than a mixer that also gets several voices from another cable,
      - a module with a `Voices` or `FixedVoices` port, such as Voice Merge, or
      - a parameter assignment with several voices on either end. One on the mixer itself counts too.

      *Why:* one noise shared by every note of a synth goes into a mixer beside the oscillators, and then through an amplifier with an envelope for each note. There each note needs its own mix, and rule 4 gives it. *Why other mixers do not count:* they only add, so nothing is lost when the voices are added earlier.
    - **Inputs that all carry several voices keep them apart,** also when one is narrower (rule 6), and so do inputs that all carry one. An input with no cable does not count.
    - **What comes after runs once, on the sum.** A distortion or a compressor after such a mixer hears the whole mix, as it does on a mixing desk, and not each note by itself.
    - **The player sets nothing.** The compiler reads it from the cables, as it reads every width (rule 2). Hover text on the mixer's output names its width.
    - **The sum is the voices added in voice order.** Finite voices hold at the largest finite value ([ADR-0037](../adr/0037-finite-inputs-hold-at-the-largest-finite-value.md)).
    - **A cable change that makes the mixer start or stop adding does not jump.** The voices already playing go on at the same level, and only the changed cable fades. When it starts adding, the old cable fades out from the sum of what every copy read. A new copy of a mixer fades its inputs from nothing and not from copy 0. *Why:* its copies are added together, so a sound that faded out in each of them would play once for each. The same holds for an Add or a Crossfade that stops adding because a control cable takes the place of a sound (rule 33).
    - **How it is found.** Both modules have the `Mixer` role in their descriptors. The widths are worked out with every mixer running per voice. Each mixer that has both kinds of cable, and whose voices nothing after it needs, then runs as one, and the widths are worked out again, until no mixer changes. A mixer that adds only makes the cables after it narrower, so the order does not matter and the work ends. A loop through a mixer follows the mixer.

33. **Add and Crossfade are mixers while every cable in them carries a sound.** Then rule 31 holds for them as it does for the Mixer. With one cable that carries a pitch, a gate, or a control signal, they run per voice (rule 4). The Sum that a layered sub-patch gets ([sub-patches](sub-patches.md#modes)) does the same. *Why the cable decides:* a drum added to a harp plays once, and an LFO added to the pitches of eight notes reaches all eight.

    - **A cable carries a sound when the output it comes from is an audio output.** An Add, a Crossfade, or a Sum takes any signal, so its own output carries a sound when all its cables do. That holds round a loop of them too.
    - **Any other module's output counts as its port says.** So a sound that comes through Depth and Offset counts as a control signal.
    - These modules have the role `Blend` in their descriptors.

### Notes that nothing ends

32. **Notes that nothing ends play as one.** A source's pitch or velocity never says that a note is over: only its gate does. Where a source's note values reach a module, and no gate of a source reaches that module or anything after it, the module runs as one and reads the newest note. *Why:* with one copy per voice, a keyboard's pitch in an Oscillator, and that in Audio Out, would hum once for every voice, and never stop.

    - **Note values** are the `Voices` outputs of a module that gives notes their voices, other than its gate: pitch, velocity, pressure, and timbre. Such a module has the role `Notes`.
    - **A gate reaches a module** by a cable or an assignment, directly or through other modules, such as an Envelope. Another module that gives notes their voices ends the path, since its own gate ends its own notes.
    - **The newest note** is the one that started last of those still held, and with none held, the one let go last. So the pitch is what one voice plays, and it goes back to a key that is still held.
    - **The voices stay apart** when a module with a `Voices` or `FixedVoices` port comes after, such as Voice Merge, and when another input has several voices that are not note values.
    - **The notes of a chord count as notes.** A Chord Sequencer's pitch in an Oscillator, with no gate, plays one note of the chord. With an Envelope on its gate, all of them sound.
    - A gate that is plugged in later takes the chain apart on a swap. Copy 1 goes on, and each new copy starts from `reset` (rule 14). The level that the gate drives fades to its new value as any changed cable does ([live patching](live-patching.md), rule 9), so nothing clicks. A gate that is taken out puts the chain together in the same way.

### Room for the notes

12. **A source makes room for its notes, and the player sets no count.** In Poly there is room for eight notes at once from each source, and in Legato and Retrigger for one (rule 20). A note gets a voice when it starts, and gives it back when it ends; its tail rings on that voice until another note needs it (rules 19 and 24). The number eight shows nowhere in the app. *Why no count:* how many notes can sound at once follows from the music and the patch, and a player who has to work it out does the engine's job ([ADR-0124](../adr/0124-the-engine-gives-notes-their-voices.md)). *Why there is a limit at all:* the audio thread may not ask for memory while it plays, so the room is made before the first note. *Why eight:* it holds a chord in two hands and the tails of the chord before it, and sixteen would take the large reference patch over the engine's limit of 1,024 modules.

    - **A parameter that gives voices says how many for each choice.** `ParamSpec::voices_per_choice` holds the numbers, and `mode` is the only such parameter in a built-in module. It changes the graph, so it is not modulatable, as the stack's Copies is ([sub-patches](sub-patches.md#modes)). Changing it is one undo step.
    - **The room belongs to whatever hands out the voices.** A patch or a sub-patch is polyphonic wherever a bundle flows through it. A sub-patch's Sub-patch Input passes a bundle's width through unchanged. Nothing is marked.
    - **A module with `FixedVoices` outputs is not a source:** it hands out no voices and has no allocator, so no parameter of it gives voices, and the registry refuses one with both.
    - **Unison is the one number of voices that a player sets,** on Voice assigner and on the Oscillator. *Why:* there the number is the sound: how many copies of one note play together. It takes its voices from the eight, so it may be modulated and set by a Scene without changing the graph.

13. **Stack mode and voices multiply.** A stacked sub-patch fed a bundle runs copies times voices. *Why allowed:* unison of a polyphonic voice is a normal instrument. The cost is the product, and the inspector shows it as it shows any module's load.

14. **Voice 1 is the module's existing instance.** It keeps its engine slot and state when Mode changes. New voice copies are created on the control thread from the registry, reset, and given the module's current parameter values before the schedule is sent, as stereo copy 1 is ([stereo](stereo.md), rule 13). **A new voice copy starts from `reset` at the swap and does not take another voice's state.** *Why:* a voice is a separate note, not a second side of one signal, so copying a sounding voice into a new one would play a ghost. Inside a voice, a new stereo side still takes its voice's left-side state (ADR-0022), because that is one signal.

15. **The voices that Legato and Retrigger do not use are cut at the swap,** as a removed module is ([live patching](live-patching.md)). Its copy goes back to the control thread to be freed. The allocator forgets its note. *Why:* how notes meet is part of the patch and not a gesture on stage, and a note that went on with no voice would be a second rule for when a note ends.

16. **Every copy gets every `set_param` call,** and keeps its own smoothing ([stereo](stereo.md), rule 14). A seeded module mixes its voice index into its seed, as it mixes its stereo side ([stereo](stereo.md), rule 27), so eight voices of noise differ. *Why:* one set of controls, whatever the width; and copies of a random module that played the same numbers would be mono in disguise.

17. **The copy index and the voice count are given to the module.** `ProcessContext` names the copy's voice (1 to V), its side, and the module's voice count V, so a module such as Voice spread can act on its place among the copies without any other input. *Why:* the index is the only thing that differs between copies before any cable does, and an even spread needs to know how many there are.

### Structural parameter edits (implemented, #672)

- A parameter marked `ParamOptions::shapes_graph` must be an integer and cannot
  be transient. Only DSP modules may own `Voices` ports; engine-handled roles
  follow ordinary ports' inferred widths. A `Voices` output requires one structural
  parameter that gives it 1 to 16 voices: `voices_per_choice` for a list, as
  `mode` has, or `counts_voices` for a number, which only test modules use. The
  registry checks these rules.
- Editing a structural parameter stages the graph value, prepares a schedule
  and copy slots on the control thread, then publishes the schedule. Structural
  values reach every module copy as part of the schedule swap. Failure
  keeps the old graph value and running schedule. Ordinary parameters still
  use the next-buffer command path. `Controller::set_params_across` stages edits
  to multiple modules together, including every copy of a stack. One capacity
  check and one compile publish a live edit, or all values stay unchanged.
  Fresh modules and a graph with pending structural edits keep the values staged
  until the caller commits the whole graph. Initial values reach fresh instances
  before reset. MIDI feedback is reconciled before staging values and is not
  imported again while compiling that snapshot. Writing
  an unchanged rounded structural value does not compile or change the graph
  revision; ordinary values in that group still take effect. A Mode edit is
  one undo step.
- Structural values are saved and may be exposed on sub-patch surfaces. Their
  controls remain editable, but MIDI learn and modulation cannot target them,
  including through an exposed name. A patch file with a MIDI mapping on such
  a value is refused; its error names the controller and parameter.
- A source reads its authoritative capacity from `PortIo::output_width`, not
  from an independently delivered parameter. `PortIo::voice_input` and
  `voice_output` address a zero-based voice and side. `ProcessContext::voice`
  is one-based; `voice_count` names the module's copy count, and `channel` still
  names its zero-based stereo side. `PortIo::uses_default` identifies unconnected
  and padded inputs without changing `is_connected`'s cable-only meaning. This
  lets padded `OwnPhase` inputs run their own phase rather than hold at zero.
- Copy slots and delay state are keyed by voice and side separately. New voices
  start reset; a new right side copies its own voice's left side. Seed words
  reserve separate bits for voice, stereo side, and lane, below the module's
  own key ([P2 modules](p2-modules.md), rule 1); routing randomness stays
  matched across sides.

### Allocation

18. **One allocator, in `kudelma-dsp`.** A fixed table of 16 slots, each with a pitch, a gate state, the frame its note started, and a serial number for order. It allocates, steals, and releases without allocation, locks, or waiting (hard rule 1). Every source uses it. *Why one:* the cost of per-voice signals is that every source allocates. Paying it once in an algorithm with its own tests (ADR-0035) keeps the sources thin and keeps them agreeing.

19. **A note takes the voice that has been free the longest.** *Why:* the voice whose release tail is oldest is the least audible to cut, and round-robin reuse spreads wear across voices.

20. **Mode says how notes meet.** It is a parameter on every source, `mode`, and the only setting a source has about voices:

    | Mode | Voices | What happens |
    |---|---|---|
    | **Poly** (default) | 8 | Notes sound together, and each rings out by itself. When all eight voices are in use, a new note takes the voice whose note started first. |
    | **Quietest** | 8 | As Poly, but the quietest note gives way: the voice with the lowest value on the source's `level` input, a polyphonic input the player patches from the envelope's output. With `level` unconnected, Quietest acts as Poly. |
    | **Legato** | 1 | One note at a time, with last-note priority. The gate stays high while any note is held and only the pitch moves, so the gate rises again only after every note was released. |
    | **Retrigger** | 1 | As Legato, but the gate drops for one sample on each new note, so the envelope starts again. |

    *Why Poly is the default:* a keyboard that plays one note of a chord seems broken. *Why Legato and Retrigger stay:* a bass line or a lead plays one note at a time, and that is a musical choice. The pitch moves at once in both; a pitch that glides is the [Glide](p2-modules.md) module. *Why `level` is an input:* the engine does not know which signal is a voice's loudness; the player does.

    **Only MIDI Note and Voice Assigner have the `level` input and Quietest.** *Why:* `level` would serve that one mode only ([rule for ports](p1-modules.md#rules-for-all-modules-here), rule 8), and a Voice Assigner after any other source gives Quietest. *Why these two keep it:* more keys than voices is normal on a MIDI keyboard with a pedal, and Voice Assigner is the module that hands out voices.

21. **A stolen or retriggered voice's gate is low on the note's frame and high from the next frame.** A note on a free voice raises its gate on its own frame. A source that strikes several notes as one may ask for the next frame for all of them, so that they rise together. *Why:* a trigger input counts rising edges, so a restart needs one low sample, and that sample cannot be put into the past. The one-sample delay is deterministic and the same at every block size.

22. **A note already sounding takes its own voices again.** A note-on for a note that is held retriggers its voices rather than taking others. A note is identified by its pitch, and on Note input by its pitch and MIDI channel, so two MPE member channels can play one pitch on two voices with their own expression and note-offs. On Voice assigner a note is identified by the input voice it arrives on (see [Voice assigner](#voice-assigner-mt-voice-04)), because a gate on one input voice carries one note at a time. With unison (Voice assigner), one note holds several voices: all are taken together, retriggered together, and released together. *Why:* a keyboard cannot play one key twice at once, and a source that re-sends a note means "again", not "also".

23. **A source re-sends a pitch only when it means to strike it again.** A chord change that holds the shared pitches is note-offs for the pitches that left and note-ons for the pitches that arrived. With rules 19 and 22, a pitch two chords share then keeps its voice and its gate, so its envelope does not restart (UC10, step 2). A chord change that strikes every note sends the shared pitches again too, and they restart on their own voices. The Chord Sequencer has a switch for the two ([Striking a chord](p2-modules.md#striking-a-chord)). *Why a rule for sources:* the allocator cannot tell "the same note continuing" from "the same note again" except by what the source sends.

24. **Note-off drops the gate on its frame and frees the voice at once.** The voice holds its pitch, velocity, and expression until its next note, so a release tail stays in tune. If the voice is reused during the tail, the tail is cut by the retrigger. *Why hold the pitch:* an envelope's release stage reads the pitch after the gate fell.

25. **More notes than voices steal by the mode.** A ninth note steals the oldest in Poly and the quietest in Quietest. A voice with no note holds its gate low and its last pitch in the signal, and is shown nowhere. *Why:* the same rule as a keyboard, so a source needs no rule of its own.

26. **A note-on and a note-off on the same frame give a one-sample gate.** A note-off followed by a note-on for the same pitch on one frame is a retrigger (rule 21). Events on one frame are applied in the order they arrived. *Why:* every order gives one answer, so the output is deterministic (hard rule 3).

27. **Timing is at the sample.** A note that arrives for frame `i` changes the gate at frame `i`, whatever the block size. Note input already lands MIDI events on their frame. A stored clip reads its notes along a phase, so a note that starts between two samples starts on the first sample at or after its time. *Why:* hard rule 2. A gate on its sample is the whole of the note model's timing; there is no event queue to drain.

28. **Per-voice expression (FR-VOICE-04).** A source gives each voice a pitch (0.1 per octave, with bend added) and a gate. It gives a velocity (0 to 1), a pressure (0 to 1), or a timbre (0 to 1, the slide dimension) only where it makes that value or where the value cannot be rebuilt after it ([rule for ports](p1-modules.md#rules-for-all-modules-here), rule 8). *Why:* an output that always sends 0 makes a player look for a fault. MIDI Note, Voice Assigner, Note Hold, Strum, and Note Repeat give all five. With MPE (FR-MIDI-03), each note's channel carries its own bend, pressure, and timbre, and they reach that voice only. Without MPE, channel bend and channel pressure reach every voice on the channel, and polyphonic key pressure reaches its note's voice. *Why these five:* they are the per-note dimensions MIDI 1.0 and MPE carry. Release velocity is out of scope. The sources of stored notes, Note Cycle and Phrase Sequencer, give the first three only, because a stored note has no pressure or timbre. Note Join carries the same three. So do the Arpeggiator, which plays each note at the velocity of its key, and the Keyboard, whose keys make no pressure or timbre. The Chord Sequencer gives pitch and gate only: a chord row holds no velocity. With nothing in it, a `velocity` input reads 1, so its notes play at full velocity. For another one, cable it straight to the module that plays the notes.

### Cost

29. **A bundle costs one module per voice.** Eight voices of an oscillator, a filter, and an envelope are 24 module runs, as 8 mono chains would be. The NFR-PERF-01 reference patches assume this. SIMD across voices (NFR-PERF-03) is a later engine optimisation that runs copies in lockstep; it needs no change here. *Why not optimise now:* the M2 exit criterion is 8 voices within budget on the reference machine, and per-copy processing is expected to meet it: the [sub-patch modes benchmark](../benchmarks/2026-11-09-sub-patch-modes.md) measured 8 copies of a three-module voice at under 1% of one core. The benchmark of [the shipped example](#the-shipped-example) measures it.

    **How it is measured.** The first reference patch is `patch-library/patches/polysynth.ron` ([NFR-PERF-01](../product/non-functional-requirements.md#performance-perf)). The second is `patch-library/patches/polysynth-large.ron`, about 100 modules at 8 voices ([the large reference patch](#the-large-reference-patch)), measured the same way. The cost is the engine's mean time per block, with 8 notes held, at 48 kHz and 128 frames, as a share of the block's real time (2.67 ms). The app's UI is not part of it, so the number needs no display. An app run on #643 stays a separate sanity check. Anyone can run the benchmark and get a number for their own machine. Only the number on the reference machine counts against the budget, and a person checks it (Manual QA: M2, [#643](https://github.com/brylie/LoomDSP/issues/643)). *Why the mean:* the budget is a share of a core over time, which is what leaves room for the host and other plugins. Missing the deadline of a single block is a dropout, which the real-time rules (NFR-RT) and the M2 soak tests cover.

30. **The compile report lists the width of every output,** voices and sides, so the canvas and the inspector can show it ([stereo](stereo.md), rule 19).

34. **A voice that has rung out does no work, in the instruments with a pitch that ring or are blown.** These are the strings, the bars and bells, and the winds of the [acoustic modules](physical-instruments.md). Once the voice's key is up and its sound has stayed under -140 dB below full scale for half a second, it rests: it plays exact silence and its state stands still. The next note wakes it on that note's own sample. *Why:* a physical model costs as much in silence as in a note, and most of a source's eight voices have no note most of the time. *Why -140 dB:* it is about the smallest step of a 24-bit recording. A model takes far longer to reach exact zero, up to half a minute on a low string, so a voice in use would hardly ever rest. *Why half a second:* a wave passes through zero, so one quiet sample says nothing. And a wind player who breathes in needs up to 0.36 s before the lungs are full. A String Section waits 0.75 s: it leans by the gap since its last note, which counts up to that long.
    - **Slow chance movements wait too.** The drift of a player's hand and breath, and the phase of a vibrato or a tremolo, stop while the voice rests and go on with the next note. So a note after a rest differs a little from the one a running voice would have played, as two notes of a player do. The same patch and input still give the same output, at every block size.
    - **What moves without a note goes on.** The motor of the Vibraphone turns, so a Vibraphone does not rest. An Arm that moves wakes a bowed string. With a cable in Lungs a wind does not rest, as Breath follows the cable.
    - **Turning a control wakes the voice** for at least half a second, so a control that glides arrives before the next note.
    - **Drums, cymbals, and the Shaker** do not use this rule. A drum already stops its model at the end of its Decay. A cymbal and a shaker can sound from a pedal or a hand that moves.

## Voice modules (M2)

The [rules for M2 modules](p2-modules.md#rules-for-all-modules-here) apply.

### Note input (MT-IO-03)

`core.io.midi-note` gains voices. Its existing ports keep their names.

| | |
|---|---|
| Inputs | `level` (modulation, `Channels::Voices`, default 0): the loudness of each voice, for Quietest stealing. The module reads every voice of it in one instance (rule 4), so one allocator compares them. |
| Outputs | `pitch`, `gate`, `velocity` as today, and `pressure`, `timbre` (modulation, 0 to 1). All `Channels::Voices`. |
| Parameters | `channel` as today. `mode`: Poly, Quietest, Legato, Retrigger, default Poly (rule 20). `bend_range` as today. |
| Panel | [The voice cells with note names](module-faces.md#note-names-in-the-voice-cells), over `mode` as a select list. A [gate lamp](module-faces.md#a-lamp-beside-one-jack) beside the `gate` jack, lit while any voice's gate is high, so a note shorter than a block still shows ([telemetry, Gate values](telemetry.md#gate-values)). 12 × 8. |

- In Legato the module has last-note priority, and the gate is high while any note is held.
- Notes from several MIDI channels (`channel` at 0) share the voices. Which channel a voice came from is not an output; a patch that needs channels apart uses one Note input per channel. [Note filter](note-effects.md#note-filter-mt-note-07) (MT-NOTE-07) therefore does not route by channel.
- `pressure` and `timbre` are the catalogue's Expression input (MT-IO-05), on this module rather than a separate one. *Why:* expression has to reach the voice that plays its note, and only the module that allocated the voice knows which that is.
- MPE: the module follows the MPE zone on its channel when the device announces one, and each member channel's bend, pressure, and timbre reach the voice playing that channel's note.

### Note input decisions for #674 (Agreed)

- A note is identified by MIDI input, channel, and pitch. Input 0 is a distinct
  source too. Each input's real note-offs reach modules; disconnect synthesizes
  that input's tagged note-offs. Repeated note-ons retrigger the same identity.
- Output width is the module's capacity. Returning to a held key on note-off
  does not retrigger. Released voices freeze pitch, velocity, and expression.
- Channel 0 listens to every channel and both announced MPE zones. Channel 1
  includes the active lower zone; channel 16 includes the active upper zone.
  Other settings select exactly that channel. Input 0 never learns an MPE zone.
- An MPE input starts with no zone until RPN 6 announces one. The table belongs
  to the rig's MIDI ingress and outlives patch sessions. New, Open, a new Note
  input, and a module becoming scheduled again see current configuration.
  Disconnect or disabling an input clears it. A new connection starts empty;
  a rapid replug that polling cannot distinguish retains the existing identity.
  If the controller announced before the app opened its input, toggle its MPE
  mode or reconnect it to announce again. There is no manual zone control.
- The engine uses the same pure RPN decoder as ingress and exposes configuration
  at each event's sample, including inside feedback loops. Manager bend starts
  at 2 semitones and member bend at 48. RPN 0 replaces the relevant sensitivity;
  a member's update applies to that zone's members. Manager and member bends
  add; notes on the manager apply its bend once. RPN 6 value zero disables a
  zone, and a newer conflicting zone announcement takes precedence.
- A zone change releases notes and resets expression controls on channels entering
  or leaving MPE control, following RP-053 section 2.1.4. Unaffected channels keep
  playing. This is separate from disconnect releases, whose final values hold.
- Manager and member pressure and timbre combine by maximum. Ordinary channel
  pressure and CC74 update every held voice on that input/channel. Polyphonic
  key pressure updates its note. CC74 remains available for MIDI mappings too.

### The sustain pedal (Agreed)

MIDI Note follows the sustain pedal, controller 64, with no cable and no other module. *Why:* a player plugs in a keyboard and a pedal and expects the pedal to work, as it does on every keyboard instrument. Note Hold does the same for any notes, with a cable, for a pedal that reaches the patch in another way.

- **The setting.** `sustain`, labelled **Sustain pedal**, on by default, shown in the inspector only. Off, MIDI Note ignores controller 64. Turned off while notes wait, the waiting notes end at once. *Why on by default:* a pedal that does nothing is a surprise; a player who uses controller 64 for something else turns it off.
- **Down and up.** A value of 64 or more puts the pedal down; 63 or less puts it up. This is the controller's meaning in the MIDI 1.0 control change table (Table 3, "≤63 off, ≥64 on"), so a half-pedal value reads as one of the two.
- **One pedal per channel.** Each MIDI input and channel has its own pedal, as each has its own bend. A pedal on channel 2 does not hold a note on channel 1. MIDI Note tracks the pedal on every channel, whatever its **Channel** setting: the setting decides only which notes start. *Why:* a note that started must always be able to end, as note offs also ignore the setting.
- **MPE.** In an MPE zone, the manager channel's pedal holds the notes on the zone's member channels too, as the manager's bend adds to theirs. For the same reason, 120, 121 and 123 on the manager channel act on the member channels as well.
- **A key let go while the pedal is down waits.** Its gate stays high, and its voice keeps its note. When the pedal comes up, the waiting notes end on that frame, in the order their keys were let go. This is Note Hold's rule ([note effects, Note hold](note-effects.md#note-hold-mt-note-06)), and both modules use the same code for it.
- **A key played again while it waits** starts its voice again, as a repeated note on does now: no second voice, and the note no longer waits.
- **More keys than MIDI Note remembers.** MIDI Note remembers 16 keys. A new key never waits for room: when the list is full, the note that has waited longest ends and gives its place. If all 16 keys are really down, a new key does what it does without the pedal. *Why:* a player who holds the pedal through a run passes 16 keys in two bars, and every key must sound.
- **Voice stealing.** A waiting note keeps its voice and counts as held, so the mode steals it as it steals any other note. A stolen note no longer waits: when the pedal comes up later, it does not end the note that took its voice.
- **One note at a time.** In Legato, the pedal joins the notes into one held gate, as overlapping keys do.
- **What a waiting note follows.** Channel bend still moves it, as a bend after the key is up still bends the sound of a held key. Its pressure and timbre keep the values they had when the key was let go. *Why:* a lifted finger sends pressure 0, which would silence a held note. On an MPE member channel, a waiting note stops following that channel when a new note starts on it, since the channel's expression then belongs to the new note.
- **All Sound Off (controller 120)** ends every note of that channel at once, the waiting ones too, whatever the pedal does. *Why:* a player sends it to stop all sound now.
- **All Notes Off (controller 123)** is a note off for every key down on that channel. A pedal that is down keeps those notes, as it keeps the notes of any note off. *Why:* 123 lets go of the keys, not of the pedal; to stop the sound, 120 does that.
- **Reset All Controllers (controller 121)** puts that channel's pedal up, so its waiting notes end. *Why:* after a reset, nothing should stay held.
- **Controllers 124 to 127** (the mode messages, which the table marks "+ all notes off") are out of scope: MIDI Note ignores them, as it does today.
- **A device that goes away** lifts its pedals. The engine sends a pedal up (controller 64 at 0) for each channel of that input whose pedal was down, after its note offs. So its waiting notes end with its keys, and a MIDI Controller on 64 drops to 0 too, as nobody holds that pedal now. The list holds at most one message per channel of an input, made with no allocation.
- **Panic** lifts every pedal: `reset()` returns MIDI Note to a new module, with no pedal down and no note waiting ([panic](panic.md)).
- **A pedal already down when the patch opens** counts as up until its first message, since MIDI sends no state and no module can ask a device. When it then comes up, nothing waits, so nothing happens.
- **What the player sees.** Nothing new on the tile. A waiting note's gate is high, so the gate lamp stays lit while the pedal holds a note, and goes dark when it comes up. Key State shows the keys that are down, not the pedal, so it goes dark when the keys are let go.

### Voice merge (MT-VOICE-01)

`core.voice.merge`: one signal from a bundle.

| | |
|---|---|
| Inputs | `in` (any type, `Channels::Voices`), `gate` (gate, `Channels::Voices`, default 1): which voices are playing, for the Last, Lowest, and Highest modes. |
| Outputs | `out` (one voice; stereo if `in` is stereo), `gate` (gate, one voice; stereo with two equal sides when `in` is stereo): whether the voice `out` follows is playing; in Sum and Average, whether any voice is. Its description: "High while the voice Out follows is playing. In Sum and Average, while any voice plays." |
| Parameters | `mode`: Sum (default), Average, Last, Lowest, Highest. `retrigger`: Off (default) or On; shown in Last, Lowest, and Highest. |
| Panel | A select list for `mode`, and beside it a toggle for `retrigger` (12 by 3). |

- **Sum** adds the voices. **Average** is the mean of the notes that are held, by their gates. When none is held it goes on with those that were held last, and before the first note it takes every voice. With `gate` unconnected it is the mean of every voice. *Why both:* a sum is right for audio, and an average is right for a modulation signal that should stay in range. *Why only the held notes:* a voice with no note is nothing (rule 12), so the room on the cable must not make the average smaller.
- **Last**, **Lowest**, and **Highest** pass one voice through: the voice whose gate rose most recently, or the playing voice with the lowest or highest `in` value. With `gate` unconnected its default of 1 makes every voice count as playing, and the face shows no cells, since nothing says which voices hold a note, and Last passes voice 1 until a gate edge arrives. The chosen voice changes only on a gate edge, so the output does not jump between voices while they sustain. *Why `in` and not pitch:* the module does not know what `in` is; the player patches the pitch bundle to get the lowest note.
- A one-voice `in` passes through unchanged in every mode.
- **The `gate` output** lets a patch play the voice `out` follows, with its own envelope ([#793](https://github.com/brylie/LoomDSP/issues/793)):
  - In **Last**, **Lowest**, and **Highest** it carries the `gate` input of the chosen voice. When the choice moves from one held voice to another (the lowest key is released while others are held), it stays high and does not retrigger, unless **Retrigger** is on (below). When every voice is low, it is low, and `out` keeps the last choice, as above. *Why legato:* this is what Note input does in Legato, so a bass line taken from a chord plays like one played on a mono keyboard.
  - In **Sum** and **Average** it is the largest `gate` value among the voices, so it is high while any voice plays. *Why:* no single voice is chosen, and "any voice playing" is what a gate after a sum means.
  - With the `gate` input unconnected, every voice reads its normal of 1, so the output is 1 in every mode, except for the one low frame of a Retrigger hand-off (a mode change, or an edit at the source that removes the chosen voice).
  - A one-voice bundle passes its gate through.
  - The value is passed as it arrives, not turned into 0 or 1: the module does not judge a gate, as it does not judge `in`. A stereo voice's two gate sides combine by maximum, as for the selection.
- **A value that is not a number, or is infinite,** never wins Lowest or Highest over a finite one ([#794](https://github.com/brylie/LoomDSP/issues/794)). A playing voice whose `in` is NaN or infinite (on either side, for a stereo voice) ranks below every playing voice with a finite value, wherever it sits in the bundle. When every playing voice is non-finite, the tie rule below picks the lowest voice index, and its value passes through unchanged, because cables are never cleaned ([ADR-0007](../adr/0007-polymorphic-signal-model.md)); if it reaches Audio Out, the engine's output stage turns it into 0. Sum, Average, and Last do not compare values, so they do not change. *Why:* one broken voice should not hold the choice while other voices carry real notes.

Selection decisions for #675's Voice merge (Agreed): changing into Last, Lowest,
or Highest reselects an active voice immediately, including effective mode changes
from modulation. Removing the selected voice reselects among surviving active
voices; a selection still in range is preserved across width changes. All-low gates keep the last
selection, initially voice 1. Ties choose the lowest voice index. Stereo voices
are compared by their mean and both sides move together. Missing gate voices
read the declared normal, including beyond a narrower bundle. Within each voice,
stereo gate sides combine by maximum and stereo Level sides by mean, following
the control-signal conventions of the stereo specification.

How the `gate` output and the non-finite ranking are built (technical design, 2026-11-15, [#793](https://github.com/brylie/LoomDSP/issues/793) and [#794](https://github.com/brylie/LoomDSP/issues/794)):

- **Port type.** `gate` is the second output, after `out`, so `out` keeps its index: `SignalType::Gate`, `PortDefault::Value(0.0)`, `PortRange::Signal`, `Channels::PerChannel`. Its index is the associated constant `GATE_OUT`, from `MERGE.output_index("gate")`. In the same change the input constant `GATE` becomes `GATE_IN`, so the two cannot be confused (AGENTS.md: inputs end in `_IN`, outputs in `_OUT`); `IN` and `OUT` already follow the rule. *Why Gate:* a cable from it is re-patched as a gate, so it switches and does not ramp ([live patching](live-patching.md), rule 9).
- **Its width.** It is one voice. Its stereo sides follow rule 5: every `PerChannel` output of a bundle-aware module takes its sides from the first `Voices` input, here `in`. So a stereo `in` makes `gate` stereo too, and the module writes the same value on both sides. No `Channels` value gives an always-mono output here: `Downmix` is refused on an output, `Stereo` is always two sides, and `Voices` needs a parameter that gives voices. *Why accept two equal sides:* every gate input reads the same value from it. A `Downmix` gate input takes the maximum of the two sides ([stereo](stereo.md), rule 11), which is that value. A `PerChannel` input runs one copy per side, and both copies read that value. Voice merge combines gate sides by the maximum. A rule just for this port would be a special case in the width pass (`crates/kudelma-core/src/width.rs`, `outputs`). The `kudelma-test` harness lays out outputs by the same rule, so its tests see the same widths.
- **Which voices count.** The voices are those of `in`, from `input_width(IN).voices`, as for `out`. A gate voice past `in`'s last voice is not read. A gate bundle narrower than `in` (and wider than one voice) pads with the `gate` normal of 1, as the selection already does, so those voices count as playing in every mode.
- **Each frame,** after the selection step and for each side of `gate`'s output width:
  - Last, Lowest, Highest: `max(left, right)` of the `gate` input of the voice now selected, the same value the selection read. When the choice moves on a gate edge, the new choice is made on that frame before the output is written. So if another voice is high, the output is high on the frame the old one falls, and never has a low sample. When every voice is low, the choice holds and its gate is low.
  - Sum, Average: the largest value over the voices and their sides, folded with `f32::max` from voice 1's left side. `f32::max` returns the other operand when one is NaN, so a NaN gate on one voice does not hide the others. If every value is NaN, the output is NaN, passed as it arrived.
  - No state is added: the output is a function of this frame's inputs and the selection, so it is the same at every block size, and `reset` and `copy_state_from` are unchanged.
- **The non-finite ranking (#794).** In the selection loop, Lowest and Highest compare with one helper, `better(mode, candidate, previous) -> bool`, on the values `Merge::value` returns. A non-finite candidate is never better. A finite candidate is always better than a non-finite previous. Two finite values compare as today, with the strict `<` or `>`, so a tie keeps the lower voice index. `Merge::value` is the mean `left * 0.5 + right * 0.5`, which is finite exactly when both sides are finite: each half of a finite value is at most `f32::MAX / 2`, so the sum cannot overflow. So one `is_finite` test on the mean is the "either side" rule. The shared stereo-mean helper (see Voice assigner, Stereo inputs) keeps exactly this form. *Why:* `(left + right) / 2` overflows to infinity for two large finite values of one sign, which would break this argument, and it rounds differently, which would change today's reference renders. When every high voice is non-finite, no later voice is better than the first one, so the lowest index wins, and `out` passes its value unchanged.
- **The ranking runs when a choice is made,** on a gate edge or a mode change, like the comparison it replaces. A chosen voice whose value turns non-finite while the gates hold keeps the choice until the next edge, as a chosen voice whose value moves keeps it today. *Why:* the choice changes only on a gate edge (above), so the output does not jump between voices while they sustain.
- **Tests,** in `crates/kudelma-modules/tests/voice_merge.rs`, with `check_block_sizes` (block sizes 1, 77, and 512): `gate` in each of the five modes; the hand-off from the lowest held voice to the next with no low sample on the hand-off frame; low when every gate is low; 1 with `gate` unpatched; a one-voice `in` passing its gate; a stereo `in` giving equal `gate` sides. For #794, voice 1 of 4 holds a non-finite value with all gates high, and Lowest and Highest must pick the right finite voice: NaN in both modes, minus infinity in Lowest, and plus infinity in Highest. Each of these fails on `main`: a first NaN voice is never replaced, and an infinity of the winning sign wins every comparison. All four voices NaN gives voice 1, with its NaN on `out`. Where a finite voice wins, every output is finite, so those cases use `check_block_sizes`. Only the all-NaN case has a NaN on `out`, and `check_block_sizes` fails any non-finite output, so it renders with `Harness::render_with_block` for each of `kudelma_test::BLOCK_SIZES` and compares the bits, then checks that `gate` is finite and `out` is NaN. `check_non_finite_recovery` and the reference render cover the new output too: `tests/reference/` renders `gate` beside `out`.

#### Retrigger on a voice hand-off

**Status:** Agreed ([#804](https://github.com/brylie/LoomDSP/issues/804), 2026-12-05, decided by the navigator session for Brylie).

The `retrigger` parameter, labelled **Retrigger**, is a switch, Off by default. It shows in Last, Lowest, and Highest, and hides in Sum and Average, where it does nothing.

- **A hand-off** is a frame where the chosen voice changes from one whose gate was high on the frame before to another whose gate is high now: the chosen key is released while others are held, a new voice wins (a newer key in Last, a higher one in Highest), the mode changes between Last, Lowest, and Highest, or an edit at the source removes the chosen voice.
- **With Retrigger on, a hand-off writes exactly 0 to both sides of `gate` for that one frame,** and `out` carries the new voice on that same frame. From the next frame `gate` passes the chosen voice's gate again, unless another hand-off follows. *Why one sample:* a trigger input counts rising edges, so one low sample is enough for an envelope to start again ([triggers and gates](../learn/triggers-and-gates.md), rule 3), and a longer low would cut the note. *Why `out` moves at once:* the new pitch is ready when the envelope starts, with no frame at the old one.
- **Establishing the choice is not a hand-off.** Entering Last, Lowest, or Highest from Sum or Average, switching Retrigger on, and the first frame after a reset only note the chosen voice. *Why:* in each of these there was no held choice that the player heard, so there is nothing to restart.
- **With Retrigger off** the gate stays high through a hand-off, as above. Sum, Average, a one-voice bundle, and a release to silence behave the same with it on or off. An edit at the source that removes the chosen voice is a hand-off, so Retrigger gives one low frame there.
- Gates are read with the gate thresholds ([ADR-0068](../adr/0068-gate-inputs-switch-with-hysteresis.md)), and a stereo voice's two gate sides combine by maximum.
- **State.** The module keeps the voice chosen on the frame before and whether its gate was high, only while Retrigger is on in a selection mode. `reset` clears it, and `copy_state_from` copies it with the rest, so a copy that takes over continues the same.

**Acceptance:**

- [x] With Retrigger on, holding two voices and handing off gives exactly one frame of `gate` at 0, with `out` new on that frame: in Last and Highest when a new voice wins, in Lowest when the chosen voice is released (test at block sizes 1, 77, and 512).
- [x] With it off the gate never drops on the same hand-offs, and Sum and Average ignore the switch (test).
- [x] Entering Highest from Sum, switching Retrigger on, and the first frame after a reset move the choice with no low frame (test).
- [x] A change between selection modes that moves the choice, and hand-offs on two frames in a row, each give one low frame (test).
- [x] A stereo hand-off writes 0 on both sides of `gate` (test).
- [x] A move from a released voice to a new held one is not a hand-off: it renders the same with Retrigger on or off (test).
- [x] After a render and `reset`, the first frame only establishes the choice, and a copy taken on the hand-off frame drops the gate as the running instance does (`check_reset`, `check_copy_state`).
- [x] An edit at the source that removes the chosen voice gives one low frame with Retrigger on and none with it off (engine test).
- [x] The help page names the switch and says when to use it.

### Voice split (MT-VOICE-02)

`core.voice.split`: the voices of a bundle as separate outputs.

| | |
|---|---|
| Inputs | `in` (any type, `Channels::Voices`) |
| Outputs | `out1` to `out8` (one voice each) |
| Parameters | `first`: 1 to 16, default 1 |
| Panel | `first` as a number, and [its voices' numbers in lamps](module-faces.md#voice-numbers-in-the-lamps) beside the outputs. |

- `out1` is voice `first`, `out2` is voice `first + 1`, and so on. An output past the bundle's last voice holds the input's default. *Why eight outputs:* a tile with sixteen ports is unusable; a second Split with `first` at 9 reaches the rest.
- The catalogue's "copies one signal to every voice" needs no module (rule 6). "Sets a fixed value per voice" is Voice spread.

How it is built (technical design, 2026-11-14, [#675](https://github.com/brylie/LoomDSP/issues/675)):

- **Port types.** `in`: `SignalType::Audio`, `Channels::Voices`, default 0. `out1` to `out8`: `SignalType::Audio`, `Channels::PerChannel`, one voice each. Their stereo sides follow rule 5: a bundle-aware module's `PerChannel` outputs take their sides from its first `Voices` input, here `in`. So a stereo bundle gives stereo outputs, with no stereo copies. The module loops each output's sides over `output_width(OUT).sides`.
- **`first`** is a whole-number parameter (`ParamSpec::integer`), 1 to 16, default 1. It does not shape the graph: the outputs are one voice each whatever it is set to. So it can be modulated, as other whole-number parameters can ([modulation](modulation.md), rule 5: the engine rounds after the clamp). The module reads it per frame with `Param::map_or`, so a modulated `first` moves the outputs on the sample, with no smoothing and no crossfade. A whole-number parameter reports no glide ([modulation](modulation.md), rule 9), so `param_glide` is the trait default. *Why it switches:* it picks which voices reach the outputs, a choice rather than a level.
- **Each frame:** `outK` reads the zero-based voice `first - 1 + (K - 1)`, computed with saturating arithmetic (`saturating_sub`, `saturating_add`), so a bad value cannot wrap. Before any `voice_input` call, the module compares that voice with `input_width(IN).voices`. At or past it, the output writes the port's declared default, never a literal (ADR-0043), and `voice_input` is not called. *Why the check comes first:* `PortIo::voice_input` fans a one-voice cable out to every voice, as rule 6 does for copies, so calling it for voice 2 of a mono cable would return voice 1. With the check, a one-voice `in` is one voice: `out1` carries it when `first` is 1, and the other outputs hold the default. An unpatched `in` reads its port default, zeros, as one voice, so every output is 0. `first` at 2 on a mono cable gives the default on every output, and `first` at 16 on a 16-voice bundle gives voice 16 on `out1` and the default on `out2` to `out8`. *Why not feed every output:* a split's outputs name voices, and a mono cable has only voice 1.
- It publishes the first voice it used on the last sample as the `first` display, and the number of voices on the cable into `in` as the `voices` display, for its face.
- No state that the sound needs, so `copy_state_from` and `reset` are the trait defaults.

### Voice spread (MT-VOICE-03)

`core.voice.spread`: a different value per voice from one control.

| | |
|---|---|
| Inputs | `in` (any type, `PerChannel`, default 0) |
| Outputs | `out` |
| Parameters | `amount`: -10 to 10, default 0.0003. `mode`: Even, Series, Random (default). `drift`: 0 to 100%, default 30%. `seed` ([M2 modules](p2-modules.md), rule 1) |
| Panel | [The voice fan](module-faces.md#the-voice-fan), a select list for `mode`, and knobs for `amount` and `drift`. `drift` is shown only in Random, and the row closes up without it. `seed` in the inspector only, shown only in Random. |

- The module runs once per voice (rule 4) and reads its voice `i`, from 1 to `V`, and the count `V` (rule 17).
- **Even:** `out = in + amount × offset`, with offsets evenly spaced from -1 to 1 (voice 1 at -1, voice V at +1, one voice at 0 when V is odd). This is the stack's spread formula ([sub-patches](sub-patches.md#modes), TR-04). **Series:** `out = in + amount × (i - 1) / (V - 1)`, from 0 up to `amount`. **Random:** `out = in + amount × r_i`, where `r_i` is a draw from -1 to 1 from the seed and the voice index.
- **Drift lets each offset wander, in Random only.** In Random, each voice's offset becomes `offset_i + drift × w_i(t)`, where `w_i` is a slow wander from -1 to 1 for voice `i`, so `out = in + amount × (offset_i + drift × w_i(t))`. The drift scales with Amount, so at Amount 0 the module is neutral at any Drift. With the default Amount, 0.0003, the default Drift of 30% wanders by up to about 1 cent on a pitch cable. At Drift 0 every offset is the fixed random one, bit for bit. Even and Series ignore Drift: their offsets are bit for bit the same at every Drift. *Why:* real players are never exactly in tune with each other, and the difference moves slowly. Fixed offsets make the beating in a held chord repeat exactly, which sounds mechanical. *Why Random only:* Even and Series are for exact places, such as octaves or phases. There a share of a wide Amount would wander far: voices an octave apart in Series would wander by up to 3.6 semitones. Random places the voices loosely, so a wander fits it at any width. Random is the default, so a new module still moves.
- **The wander** is `kudelma_dsp::random::Drift`: a seeded value every 2 s, joined to the next by a raised cosine, so it never steps. Its rate is fixed. *Why fixed:* a second knob for the speed would be a second idea; a player who wants faster movement assigns an LFO to Amount. It is the same wander Tape's wow and the Spring reverb use.
- With one voice, `out = in`. *Why:* a spread of nothing is nothing, so the module can sit in a patch before it is polyphonic.
- **What changes the offsets.** Random's offsets are set by the seed: the same seed gives the same offsets on every load and at every block size, and a voice keeps its offset when the voice count changes, as long as the count stays above 1 (one voice always gives `out = in`). Even and Series space their offsets by the count, so changing the count re-spaces them. *Why:* the voices that two sources share should be tuned alike, however much room each has.

How it is built (technical design, 2026-11-14, [#675](https://github.com/brylie/LoomDSP/issues/675)):

- **Port types.** `in`: `SignalType::Modulation`, `Channels::PerChannel`, default 0. `out`: `SignalType::Modulation`, `Channels::PerChannel`. *Why Modulation:* the module adds an offset to any signal, as Scale does.
- **`amount`** is smoothed over 5 ms (`.smooth(0.005)`, a `kudelma_rt::Smoothed`) and implements `param_glide`, as Scale's `offset` does. Its [control ranges](control-ranges.md) are -0.01 to 0.01, -0.1 to 0.1, -1 to 1, and -10 to 10, and a new Voice spread starts on -0.01 to 0.01, at 0.0003 in Random mode. *Why the finer range:* a detune of 10 cents is about 0.00083, which is 0.4% of a -0.1 to 0.1 knob; on -0.01 to 0.01 a 1% arrow-key step is 2.4 cents, and the Shift fine steps go further: Shift with an arrow key moves 0.1% (0.24 cents), and Shift-drag is 10 times finer than a drag ([panels](panels.md)). *Why it starts at 0.0003, Random, on -0.01 to 0.01:* at 0 the module does nothing, so adding it teaches nothing. 0.0003 is about ±3.6 cents on a pitch cable, the gentle detune of a polysynth's voices, and too small to hear on other cables. On -0.01 to 0.01 the knob shows it as "+0.0003", a little off the middle, and the range is ±120 cents, so a Spread just added to a pitch path stays safe. The smoother ticks every frame in every mode, so a glide takes the same time at any block size.
- **`mode`** has three choices, Even, Series, and Random (default), shown as a select list. The module turns its value into a `Mode` with a `match` that has a fallback arm, and never uses it as an array index, so a value out of range cannot panic.
- **Offsets,** for voice `i` of `V` (`ProcessContext::voice` and `voice_count`). When V is 1, every mode gives 0. Otherwise:
  - Even: `kudelma_dsp::blend::spread_offset(i - 1, V)`, the function the stack's spread uses, so the two agree bit for bit.
  - Series: `(i - 1) / (V - 1)`.
  - Random: `2 × d - 1`, where `d` is the first draw of lane 0 of Voice spread's own streams for the seed and channel `(i - 1) × 2`: an `Rng` from `kudelma_dsp::random`, the voice with its side bit at 0 ([P2 modules](p2-modules.md), rule 1). *Why its own streams:* a stream shared with Random or Selector would repeat their first values at the same seed. It lies in [-1, 1). It depends on the seed and the voice, not on the side ([ADR-0045](../adr/0045-a-seeded-value-of-a-voice-is-the-same-on-both-sides.md)). Its only dependence on the count is the 0 at one voice.
- **`seed`** is the shared seed parameter (`seed_param`, [M2 modules](p2-modules.md), rule 1). It is shown only while `mode` is Random (`ParamOptions::shown_when`, ADR-0030), the one mode that reads it, for its offsets and its wander. The module has no `reset` input: [M2 modules](p2-modules.md) rule 2 does not apply, because the offsets are one draw per voice, not a sequence that moves on.
- **When the offsets are computed.** The three offsets are cached with the voice, the count, and the rounded seed they came from. The cache starts at an impossible voice, so the first call fills it, and it is filled again when any of the three changes. With a modulated seed, the rounded seed is compared per frame and a new draw is made only when it changes. So the per-sample path normally reads one cached value. `mode` can be modulated, so it picks among the three per frame.
- **Each frame:** an offset of exactly 0 writes `in` unchanged (one voice, or Even's middle voice when V is odd), so `out = in` holds bit for bit. Otherwise `out = hold_finite(in + amount × offset)` for a finite `in` (ADR-0037), and the plain sum for a non-finite one.
- **`drift`** is a percent, smoothed over 10 ms, and reports its glide. It is shown only while `mode` is Random (`ParamOptions::shown_when`, ADR-0030). Each voice's wander is a `Drift` from lane 1 of the module's streams, for the seed and channel `(i - 1) × 2`, so both sides of a stereo voice wander the same (ADR-0045), and lane 0's Random offsets do not change. It ticks on every frame in every mode, so it is the same at every block size, and a voice that comes back to Random finds its wander where time has moved it. A mode change steps the offset on its frame, as it does at Drift 0: Drift adds no second step. A seed change reseeds it in place: it goes on to the value it was moving to, so there is no step. A new voice starts its own wander from its start. `reset` starts it again from the seed. With one voice it is not added, so `out = in` holds bit for bit.
- **Count changes.** Even and Series offsets step to their new spacing on the swap frame, with no glide: a count change is an edit (rule 15). Random offsets do not move while the count stays above 1.
- **Stereo.** `in` is `PerChannel`, so a stereo voice runs as two copies, and both draw the same offset (ADR-0045). A new right side takes its left side's state as it is (`kudelma_core::copy_state`). A stereo modulation source assigned to `amount` or `seed` still gives each side its own value ([stereo](stereo.md), rule 17), as it does on Selector.

How Voice split and Voice spread are tested (technical design, 2026-11-15, [#675](https://github.com/brylie/LoomDSP/issues/675)):

- **The harness sets the voice and the side.** `Harness::voice(i, count)` and `Harness::channel(c)` set the voice and the side a module runs as, in every render and check. Without them a Voice spread would run as voice 1 of 1, where every offset is 0, which would hide a formula bug. A module with no `Voices` port runs through `kudelma_core::testing::run_with_context` (`crates/kudelma-core/src/module/testing.rs`), which takes a `ProcessContext` built with `ProcessContext::with_voice` and `with_channel`. The default is voice 1 of 1 on side 0, so tests that set neither run as before.
- **Per-voice and per-side claims** are tested through those setters, at block sizes 1, 77, and 512, or through an engine test.
- **The engine test for ADR-0045** feeds one 8-voice `test.voices` source into both inputs of Stereo Join (`core.mix.stereo-join`), so the stereo bundle has equal sides. It runs that through Voice spread in Random mode with a non-zero `amount`, then through Voice split. For each voice it asserts that `out - in` is not zero, that it differs from the other voices' `out - in`, and that it is the same on both sides. *Why `out - in`:* `test.voices` already gives each voice a different value, so "the voices differ" would pass with every offset at 0.

### Voice assigner (MT-VOICE-04)

`core.voice.assign`: notes from any source, re-allocated to this module's own voices.

| | |
|---|---|
| Inputs | `pitch` (pitch, `Channels::Voices`), `gate` (gate, `Channels::Voices`, default 0), `velocity` (modulation, `Channels::Voices`, default 1), `pressure` and `timbre` (modulation, `Channels::Voices`, default 0), `level` (modulation, `Channels::Voices`, default 0) |
| Outputs | `pitch`, `gate`, `velocity`, `pressure`, `timbre` (`Channels::Voices`) |
| Parameters | `mode` (rule 20). `unison`: 1 to 4, default 1. |
| Panel | [The voice cells with note names](module-faces.md#note-names-in-the-voice-cells), over `mode` as a select list and `unison` as a number, shown only in the modes that use it. A [gate lamp](module-faces.md#a-lamp-beside-one-jack) beside the `gate` jack, as on Note input. |

- Each rising edge on an input voice's `gate` is a note-on with that voice's `pitch` and `velocity`; each falling edge is its note-off. The allocator (rule 18) gives it an output voice. While the note sounds, its output voice's `pitch`, `velocity`, `pressure`, and `timbre` follow the input voice it came from, so expression moves with the note; after the note-off they hold (rule 24). *Why:* a mono sequencer into a polyphonic synth gets release tails that overlap.
- **Unison** gives each note `unison` output voices, taken, retriggered, and released together (rule 22). The voices then differ only by what Voice spread adds after the module. *Why:* unison is a spread of copies of one note, which is what the catalogue asks of this type.
- A module with both `Voices` inputs and `Voices` outputs runs as one instance (rule 3).

What the player gets (Agreed 2026-11-16, [#676](https://github.com/brylie/LoomDSP/issues/676)):

- **A note is an input voice.** Each input voice of `gate` carries at most one note at a time, so the module knows a note by the input voice it arrives on, not by its pitch (rule 22). Expression then follows exactly the input voice the note came from. Two input voices on the same pitch are two notes on two output voices, as two MPE member channels are on Note input. *Why not by pitch:* a source upstream already decided these are separate notes; merging them by pitch would cut one off.
- **The pitch follows while the gate stays high.** When an input voice's `pitch` moves while its `gate` stays high (a glide, or a mono source playing legato), its output voice's `pitch` follows, with no new note and no retrigger. Only a rising edge on `gate` is a new note. *Why:* this is what "follows the input voice while the note sounds" means, and it keeps a glide smooth.
- **A stolen note stays silent.** When a note's output voice is stolen, the note does not come back while its input gate is still high. Its note-off later changes nothing. Its input voice plays again on its next rising edge. *Why:* a returning note would sound like a new note the player did not play.
- **How many input voices can play.** The number of input voices is the largest width among the five note inputs, `pitch`, `gate`, `velocity`, `pressure`, and `timbre`, as rule 4 takes the largest voice count for a copied module. `level` does not count, because it is indexed by output voice. The input count does not have to match the assigner's own room. Inside it, rule 6 applies: a mono cable feeds every input voice, and a narrower one pads with its default. So:
  - a mono `pitch` and a mono `gate` give one note on each rising edge, on rotating voices;
  - a 4-voice `pitch` bundle with a mono `gate` gives a 4-note chord on each edge, as the same two cables into an oscillator give 4 voices;
  - with no cable on `gate`, every input voice reads its default of 0, so nothing plays;
  - an input with more voices than the assigner steals by the mode.

  *Why the largest width:* it is the rule every other module follows, so the same two cables mean the same number of notes wherever they go. Input voices past that width do not exist, so a mono patch never becomes 16 notes on one edge.
- **Unison shares the eight voices.** At `unison` 4 two notes sound at once. At `unison` 3, two notes sound together (6 voices), and a third steals by the mode; the 2 voices left over stay free. *Why:* the allocator takes whole groups (see [Allocator interface](#allocator-interface-implemented-673)), so a note is never split.
- **`level` is by output voice.** For Quietest, voice *k* of `level` is the loudness of output voice *k*: the player patches it back from the envelopes after the module. With no cable on `level`, Quietest acts as Poly (rule 20), even though `level` has a default of 0. *Why:* the module steals output voices, so it needs their loudness, not that of its input.
- **In Legato and Retrigger,** the module is a mono source with last-note priority across its input voices (rule 20). Releasing the newest note returns to the one held before it, without a retrigger, as on Note input.
- **`unison` is hidden where it does nothing** (ADR-0030). It shows in Poly and Quietest and hides in Legato and Retrigger. *Why:* one voice cannot take two voices, so the control would do nothing there.
- **The `gate` lamp,** beside the `gate` jack, is lit while any output voice is high, with the words "Lit while a note is held." *Why "note":* the notes can come from any source, not only a keyboard. *Why the light:* the player can see at a glance why nothing plays: no cable on `gate`, or a stolen note.
- **Words the player reads** (descriptor labels and descriptions, ADR-0016; they can be reworded later):

  | Item | Description |
  |---|---|
  | Module | Gives notes from any source to this module's own voices, with unison. |
  | `gate` input | Each rising edge starts a note on this input voice. Nothing plays without a cable here. |
  | `level` input | The loudness of each output voice, patched back from its envelope, for Quietest stealing. |
  | `gate` output | High while this voice holds a note. |
  | `unison` | How many voices each note plays. |
  | `gate` light | Lit while a note is held. |

How it is built (technical design, 2026-11-15, [#676](https://github.com/brylie/LoomDSP/issues/676)):

- **Where.** `ASSIGN: ModuleDescriptor` and its `Assign` state live in `crates/kudelma-modules/src/voice.rs`, beside Merge, Split, and Spread, and the registry lists it with them (`crates/kudelma-modules/src/lib.rs`). Every port and parameter index is an associated constant from `ASSIGN.input_index`, `output_index`, and `param_index`, named `PITCH_IN`, `GATE_IN`, and so on, and `PITCH_OUT`, `GATE_OUT`, and so on.
- **Ports.** Every port is `Channels::Voices`, `PortRange` as on Note input's matching output:

  | Port | Signal | Default | Range |
  |---|---|---|---|
  | in `pitch` | Pitch | 0 | Signal |
  | in `gate` | Gate | 0 | Signal |
  | in `velocity` | Modulation | 1 | Span 0 to 1 |
  | in `pressure`, `timbre` | Modulation | 0 | Span 0 to 1 |
  | in `level` | Modulation | 0 | Signal |
  | out `pitch` | Pitch | 0 | Signal |
  | out `gate` | Gate | 0 | Signal |
  | out `velocity`, `pressure`, `timbre` | Modulation | 0 | Span 0 to 1 |

  The registry accepts this: every input is `Voices` (rule 4), and the `Voices` outputs have a structural parameter, `mode`, that gives them their voices (the [structural edit rules](#structural-parameter-edits-implemented-672)). The width pass treats any module with a `Voices` port as one instance, so the assigner is never copied per voice or per side (rules 3 and 4). Its `Voices` outputs are mono by rule 5, so each output voice has one side.
- **Parameters.** `mode` is the same `ParamSpec` as Note input's: the four choices Poly, Quietest, Legato, Retrigger, default 0, with `.voices_per_choice(&[8, 8, 1, 1])` and `.shapes_graph()`. Both modules build it from one shared `const fn` in `kudelma-modules`, with the stored-value-to-`kudelma_dsp::voice::Mode` mapping beside it, so the two sources cannot drift. `unison` is a `ParamSpec` built with `.integer()`, 1 to 4, default 1. It does not shape the graph, so it can be modulated. The module reads it per frame with `Param::map_or`, and both that value and the one `set_param` gives become a count with `v.round().clamp(1.0, 4.0)`, with NaN taken as the default of 1 before the cast. *Why the NaN case:* `NaN.round().clamp(..)` is still NaN, and the cast to `usize` would quietly give 0. The engine never sends NaN (it fills a modulated value through `ParamSpec::denormalize`), but a direct `set_param` can. A whole-number parameter has no glide, so `param_glide` is the trait default.
- **Panel.** The cells, then one row: the `mode` select list and the `unison` number, and the `gate` lamp beside the `gate` jack, which takes no panel room. The widgets are declared in that order, because the accessibility tree reads a tile's controls in the order of the list. When Unison hides, the row closes up, and the tile keeps its size ([panels.md](panels.md), principle 5).
- **`unison` hides by the mode.** It is declared with `.shown_when("mode", &[0, 1])` (Poly and Quietest).
- **The `gate` light.** A `DisplaySpec` named `gate`, as on Note input: label "Gate", "Lit while a note is held.", `DisplayKind::Gate`, `DisplayRange::UNIT`. `Module::displays` writes 1 when any voice's gate was high at any frame of the block and 0 otherwise, as Note input does, so a note shorter than a block still lights it ([telemetry, Gate values](telemetry.md#gate-values)).
- **Its room.** The module reads its capacity from `io.output_width(PITCH_OUT).voices` at the start of each call, never from the `mode` value that `set_param` gives (structural edit rules). The compiler sets that width from the parameter (`crates/kudelma-core/src/width.rs`, `outputs`), and a Mode edit reaches the module as a schedule swap. So the module has no code of its own for its room: it calls `Allocator::configure(capacity, mode, unison)` once per frame, as Note input does, and the allocator keeps or forgets notes as [its interface](#allocator-interface-implemented-673) says. A note on a voice that goes is forgotten (rule 15). Its input voice stays silent until its next rising edge, as for a stolen note.
- **How many input voices.** Once per call the module reads `n`, the largest `io.input_width(port).voices` over `PITCH_IN`, `GATE_IN`, `VELOCITY_IN`, `PRESSURE_IN`, and `TIMBRE_IN`, not `LEVEL_IN` ("How many input voices can play" above, rule 4). An unpatched input has width 1, so it never widens `n`. Only input voices `0..n` are read. *Why the bound comes first:* `PortIo::voice_input` gives voice 0 of a one-voice cable for every voice index, as rule 6 does for copies. Reading all 16 input voices of a mono pitch and gate would see 16 rising edges on one frame. Inside `0..n`, `voice_input` gives rule 6 with no extra code: a one-voice cable feeds every input voice, and an input voice past a narrower bundle reads the port's normal. So a 4-voice `pitch` with a mono `gate` gives 4 rising edges on one frame, a chord; a mono `pitch` and `gate` give one; and with no `gate` cable every input voice reads 0, so nothing plays.
- **Stereo inputs.** The outputs are mono, so each input voice reads one value from its sides, by the stereo downmix of its signal type ([stereo](stereo.md), rule 11): the maximum for `gate`, the mean for `pitch`, `velocity`, `pressure`, `timbre`, and `level`. One small helper reads a voice this way. Voice merge's `value` and Note input's `level` read already compute this mean, and they use the same helper, which keeps exactly `left * 0.5 + right * 0.5` (see Voice merge for why).
- **State,** all fixed-size, so nothing allocates after `new` (hard rule 1, `tests/no_alloc.rs`):
  - `allocator: kudelma_dsp::voice::Allocator`;
  - `high: [bool; 16]`, whether each input voice's gate was high on the last frame;
  - `last: [Values; 16]`, each input voice's latest finite `pitch`, `velocity`, `pressure`, and `timbre`, starting from the ports' declared defaults (read from `ASSIGN`, as Voice split reads its `DEFAULT`, never written as literals);
  - the stored `mode` and `unison` from `set_param`.
- **A note's identity** is `NoteId(v)` for input voice `v`, from 0 to 15. One input voice carries one gate, so it holds at most one note at a time. A gate cannot fall and rise on one frame, so the allocator's same-frame retrigger by identity never applies here.
- **Each frame,** in this order:
  1. Read the stored `mode` and `unison` (modulated or stored), and call `configure(capacity, mode, unison)`.
  2. Read `level` for output voices `0..capacity` into a `[f32; 16]`, and call `begin_frame(Some(&levels[..capacity]))` when `level` reads a cable (`!io.uses_default(LEVEL_IN)`, as Note input does), else `begin_frame(None)`, so Quietest acts as Poly. A mono `level` cable gives every output voice the same level, so Quietest then ties and falls back to the oldest by the allocator's tie rule. A narrower `level` bundle pads its missing voices with the default 0, which reads as quietest.
  3. Read each input voice's gate for `v` in `0..n`, with one `signal::GateReader` per input voice (high above 0.2, low again below 0.1; NaN is low; [ADR-0068](../adr/0068-gate-inputs-switch-with-hysteresis.md)). Compare with its state on the frame before to find the falls and the rises. On the first frame of a call, every `v` from `n` to 15 whose reader is high is a fall too, and its reader is set low, so when `n` shrinks (a narrower or removed cable on any of the five note inputs), the notes of the input voices it drops are released, not held for ever.
  4. Call `note_off(NoteId(v))` for every fall, in rising `v`.
  5. Call `note_on` for every rise, in rising `v`, with the input voice's values on this frame.
  6. Call `update_note` for every input voice whose gate is high, with its values on this frame. The allocator changes only voices that still hold that note, so a stolen note's input changes nothing (see "A stolen note stays silent" above).
  7. Write output voices `0..capacity` from `allocator.voices()`: `gate` 1 or 0; `pitch`, `velocity`, `pressure`, and `timbre` from the voice's last note. A voice that has never had a note writes what Note input writes for one (pitch -0.5, the rest 0), from one shared constant, so the two sources agree on an unused voice.

  *Why note-offs first:* the input voices of one frame have no order of arrival, so rule 26 does not order them. With the note-offs first, a note that ends frees its voice before a note that starts on the same frame looks for one. A full assigner then does not steal a held note while another is ending. The new note takes the freed voice with a one-sample low gate first, as the allocator does for any voice freed on its own frame (rule 21). *Why rising `v`:* it is deterministic and the same at every block size (hard rules 2 and 3).
- **Values a note takes.** Steps 5 and 6 take each value from `last[v]`, after updating it with this frame's value only when that value is finite. *Why:* a released voice holds its values until its next note (rule 24). A NaN on `pitch` at its note-off would otherwise stay on that output voice until the voice is reused, which breaks the harness rule that a module must not keep a non-finite input in its state ([module test harness](module-test-harness.md), rule 8). This is how Sample and hold treats a non-finite input. `level` needs no guard: the allocator reads a non-finite level as 0. A non-finite `gate` is low.
- **With one voice,** the allocator keeps its held list of up to 16 notes, so releasing the newest input voice returns to the one before it without a retrigger (rule 20). Step 6 then updates the returned note from its own input voice, velocity included. So a returned note plays at its own input velocity, not at the velocity of the last note-on as on Note input. *Why:* on this module every value follows the input voice the note came from ("A note is an input voice").
- **`unison` changes** apply from the next note-on; the voices a note already holds stay its own until it ends. The allocator takes whole groups, so at `unison` 3 two of the eight voices stay free.
- **`reset`** resets the allocator, clears `high`, and puts `last` back to the port defaults. It keeps `mode` and `unison`. **`copy_state_from`** uses `kudelma_core::copy_state`, as Note input and Voice merge do. The engine never copies this module, but the method keeps the harness's `check_copy_state` meaningful and follows the rule for every module with state. **`param_glide`** is the trait default (above).
- **The `level` loop.** Cabling the envelopes after the assigner back to its `level` closes a feedback loop through every module between, which then runs one sample at a time. The compiler inserts its one-sample delay by the same rule as for Note input, so it may land on another cable ([#733](https://github.com/brylie/LoomDSP/issues/733)).
- **Normals (ADR-0043).** No input is switched. An unpatched `velocity` reads 1, an unpatched `gate` reads 0, and an unpatched `level` makes Quietest act as Poly, which a cable of zeros also does by the tie rule. So `tests/normals.rs` checks every input with no exception.

How it is tested (technical design, 2026-11-15, [#676](https://github.com/brylie/LoomDSP/issues/676)):

- **The harness at a width.** `mode` sets the output width, `Harness::output_voices` sets a smaller one, so a test can fill the room with few notes, and `bundle_input` sets an input bundle (`crates/kudelma-test/src/lib.rs`, `output_layout`), so the module tests run through `check_block_sizes` at block sizes 1, 77, and 512 without an engine. `Render::voice_output` reads one output voice.
- **New file** `crates/kudelma-modules/tests/voice_assign.rs`, one test per open acceptance criterion: a mono gate and pitch into 8 voices (distinct output voices, tails that overlap); `unison` 2 (two voices rise together, both fall on the note-off, a pressure change on the input voice reaches both); a pitch glide with the gate held (pitch follows, gate stays high on every frame); two input voices on one pitch (two output voices high); 8 voices with `unison` 3 (two notes sound, a third steals by the mode, two voices stay free); Quietest with a `level` bundle in which the quietest voice is not the oldest, so Oldest would steal another voice, and with `level` unpatched; a mono gate into 8 voices (one rising output gate per input edge, never more), a 4-voice `pitch` with a mono `gate` (4 output gates rise on one edge), and 16 input voices into 4 output voices; a note stolen while its input gate stays high (silent until its input gate rises again). And for the behaviour above:
  - **Note-offs before note-ons.** At full capacity, on one frame, an input voice at a lower index rises while one at a higher index falls, and the falling note is not the oldest. The new note must take the ending note's voice, and the oldest note must keep sounding. Processed in one pass by rising index, the rise would come first and steal the oldest, so the test fails without the order.
  - **NaN does not stick.** NaN on an input voice's `pitch` on every frame up to and including its last high gate frame, then the gate falls and `pitch` is finite again. The released output voice's `pitch` must be finite after the fall, and equal to the last finite value before the NaN. Without the guard, step 6 writes the NaN on the last high frame and the released voice holds it. A NaN that ends before the fall would pass without the guard, because step 6 would overwrite it.
  - **`unison` from a direct `set_param`**: the conversion of a raw value is unit-tested in `crates/kudelma-modules/src/voice/tests.rs` (NaN gives 1, minus infinity 1, plus infinity 4), because the harness clamps a parameter before `set_param`. `tests/non_finite.rs` plays the clamped extremes end to end, with finite output.
  - **In Legato**, in `tests/voice_assign.rs`: a second note moves the pitch with no retrigger, and when it ends the earlier note returns at its own input velocity.

  Each test fails without the behaviour it names: for example, the mono-gate test with all 16 input voices read sees 8 output gates rise on the first edge.
- **Engine test for a shrinking input count** in `crates/kudelma-modules/tests/polyphony/voice_modules.rs`, because the harness keeps one bundle width for a whole render: an 8-voice `test.voices` source into `pitch` and `gate` with all 8 held, then the cables swapped for 4-voice ones. Output voices holding the notes of input voices 5 to 8 must fall on the swap frame, and the other four stay high.
- **Reference render** in `tests/reference/`: a mono pitch and gate stepping through 6 notes into 8 voices, so the overlap of release tails is in the file. The module joins the list in `every_dsp_module_has_a_reference_test` there.
- **Shared suites** pick it up from `kudelma_modules::ALL` and the registry with no edit: `tests/no_alloc.rs`, `tests/normals.rs`, `tests/param_glide.rs`, `tests/non_finite.rs`, `tests/panels.rs`, and the registry's descriptor and panel checks. `tests/no_alloc.rs` also has one engine case at `unison` 2, with Note input into it, a Mode edit, and more notes than voices, so stealing runs too.
- **App and screen reader** (`crates/kudelma-app/src/polysynth_tests.rs`, with the `Ui` harness): the assigner's tile shows `unison` in Poly and hides it in Legato; a screen reader finds its Mode and Unison controls and the Gate light by name. While `unison` is hidden, the tile's Unison control is not in the tree and Tab skips it, while the inspector row is named "Unison, Not used in Legato" ([panels](panels.md), rule 5).
- **Lists the build extends:** `crates/kudelma-modules/src/tests/lists/voice.rs` adds `("core.voice.assign", "mode")` to its choice widgets, `unison` to its number widgets, and `&["gate"]` to its display list.
- **Help page** `docs/modules/core.voice.assign.md` from `mise run help-pages`.

### Chord Parts (MT-VOICE-05)

`core.voice.parts`: sorts the notes of a bundle by pitch, lowest first, and gives each its own output. It reads a bundle as Voice split does, but by pitch, not by voice number. "Parts" is the arranger's word for the lines of a chord.

| | |
|---|---|
| Inputs | `pitch` (pitch, `Channels::Voices`, default 0), `gate` (gate, `Channels::Voices`, default 1) |
| Outputs | `part4`, `part4_gate`, `part3`, `part3_gate`, `part2`, `part2_gate`, `bass`, `bass_gate`: pitch and gate, one voice each |
| Parameters | none |
| Panel | The parts face, one cell a part, beside its two jacks. |

- **A voice counts while its `gate` is above 0.** With no cable in `gate`, every voice counts. A stereo gate counts by the larger of its two sides, as Voice merge reads it. *Why:* Chord's `gate` output goes there, and a keyboard's gate drops the notes that are not held.
- **The counted voices are sorted by pitch,** lowest first: the lowest is `bass`, the next `part2`, and so on. Two equal pitches keep the order of their voices, so a doubled note never swaps parts. A pitch that is not a finite number is no note. A stereo pitch is ranked by the mean of its sides, and each output keeps both sides.
- **Each part's gate** is the gate of its note's voice, so a velocity on the gate passes through.
- **A part with no note** keeps its last pitch, and its gate is 0. Before its first note it holds `pitch`'s default, 0. *Why keep the pitch:* an envelope's release then ends on the note it had, not on a jump to middle C.
- **More notes than parts:** the lowest four are given out, and the rest are not. The top note of a big chord is Voice merge's Highest.
- **Each frame is sorted on its own,** so a note that changes rank on a frame moves its part on that frame. The sort of at most 16 voices uses a fixed store and allocates nothing.
- **Four parts,** matching Chord's width and four-part writing. *Why not a setting:* the outputs would then change with it.
- **The outputs are declared from the top part down,** as the tile draws them, so Tab and a screen reader follow the picture. The bass is at the bottom, where it is in pitch.
- **State:** the four last pitches, handed over on a schedule swap. `reset` returns them to 0.

**The face** is the part cells, a form of the Voice lanes archetype ([module faces](module-faces.md#the-part-cells)): beside each part's two outputs, a cell filled in pitch orange with the note's name while the part holds a note, and the sunk slot while it does not. It reads the module's read-out: the notes held in all, and for each part whether it holds a note, its pitch, and its count of notes. The tile is 15 units wide, so every output's full label fits beside its cell.

### Note Join (MT-NOTE-09)

Two sources on one set of voices. It has [its own specification](note-join.md).

## Chords

A chord is not a value on a cable. On a cable it is V pitches in a bundle with their gates. Stored, it is a symbol: a root, a shape, and a voicing, in a chord lane of a pattern ([module data](module-data.md#chords)). The Chord module (MT-NOTE-02, M3) turns a symbol into pitches when the patch plays, against the patch scale when the root is a scale step or the shape follows the scale ([scale and tuning](scale-and-tuning.md)). Inversion and octave spread are Chord's parameters. A step that stores its own replaces the parameter while it plays, 0 too; a step that stores none follows it. *Why a symbol:* a step written as "the fifth chord of the scale" must follow a scale change (UC10, step 6), and only a symbol can. *Why pitches on the cable:* then a chord is nothing new to the rest of the patch.

## Three sources end to end

These check the model. Only the first is built in M2.

### A keyboard into an 8-voice synth (M2)

Note input (Poly) `pitch` → Saw `pitch` → Multimode Filter `in` → Amplifier `in` → Voice merge `in` (Sum) → Audio Out. Note input's `gate` goes to an Envelope's `gate`, whose `out` goes to the Amplifier's `level` input and to Note input's `level`. These are today's modules with today's ports; the `pitch`, `gate`, and `level` inputs are `Downmix`, which rule 3 leaves as it is.

The `level` cable closes a loop. The compiler inserts a one-sample delay and
reports it. The accepted [compilation rule](../adr/0002-graph-execution-and-feedback.md)
chooses the module with the fewest unresolved inputs and breaks a tie at the
lower module ID. In this loop, creating Note input first delays Envelope
`out` to Note input `level`. Creating Envelope first delays Note input
`gate` to Envelope `gate`. In both orders Note input raises its gate on the
note frame. The envelope starts one frame later when its gate cable carries
the delay. Both orders are checked at block sizes 1, 77, and 512 ([#733](https://github.com/brylie/LoomDSP/issues/733)).

The same tie rule covers ordinary feedback. It gives a stable result for a
saved patch and never changes it based on a module's name. A player who needs
the envelope to start on the note frame can place a Unit Delay on the level
cable. This loop runs one sample at a time, including the eight envelopes.
A local release benchmark at 48 kHz with 128-frame buffers measured
265.8 µs per block for the shipped patch and 360.3 µs for the Quietest patch
with the level loop. The two runs used eight held notes. The difference is
about 0.74 µs per frame for the variant. The reference-machine check remains
with [#643](https://github.com/brylie/LoomDSP/issues/643).
The shipped example leaves this cable out, so its chain has no loop
([the shipped example](#the-shipped-example)); the 8-mono-chains test keeps it,
with its delay on `level`.

1. The compiler finds a `Voices` output on Note input, so the Saw, Multimode Filter, Envelope, and Amplifier run as 8 copies each (rule 4), and Voice merge and Note input, which have `Voices` inputs, run as one.
2. Eight keys down: the allocator gives each a voice in the order the notes arrived. Each gate rises on its note's frame and each pitch holds. Velocity is output per voice too; this chain does not patch it, but a second Amplifier with `velocity` on its `level` input would scale each voice by it.
3. A ninth key: no voice is free. Poly steals the voice whose note started first; its gate is low on that frame and high on the next with the new pitch. Switching Mode to Quietest would steal the voice whose envelope has decayed furthest instead, because Note input reads all 8 levels in one instance.
4. A key up: its gate drops, the envelope releases, the voice holds its pitch, and the voice is free. The next key takes the voice free longest.
5. A mono LFO into the Multimode Filter's `cutoff` input: every copy reads it (rule 6). A Voice spread between Note input's `pitch` and the Saw's `pitch`: each copy adds its own detune.
6. Voice merge sums the 8 amplifiers' outputs into one audio cable into Audio Out.

#### The shipped example

`patch-library/patches/polysynth.ron` is this synth as an example patch ([#677](https://github.com/brylie/LoomDSP/issues/677)), and it is the first reference patch of NFR-PERF-01 ([Cost](#cost), rule 29). What the player finds when they open it:

- **The chain above, with two additions #677 asks for.** A **Voice Spread** sits on the pitch path, as in step 5, with a small detune: Random with the default seed, at `amount` 0.0003, about ±3.6 cents, a value the display shows exactly. *Why Random:* each voice drifts by its own small amount, as the voices of a polysynth do, rather than in an even fan. A **Phase** module sits before the Saw, so each voice's phase is a cable the player can see and re-patch, and the Saw plays from it instead of its own phase ([oscillators](oscillators.md)). **MIDI Note** is in Poly, and its `level` is left unpatched, because that cable closes a loop (above).
- **How to try Quietest.** The patch comment says how: cable the Envelope's `out` to MIDI Note's `level` and set Mode to Quietest. The status bar then shows "1 feedback loop, 1 automatic 1-sample delay (dashed)", and the dashed cable is the one from the Envelope to `level`.
- **A gentle filter sweep.** One mono LFO moves the Multimode Filter's `cutoff` on every voice, through a Depth and Offset that sets its depth to about ±0.5 octave. *Why the Depth and Offset:* an LFO straight into `cutoff` would sweep about ±10 octaves. The patch comment names the LFO rate, the depth, and the Multimode Filter's cutoff and resonance, so a player knows what to turn.
- **A front panel of 6 knobs in one row** ([#795](https://github.com/brylie/LoomDSP/issues/795), [the Panel pane](panels.md#the-panel-pane)): Detune, Cutoff and Resonance in a "Filter" frame, LFO rate and LFO depth in a "Sweep" frame, and Release. Detune is on 0 to 0.003 and LFO depth on 0 to 0.1, and both read as a percent of that range. These two ranges also limit the Amount knob on Voice Spread, the Factor knob on Scale, and MIDI on them ([values on the front panel](panels.md#values-on-the-front-panel)). *Why these:* they are what a player reaches for while playing. The rest stays on each module's own tile.
- **It shows what is polyphonic.** Hover text on an output port in the voice chain says `Polyphonic`; after **Voice Merge** the cable is one voice.
- **Eight held notes stay clean.** The Amplifier's gain leaves headroom for all 8 voices at their loudest, so a full chord peaks under -1 dBFS and is not pushed into the output limiter ([output safety](output-safety.md)). A test holds 8 notes for several seconds and checks the peak. The patch comment shows the arithmetic. A single note then plays well below full scale, as on most polysynths; the player can raise the Amplifier's gain when playing fewer notes. *Why 8:* the goal of this spec is to hold a chord and play over it, so the full count is the case to keep clean.
- **Chords need a source of several notes.** **Hold note** in the toolbar plays one note, and `kudelma render --note 60 --note 64 --note 67` plays the notes one after another, not together. To hear a chord, play a MIDI keyboard. With no hardware on macOS or Linux, run `kudelma midi-port "Kudelma Pad"`, before or after starting the app: the app connects to it on its own. Then type `on 60`, `on 64`, and `on 67`. On Windows, use a MIDI keyboard. The patch comment says so.
- **It loads in the app and in the CLI** (`kudelma check`, `kudelma render`) like every other example.

**Its reference render plays a chord.** Every other example patch plays one note in its reference render, which tests one voice. This one plays four notes, C, E, G, and B up from middle C (MIDI notes 60, 64, 67, and 71). They start on different frames inside one block and are released on different frames, so four voices sound at once and their release tails overlap. The other examples keep their one note, so their references do not change.

**Its benchmark prints a number on any machine.** `cargo bench -p kudelma-modules --bench engine` runs the example with 8 notes held, at 48 kHz and 128 frames, and prints one line beside criterion's own results, in this form:

```text
polysynth: 8 voices, 8 notes held, 48 kHz, 128 frames: T µs per block, P% of real time (budget 25%)
```

`T` is the mean time per block after a warm-up, and `P` is `T` as a share of the block's 2.67 ms. A second line for the Quietest variant, with the `level` cable, is printed too. A line reports and never fails, because the number depends on the machine. CI compiles the benchmark on every change but does not run it: shared runners are too noisy to judge time. The result on the reference machine is recorded by hand in `docs/benchmarks/`, with the machine named (model, CPU, and OS), the patch's module count, and its module runs per block. The check against the budget is on Manual QA: M2 ([#643](https://github.com/brylie/LoomDSP/issues/643)).

How it is built (technical design, 2026-11-14 and 2026-11-15, [#677](https://github.com/brylie/LoomDSP/issues/677)):

- **No `level` cable.** The cable from the Envelope's `out` to Note input's `level` closes a feedback loop that runs one sample at a time, with the eight envelopes in it ([the walk-through](#a-keyboard-into-an-8-voice-synth-m2)). Every cable is an edge of the graph (`successors` in `compile/steps.rs`), so the compiler cannot tell that Note input reads `level` only to choose a voice to steal. Which cable gets the inserted delay follows the module IDs, which is [#733](https://github.com/brylie/LoomDSP/issues/733). So the example leaves `level` unpatched and stays in Poly. A comment in the file says how to try Quietest (cable the Envelope's `out` to `level`, and set Mode to Quietest), that this costs more, and that the status bar will then report one feedback loop.
- **The patch.** Module IDs run from Note input (1) left to right. Voice spread is in Random mode with the default seed, at `amount` 0.0003 (about ±3.6 cents), saved with the range -0.01 to 0.01. It shows exactly with 4 decimals ([control ranges](control-ranges.md#showing-the-value)).
- **The filter sweep.** LFO `out` → Scale `in`, with `factor` 0.05 saved on the -0.1 to 0.1 range → Multimode Filter `cutoff`. The LFO's output spans -1 to 1, and the cutoff input is in pitch units (0.1 per octave), so a factor of 0.05 gives about ±0.5 octave around the knob's cutoff.
- **Headroom by arithmetic.** The Amplifier's `gain` is chosen so that 8 × saw peak × envelope peak × the Multimode Filter low-pass's peak gain at its resonance × `gain` ≤ 0.891 (-1 dBFS). The saw and the envelope peak at 1. The Multimode Filter's damping is `k = 2 × 100^(−resonance)` (`crates/kudelma-modules/src/filter.rs`), so `Q = 1/k`, and a second-order low-pass peaks at `Q / √(1 - 1/(4Q²))` when Q is above 1/√2, and at 1 below it. The patch comment shows the numbers. The estimate is not a bound: a resonant filter can ring past its peak gain on a saw's edge, and 8 detuned voices rarely line up. So a test holds it.
- **The headroom test** (`crates/kudelma-modules/tests/polyphony/examples.rs`). It loads the example with output safety Off, holds the benchmark's 8 notes for several seconds (at least one full LFO cycle after the envelopes reach sustain), and checks with `kudelma_analysis::peak` that both sides stay under 0.891. *Why Off:* the limiter would hide an overshoot, and the engine's final clip at 1 would hide a clip.
- **Reference notes.** `crates/kudelma-modules/tests/patches.rs` gets `fn notes(patch: &Path) -> &'static [Note]`: `CHORD` for `polysynth.ron`, `[NOTE]` for every other patch. `CHORD` starts notes 60, 64, 67, and 71 on frames 240, 243, 247, and 251, all inside the engine block from frame 128 to 255, and releases them on frames 4,800, 5,600, 6,400, and 7,200.
- **Compile-report test** (`crates/kudelma-modules/tests/polyphony/examples.rs`). The loaded example has no feedback loops, no skipped modules, and no stereo copies. Every output from Note input through the Amplifier is 8 voices, mono, and the outputs of Voice merge, the LFO, and the Depth and Offset are one mono voice. The variant with the `level` cable is already tested on `main`: `acceptance_synth_matches_eight_mono_chains` in `tests/polyphonic_midi.rs` builds it with Note input first and asserts the one loop, with the delay on the cable into `level`.
- **The benchmark.** `crates/kudelma-modules/benches/engine.rs` replaces `criterion_main!` with its own `main`: the criterion groups, then `polysynth_share()`, then `Criterion::default().configure_from_args().final_summary()`. That is the macro's body with one call added, which `harness = false` allows. `polysynth_share` runs only when the arguments hold `--bench`, hold neither `--list` nor `--test`, and hold either no name filter or one that matches `polysynth`, read the way criterion reads its own filter. So `cargo test --benches`, a listing, and `cargo bench -- modes` stay quick. It:
  - uses `EngineConfig::default()`: 48 kHz, 128 frames, and output safety at Low latency, as the app plays;
  - sends 8 note-ons on frame 0 (MIDI notes 48, 52, 55, 59, 60, 64, 67, and 71);
  - asserts that the compile report has no loops and 8 voices on Note input's `pitch`;
  - plays 375 blocks (1 s) to warm up, and asserts the output is not silent, so a broken patch cannot report a false low number;
  - times 3,750 blocks (10 s) with one `std::time::Instant` around the loop, with `black_box` on the output, and prints the line above;
  - does the same for the patch with the `level` cable and Mode at Quietest, asserting one loop, and prints a second line, `polysynth (Quietest, level loop): ...`.

  `polysynth.ron` also joins criterion's `patch` group, with the same 8 notes. The module doc comment's list of groups names both.

#### The large reference patch

`patch-library/patches/polysynth-large.ron`, shown to the player as **Layered polysynth (benchmark)**, is the second reference patch of NFR-PERF-01 ([#787](https://github.com/brylie/LoomDSP/issues/787)). It answers a different question from the polysynth: what a full instrument costs, not a minimal one. Agreed 2026-11-16:

- **About 100 modules in the patch file,** built from shipped modules. It is a realistic layered 8-voice synth, not 100 copies of one module, so the cost is spread across the kinds of modules a player uses. *Why count the file:* the polysynth's record counts modules in the patch (12), so the two numbers compare. The module runs per block are recorded beside it.
- **What is in it.**
  - Note input at 8 voices into a Voice assigner at 8 voices. This is there so the benchmark measures the assigner; it is not a pattern to copy, since Note input already gives each note its own voice.
  - Per voice, 64 modules: a vibrato Add on the pitch, then four sound layers (saw, pulse, triangle, and sine), each with its own phase, detune, filter, filter envelope, amplitude envelope, amplifier, and its own key-tracked LFO with a slew and a depth: a Phase 9 octaves below the note, cabled into the LFO's `phase`, which drives it in Free mode too ([ADR-0066](../adr/0066-a-patched-phase-cable-always-wins.md)). Then a layer mixer, the voice's own noise level, saturation (a drive and a clip), a final filter, and an output amplifier.
  - Shared, 33 modules: the two sources and the Voice merge, the noise source and its band-pass filter (each voice sets its own noise level), global LFOs and macros, the math for modulation, and a stereo effect chain after the merge (delays, diffusion, EQ, dynamics, and a wet and dry mix), then Audio Out and the Transport. Built as 97 modules, 554 module runs per block (the [benchmark record](../benchmarks/2026-11-16-polysynth-large.md)).
- **Its header** is in the polysynth's form, so a reader can find their way in a file of 100 modules. It says, in this order:
  - what the patch is for: the second reference patch of NFR-PERF-01, a full instrument measured against the budget;
  - how it is laid out: one chain per row, left to right in signal order, with module IDs in that order;
  - how to play it: a MIDI keyboard, or `kudelma midi-port` with no hardware, as for the polysynth;
  - what to turn: the knobs that change the sound most;
  - that Note input into a Voice assigner at 8 voices is there to measure the assigner, and is not a pattern to copy;
  - that the file is generated by `scripts/gen-polysynth-large.py`: to change it, edit the script and regenerate, rather than edit the file by hand;
  - which notes the benchmark holds;
  - how to run its benchmark.
- **It reads in signal order.** Each chain sits on its own row, left to right in the order the signal flows, and module IDs follow that order. *Why:* Tab and a screen reader's tile order then follow the sound, so a player who cannot see the canvas meets each chain from its source to its end.
- **It is a benchmark first.** The patch need not be a preset a player would choose, but it should sound like an instrument, so that a broken patch is easy to hear.
- **Its benchmark line** is printed by the same `cargo bench -p kudelma-modules --bench engine`, beside the polysynth's line and in the same format: mean time per block and percent of real time, with 8 notes held.
- **A result over budget is a finding.** If it costs more than 25% of a core on the reference machine, the benchmark record says so. The patch is not cut down to pass. *Why:* a trimmed patch would measure nothing new.
- **It loads in the app and in the CLI** (`kudelma check`, `kudelma render`) like every other example, and has a reference render.

How it is built (technical design, 2026-11-15, [#787](https://github.com/brylie/LoomDSP/issues/787)):

- **Widths.** Note input is in Poly, and its `pitch`, `gate`, `velocity`, `pressure`, and `timbre` go to the Voice assigner, also in Poly with `unison` 1. Every per-voice module sits after the assigner, so it runs as 8 copies. Nothing stereo reaches the voice chain: a stereo cable there would double every copy after it (rule 4, inside each voice). The stereo effect chain starts with a Stereo Join after the Voice merge. *Why Note input into the assigner:* the benchmark sends MIDI, and the new module is to be measured. With 8 notes held and no stealing, the assigner gives each input voice its own output voice.
- **No feedback loop.** Each echo is a Delay line mixed with the dry signal. No cable runs back into an earlier input. `kudelma check` then reports no feedback loops, and every module runs a block at a time. *Why:* a loop's cost depends on which cable gets the inserted delay ([#733](https://github.com/brylie/LoomDSP/issues/733)), and the polysynth's Quietest line already measures a loop. A loop would make this number measure that one choice.
- **No `level` cable** on either source, for the same reason as the polysynth's.
- **Module IDs** run in the order of the comment at the top of the file: Note input 1, Voice assigner 2, then the per-voice layers, then the shared modules. The benchmark and tests name modules by these IDs, as they do for the polysynth.
- **Headroom.** The patch's last Amplifier leaves the output under -1 dBFS with the benchmark's 8 notes held, measured rather than worked out: with this many layers, the polysynth's arithmetic would not be a bound. The headroom test of `tests/polyphony/examples.rs` runs on it too, with output safety Off.
- **Its benchmark line.** `crates/kudelma-modules/benches/engine.rs` gets `polysynth_large_share()`, called from `main` after `polysynth_share()`. It runs only when `runs("polysynth-large", &args)` is true, so `cargo bench -- polysynth` prints all three lines and `cargo bench -- polysynth-large` prints only this one. It loads the example with `EngineConfig::default()`, asserts that the compile report has no loops and that the Voice assigner's `pitch` is 8 voices, and calls `time_polysynth("polysynth-large", parts)`, which holds `POLYSYNTH_NOTES`, warms up, checks for sound, and prints:

  ```text
  polysynth-large: 8 voices, 8 notes held, 48 kHz, 128 frames: T µs per block, P% of real time (budget 25%)
  ```

  `polysynth-large.ron` also joins criterion's `patch` group, with `POLYSYNTH_NOTES`. The module doc comment names it.
- **Its reference render** comes from `crates/kudelma-modules/tests/patches.rs`, which already plays every example in `patch-library/patches`. `notes` gives `CHORD` for `polysynth-large.ron` too, so four voices sound in the reference. The file is `tests/reference/patches/polysynth-large.wav`, written with `KUDELMA_UPDATE_REFERENCES=1`. The render is bit-identical at buffer sizes 1, 77, 256, and 1,000, as for every example.
- **`kudelma check`** gets `check_passes_on_the_polysynth_large_example` in `crates/kudelma-cli/tests/check.rs`, beside the polysynth's: success, the module and cable counts the file has, "no feedback loops", nothing "not processed", no unknown module, and nothing on standard error.
- **Compile-report test** in `tests/polyphony/examples.rs`: no loops, nothing skipped, no stereo copies before the Voice merge, every output from the Voice assigner to the Voice merge 8 voices, and every output after it one voice.
- **The generator.** `scripts/gen-polysynth-large.py`, plain Python with no dependencies, writes the patch. It runs on the system's Python 3, and no check runs it. The RON header says the file is generated by that script, and that a change is made by editing the script and regenerating, so a breaking change during the early alpha does not mean hand-editing 100 modules. The committed RON is what the tests load. The build pull request confirms that the script reproduces the committed file byte for byte.
- **In the app** (`crates/kudelma-app/src/polysynth_tests.rs`): the patch opens with the `Ui` harness, and hover text on an output in its voice chain says "Polyphonic".
- **The record.** [`docs/benchmarks/2026-11-16-polysynth-large.md`](../benchmarks/2026-11-16-polysynth-large.md), in the polysynth record's form: the machine (model, CPU, OS), the build, the module count, the module runs per block, the benchmark lines printed for the polysynth and for this patch, and how far the load on the machine can be trusted. The module runs per block are counted from the compile report (modules times their voice count), not estimated.

### A chord sequencer into the same synth (M3)

The Chord Sequencer (MT-SEQ-07, `core.seq.chords`, which holds its own chord lane, [P2 modules](p2-modules.md#chord-sequencer-mt-seq-07)) replaces Note input. The synth is unchanged.

1. The Chord Sequencer is a source: it has `mode`, and a `Channels::Voices` output. On each step it reads the chord symbol from its own lane, resolves it to pitches against the patch scale, and strikes it, or with Hold shared notes On sends only the pitches that left and those that arrived (rule 23).
2. C major (C4 E4 G4) to A minor, with Voice leading and Hold shared notes on, voices A minor as C4 E4 A4: C and E stay. Their voices keep their gates high and their envelopes do not restart. G leaves, and A arrives and takes the voice free longest. Voice leading picks the inversion that keeps the shared notes in one octave ([Chord Sequencer](p2-modules.md#voice-leading)).
3. A 5-note chord into a count of 4 plays four notes; the fifth steals the oldest (rule 25).
4. A Strum between the Chord Sequencer and the synth is a note effect: it reads the bundle on `Channels::Voices` inputs and re-sends each note-on later by its offset through the same allocator, so it is a source too.
5. The last step written as a scale step: when a trigger switches the scale, the next step resolves to the new scale's pitches. Steps written by name with a fixed shape do not change.

#### Notes from building: Chord Sequencer

The Chord Sequencer (`core.seq.chords`, built as Chord) is the first source that plays more than one note from data of its own. It checks the model of [ADR-0038](../adr/0038-notes-travel-as-per-voice-signals.md) against a real use.

- **The model held.** Rule 23 works as written over one allocator: with Hold shared notes On, on each step Chord takes the difference between the pitches it holds and the new chord's, and sends only that. A pitch the two chords share keeps its voice and its gate. Nothing in the allocator had to change; The Chord Sequencer shares Voice assigner's `pitch` and `gate` outputs.
- **A note is its pitch.** Chord keys each note on the bits of its resolved pitch, so two chord notes that land on one pitch merge into one note, and a note that moves with a tuning change is a new note at the next step.
- **A stolen pitch needs care.** When a chord has more notes than voices, a held pitch can lose its voice. Chord still holds it, so with Hold shared notes On the next step does not strike it again, and it sounds at the next `gate` rise ([P2 modules](p2-modules.md#voices-and-the-other-inputs)).
- **A gate edge on the step's frame needs an order.** On one frame, the step entry chooses the chord and the gate edge sends the notes, so a rise strikes only the new chord and a fall sends no note-on ([P2 modules](p2-modules.md#reading)).

### A note cycle with overlapping notes (M3)

A Note cycle (MT-ARR-01, in Poly) into the synth.

1. The cycle reads its stored clip along its phase ([module data](module-data.md#notes)). A note whose start falls between two samples starts on the first sample at or after it (rule 27). Two notes that overlap take two voices; within one frame, ends of earlier notes come before starts, and ends of notes that start on this frame come after them (rule 26; [module data](module-data.md#notes) has the whole order).
2. Two notes of the same pitch that overlap: the second retriggers the first's voice (rule 22). A clip that wants both sounding uses a different pitch or a different cycle. *Why:* a keyboard cannot do it either, and one rule is better than a special case in the clip reader.
3. A note across the loop point: the clip reader sends no note-off and no note-on at the loop, so the voice keeps sounding.
4. Nine overlapping notes in an 8-voice cycle: the ninth steals by the mode, as on a keyboard.
5. Recording into the cycle, quantise, and overdub are OQ-15 and the arrangement spec; launching cycles in sync is the arrangement spec. Nothing here changes for them.

### MIDI out ([#510](https://github.com/brylie/LoomDSP/issues/510))

A MIDI note output module has `pitch`, `gate`, and `velocity` inputs on `Channels::Voices`. A rising edge on a voice's gate sends a note-on with that voice's pitch rounded to a MIDI note and its velocity; a falling edge sends the note-off. Its own spec comes with its issue.

## Acceptance criteria

Bundles and copies:

- [x] Given Note input at 8 voices into the chain of [the first source](#a-keyboard-into-an-8-voice-synth-m2), with today's descriptors unchanged, when 8 notes play, then the four modules run as 8 copies each, Voice merge runs as one, and the output is bit-identical to 8 mono chains fed one note each and summed (test). The test keeps the `level` cable, which runs Note input and the envelopes one sample at a time with the delay on `level`; the shipped example leaves the cable out.
- [x] Given a mono LFO into a modulation input of a copied module, then every copy reads the same values (test).
- [x] Given a 4-voice pitch and an 8-voice gate into one oscillator, then it runs as 8 copies and copies 5 to 8 read the pitch input's default (test).
- [x] Given a bundle into a `Downmix` or `Stereo` input, then the module runs per voice and no voice is averaged or dropped; given a stereo cable inside one voice into that `Downmix` input, then the stereo downmix of the two sides still applies (test).
- [x] Given a bundle into Audio Out, then the output is the sum of the voices on each side (test).
- [x] Given a one-voice sound and an instrument with 1, 2, 4, or 8 voices into a Mixer, then the output is one voice, the one-voice sound plays once, and every voice is heard; the Stereo Mixer and a Mixer on a stereo cable do the same on each side (`a_one_voice_sound_plays_once_beside_several_voices`, `the_stereo_mixer_adds_voices_on_both_sides`, `a_mixer_copied_per_side_adds_the_voices_of_each_side`).
- [x] Given such a mixer, when something after it reads several voices by a cable, an assignment, or a `Voices` port, then it runs per voice; another mixer after it does not count (`a_later_module_with_its_own_voices_keeps_them_apart`, `an_assignment_from_several_voices_keeps_them_apart`, `a_voice_merge_after_the_mixer_gets_every_voice`, `mixers_in_a_row_all_add_their_voices`).
- [x] Given moving sounds, then the mix is what a Voice Merge before the mixer gives, and is the same at every block size, also in a feedback loop (`moving_voices_add_on_their_own_frame_at_every_block_size`).
- [x] Given the built-in String model and Synth voice played by four voices, then the mixers inside them keep the voices apart (`the_built_in_instruments_keep_their_voices_apart`).
- [x] Given a feedback loop round a mixer, then it follows the mixer; given a one-voice cable plugged in and out while the instrument plays, then the output does not jump (`a_feedback_loop_follows_its_mixer`, `plugging_in_a_one_voice_sound_makes_no_jump`, `a_one_voice_sound_in_place_of_an_instrument_makes_no_jump`).
- [x] Given two sounds into an Add, a Crossfade, or a Sum, one with one voice and one with four, then the one-voice sound plays once, also through a second Add; given a control signal on either cable, then it runs per voice, and so does a blend after it; given a loop of blends, then what goes into the loop decides (`a_blend_of_sounds_adds_their_voices`, `a_blend_with_a_control_signal_keeps_the_voices_apart`, `blends_in_a_loop_add_voices_when_only_sounds_go_in`, and in a layered sub-patch `a_layer_plays_a_one_voice_member_once`).
- [x] Given a control cable in place of a sound on such a module while the instrument plays, and the sound back again, then the output does not jump (`a_blend_that_stops_or_starts_adding_makes_no_jump`).
- [x] Given a source with eight voices and no gate patched, when its pitch plays an Oscillator, its velocity sets an Amplifier, or its pitch moves a parameter, then the sound is what one voice plays, bit for bit, at block sizes 1, 77, and 512, also with the source in a feedback loop (`a_chain_that_nothing_ends_plays_as_one_voice_does`, `a_source_in_a_feedback_loop_names_its_newest_voice_on_its_frame`).
- [x] Given such a chain, when a gate is plugged in or out while notes are held, then it runs per voice or as one, with no click (`a_gate_takes_the_chain_apart`, `a_gate_plugged_in_or_out_makes_no_click`).
- [x] Every module with the role `Notes` names its newest voice on every frame (`every_source_names_its_newest_voice`).
- [x] Given a stereo source inside an 8-voice chain, then the chain runs as 16 copies, and each side of each voice is bit-identical to a mono chain fed that side (test).
- [x] Given a bundle through a feedback loop, then every module in the loop runs per voice, and the inserted delay has state per voice (test).
- [x] Given a patch with no source wider than one voice, then it compiles to the same schedule as before: the same operations, buffers, and instances (test).
- [x] **Engine:** Given a count raised from 4 to 8 while 4 voices run, then voices 1 to 4 keep their state and voices 5 to 8 start from reset; given a count lowered from 8 to 4, then four copies are returned to the control thread; neither allocates on the audio thread (`no_alloc` test).
- [x] Given a seeded module running as 8 voices, then no two voices play the same sequence (test).
- [x] Given a descriptor with `Voices` inputs and `Voices` outputs (Voice assigner), then the registry accepts it and the module runs as one instance with its outputs at the width its structural parameter gives; given `Downmix` on an output, then the registry rejects it, as it does today (test).
- [x] Given a port with an 8-voice cable, then its hover text says `8 voices` (`Ui` harness).

Allocation, at block sizes 1, 77, and 512 with scripted events:

Checked **Algorithm** items below are covered by `kudelma-dsp` tests. MIDI routing,
level cables, and Note input processing at these block sizes are covered by
`polyphonic_midi.rs`. Voice assigner criteria stay open.


- [x] Given 8 voices and a ninth note-on, then in Poly the voice whose note started first has its gate low on the note's frame and high on the next frame with the new pitch (reference test).
- [x] **Algorithm:** Given Quietest mode with `level` patched, then the voice with the lowest level is stolen; with `level` unconnected, the oldest (test).
- [x] Given one note at a time, then Legato keeps the gate high while any note is held and Retrigger drops it for one sample on each note (reference test).
- [x] **Algorithm:** Given a note-on for a note already sounding, then its voices retrigger and no other voice changes; given the same pitch on two MPE member channels, then it takes two voices (test).
- [x] Given Voice assigner with `unison` 2, then a note takes two voices together and its note-off releases both; given a pressure change on the input voice, then both output voices' `pressure` follow it (test).
- [x] Given Voice assigner with an input voice's `pitch` moving while its `gate` stays high, then its output voice's `pitch` follows and its `gate` does not retrigger (reference test).
- [x] Given Voice assigner with two input voices on the same pitch, both with gates high, then two output voices sound (test).
- [x] Given Voice assigner at 8 voices and `unison` 3, then two notes sound together and a third steals by the mode (test).
- [x] Given Voice assigner in Quietest with `level` patched, then the output voice with the lowest `level` is stolen, in a case where it is not the oldest; with `level` unconnected, the oldest (test).
- [x] Given a mono `pitch` and a mono `gate` into Voice assigner at 8 voices, then each rising edge starts one note, never more; given a 16-voice input into 4 voices, then notes steal by the mode (test).
- [x] Given a 4-voice `pitch` bundle and a mono `gate` into Voice assigner at 8 voices, then one rising edge starts 4 notes on 4 output voices; given no cable on `gate`, then nothing plays (test).
- [x] Given Voice assigner in Legato or Retrigger, then `unison` is hidden; in Poly or Quietest, it is shown (test).
- [x] Given Voice assigner with a note held, then its `gate` light is lit, and with every output voice low it is dark (test).
- [x] Given Voice assigner whose note was stolen while its input gate stays high, then that note does not sound again until its input gate rises again (test).
- [x] Given Voice assigner at full capacity with an input voice at a lower index rising on the same frame as one at a higher index falls, and the falling note not the oldest, then the new note takes the ending note's voice and the oldest note keeps sounding (test).
- [x] Given Voice assigner with 8 input voices held and its note inputs narrowed to 4 voices, then the notes of input voices 5 to 8 are released on the swap frame and the others keep sounding (engine test).
- [x] Given Voice assigner with NaN on an input voice's `pitch` up to and including its last high gate frame, then after the fall the released output voice's `pitch` is the last finite value (test, and `check_non_finite_recovery`).
- [x] Given Voice assigner with `unison` hidden, then its tile control leaves the accessibility tree and Tab skips it, while its inspector row is still read, named "Unison, Not used in Legato" ([panels](panels.md), rule 5) (`Ui` harness).
- [x] **Algorithm:** Given note-offs and note-ons for a chord change with one shared pitch, then the shared pitch's voice keeps its gate high across the change (test).
- [x] Given a note-on at frame `i`, then the gate rises at frame `i` at every block size (reference test).
- [x] **Algorithm:** Given a note-off, then the voice holds its pitch and velocity until its next note (test).
- [x] **Algorithm:** Given a note-on and a note-off on one frame, then a fresh voice has a one-sample gate on that frame; a stolen or retriggered voice has its low sample first, a one-sample gate on the next frame, then goes low (test).
- [x] **Algorithm:** Given the same events in the same order, then the same voices are chosen on every run (test).

Voice modules:

- [x] Voice merge: Sum and Average over 8 voices match the arithmetic; with gates, Average counts the held notes only and is the same on a cable of 2, 8, or 16 voices (`average_counts_the_held_notes`); Last, Lowest, and Highest follow the gates and change only on a gate edge; a one-voice input passes through in every mode (reference tests).
- [x] Voice split: `out1` to `out8` are voices `first` onward, and an output past the last voice holds the default (test).
- [x] Voice spread: Even gives the stack's offsets, Series gives 0 up to `amount`, and Random differs per voice and repeats per seed, each rendered at a voice past 1 with `Harness::voice`; one voice gives `out = in` bit for bit in each of Even, Series, and Random (reference tests).
- [x] Voice spread in Random: a cable with 8 voices in place of 4 leaves the offsets of voices 1 to 4 unchanged (test).
- [x] Voice spread Drift: at 0 every offset is bit for bit the fixed one; in Even and Series every offset at Drift 100% is bit for bit the one at 0 (`even_and_series_hold_their_places_at_every_drift`); a mode change while Random wanders steps only on its frame (`a_mode_change_steps_only_on_its_frame`); at Amount 0 the output is the input at any Drift, and with one voice bit for bit; each offset stays within its place plus or minus Drift and moves; two voices wander differently and a seed repeats its wander at every block size; the wander never steps; both sides of a stereo voice agree (`voice_spread.rs`: `the_offset_wanders_within_the_drift`, `each_voice_wanders_its_own_seeded_path`, `the_wander_never_steps`, `no_amount_or_one_voice_passes_the_input_at_every_drift`, `both_sides_of_a_voice_agree`).
- [x] Voice split: a modulated `first` moves the outputs on the sample; a stereo bundle gives stereo outputs (test).
- [x] Voice split: a mono cable gives `out1` only, `first` at 2 on a mono cable gives the default on every output, and `first` at 16 on a 16-voice bundle gives voice 16 on `out1` (test).
- [x] Chord Parts: C4, E4, G4 and Bb4 on voices 4, 2, 1 and 3 come out with C4 on `bass` and Bb4 on `part4` (test).
- [x] Chord Parts: a voice with its gate at 0 is left out and the parts above move down; a part with no note keeps its last pitch with its gate at 0; equal pitches keep their voice order; a NaN pitch is no note (test).
- [x] Chord Parts: a note that crosses another moves its part on that frame, and the output is the same at block sizes 1, 77 and 512 (test).
- [x] Voice spread: given one 8-voice source fed into both inputs of Stereo Join, so each voice is stereo with equal sides, into Voice spread in Random mode, which then runs as one copy per side of each voice, and then Voice split, then for each voice `out - in` is the same on the left and right sides, is not zero, and differs from the other voices' (engine test, ADR-0045).
- [x] Voice assigner: a mono gate and pitch into 8 voices gives overlapping release tails on distinct voices (reference test).
- [x] Voice merge `gate`: in Last, Lowest, and Highest it follows the chosen voice's gate, stays high with no retrigger when the choice moves between held voices, and is low when every voice is low; in Sum and Average it is the largest gate value; with `gate` unconnected it is 1 in every mode; a one-voice bundle passes its gate through (reference tests at block sizes 1, 77, and 512).
- [x] Voice merge: with NaN on voice 1 and finite values on voices 2 to 4, all playing, Lowest and Highest choose the right finite voice; with every playing voice non-finite, the lowest voice index is chosen and its value passes through (test at block sizes 1, 77, and 512).
- [x] Every example patch and test that uses Voice merge still loads after the `gate` output is added (test).
- [x] Voice merge with a stereo `in`: its `gate` output has two equal sides (test).
- [x] Note input in Legato gives the same output as a mono note input on every reference render of one (reference tests).
- [x] No module in the registry has a parameter named `voices`, and every source starts in Poly (`every_source_starts_in_poly_and_no_module_counts_voices`).
- [x] A released note fades under -140 dB and then the voice plays exact silence, and the next note is as loud as the first, in each kind of instrument that rests (`a_note_that_rang_out_ends`).
- [x] Over 24 notes, those after a rest start as loud as those of a voice that goes on running, within 5%, and still vary from one to the next (`a_note_after_a_rest_starts_as_after_silence`). So do those of a String Section with a full Lean (`a_section_leans_after_a_rest`), which counts the whole gap before it rests (`a_section_counts_the_gap_before_it_rests`).
- [x] An instrument that goes to rest and wakes plays the same bits at block sizes 1, 77, and 512 (`rest_is_the_same_at_every_block_size`).
- [x] An Arm wakes a bowed string, Breath follows its cable with no note, and the Vibraphone's motor turns on (`an_arm_wakes_a_bowed_string`, `breath_follows_its_cable_with_no_note`, `a_vibraphone_motor_turns_with_no_note`).
- [x] No tile, panel, or hover text shows a voice that has no note, or how many there could be (`the_spoken_line_names_the_held_notes`, `a_played_chord_shows_its_notes`, `the_polysynth_says_what_is_polyphonic`).
- [x] MIDI Note into an instrument into Audio Out, with nothing set, sounds all three notes of a chord (`a_chord_sounds_with_nothing_set`).
- [x] An arpeggio into a Harp: each note rings on until the ninth takes the voice that started first (`harp_notes_ring_on_until_the_ninth`).
- [x] A change of Mode goes in on one frame (`a_mode_change_goes_in_on_one_frame`).
- [x] Chord Parts gives the bass note after each note source (`chord_parts_finds_the_bass_after_each_source`).
- [x] A change of Mode is one undo step, from the control channel and through an exposed name (`a_mode_change_is_one_undo_step`, `an_exposed_mode_is_one_undo_step`).

The shipped example:

- [x] `patch-library/patches/polysynth.ron` opens in the app, where hover text on an output port in its voice chain says "Polyphonic", and a screen reader finds Voice Spread's `amount` and `mode` and Voice Merge's `mode` by name (`Ui` harness).
- [x] `kudelma check` passes on it (CLI test).
- [x] Its reference render of the four-note chord is bit-identical at buffer sizes 1, 77, 256, and 1,000 (reference test).
- [x] It compiles with no feedback loop and nothing skipped, with 8 voices from Note input through the Amplifier and one voice after Voice merge (test). The loop that the `level` cable would make is already tested on `main` (`tests/polyphonic_midi.rs`).
- [x] With 8 notes held for several seconds and output safety Off, its output peaks under -1 dBFS (test).
- [x] The benchmark prints the line above on any machine that runs it, and CI compiles it (bench).

The large reference patch:

- [x] `patch-library/patches/polysynth-large.ron` has about 100 modules, built from shipped modules, with a comment at its top that says what it is for and how it is laid out (review).
- [x] `kudelma check` passes on it (CLI test), and it has a reference render (reference test).
- [x] The engine benchmark prints a line for it beside the polysynth's, in the same format (bench).
- [x] It compiles with no feedback loop and nothing skipped, 8 voices from the Voice assigner to the Voice merge and one voice after it, and with 8 notes held and output safety Off it peaks under -1 dBFS (test).

Cost:

- [ ] `patch-library/patches/polysynth.ron`, with 8 notes held, runs within the NFR-PERF-01 budget on the reference machine, and the result is recorded in `docs/benchmarks/` with the machine named (benchmark; manual, on the machine, Manual QA: M2 [#643](https://github.com/brylie/LoomDSP/issues/643)).
- [x] Given MIDI Note with the pedal down, when a key is let go, its gate stays high until the pedal comes up, and falls on that frame (`crates/kudelma-modules/tests/sustain_pedal.rs`, `a_key_let_go_waits_until_the_pedal_comes_up`).
- [x] Controller 64 at 63 is up, at 64 down (`crates/kudelma-modules/tests/sustain_pedal.rs`, `sixty_four_and_up_is_down`).
- [x] A pedal on channel 2 does not hold a note on channel 1; with Channel set to 1, a pedal on channel 2 is still tracked for channel 2's notes (`crates/kudelma-modules/tests/sustain_pedal.rs`, `each_channel_has_its_own_pedal` and `each_input_has_its_own_pedal`).
- [x] A manager-channel pedal holds a member channel's note (`crates/kudelma-modules/tests/sustain_pedal.rs`, `a_manager_channel_acts_on_its_members`).
- [x] A key played again while it waits retriggers the same voice (`crates/kudelma-modules/tests/sustain_pedal.rs`, `a_key_played_again_while_it_waits_retriggers_its_voice`).
- [x] 120 ends the waiting notes; 123 with the pedal down keeps them; 121 ends them (`crates/kudelma-modules/tests/sustain_pedal.rs`, `all_sound_off_ends_every_note_of_its_channel`, `all_notes_off_lets_go_of_the_keys` and `reset_all_controllers_lifts_the_pedal`).
- [x] A device that goes away with the pedal down on every channel leaves no gate high, and sends 16 pedal ups (the list full) (`crates/kudelma-modules/tests/midi_inputs.rs`, `removing_an_input_lifts_its_pedal` and `removing_an_input_lifts_the_pedal_on_every_channel`; the full list on the audio thread in `crates/kudelma-modules/tests/no_alloc.rs`).
- [x] Panic with the pedal down leaves no gate high (`crates/kudelma-modules/src/midi/tests.rs`, `a_reset_lifts_the_pedal`).
- [x] Turning Sustain pedal off while notes wait ends them (`crates/kudelma-modules/tests/sustain_pedal.rs`, `turning_the_setting_off_ends_the_waiting_notes`; by an edit, `crates/kudelma-modules/tests/midi_inputs.rs`, `turning_the_pedal_off_by_an_edit_ends_the_waiting_note`).
- [x] Pedal down, 40 short keys: each one starts, and no gate stays high after the pedal comes up, with room for 1 note in Legato and Retrigger, for 4 in Poly and Quietest, and for 16 in Poly (`crates/kudelma-modules/tests/sustain_pedal.rs`, `a_long_run_with_the_pedal_down_plays_every_key`).
- [x] An edit while the pedal holds a note keeps the pedal and the note, and the pedal coming up ends it (`crates/kudelma-modules/tests/midi_inputs.rs`, `an_edit_keeps_the_pedal_and_its_waiting_notes`).
- [x] A waiting note follows the channel's bend and keeps its pressure; on an MPE member channel it stops following when a new note starts there (`crates/kudelma-modules/tests/sustain_pedal.rs`, `a_waiting_note_follows_bend_and_keeps_its_pressure` and `a_waiting_member_note_stops_following_a_new_note_on_its_channel`).
- [ ] Played with a real keyboard and sustain pedal: notes wait and end as on a piano (manual).
- [x] A stolen waiting note: the pedal coming up does not end the note that took its voice (`crates/kudelma-modules/tests/sustain_pedal.rs`, `a_stolen_waiting_note_does_not_end_its_thief`).
- [x] 120, 121 and 123 on an MPE manager channel act on its member channels (`crates/kudelma-modules/tests/sustain_pedal.rs`, `a_manager_channel_acts_on_its_members` and `notes_off_and_reset_on_a_manager_channel_reach_its_members`).
- [x] Note Hold's reference renders do not change (`crates/kudelma-modules/tests/reference/note_hold.wav`, unchanged, and `crates/kudelma-modules/tests/note_hold.rs`).
- [x] `patch-library/patches/polysynth-large.ron`, with 8 notes held, is measured on the reference machine and the result is recorded in `docs/benchmarks/` with the machine named, the module count, and the module runs per block, whether or not it is within the budget (benchmark; recorded in [`docs/benchmarks/2026-11-16-polysynth-large.md`](../benchmarks/2026-11-16-polysynth-large.md); a person's budget check stays on Manual QA: M2 [#643](https://github.com/brylie/LoomDSP/issues/643)).

## Out of scope

- **Event cables.** Decided against in ADR-0038. A later ADR can add them beside bundles.
- **SIMD across voices** (NFR-PERF-03). A later engine optimisation; the rules here do not change for it.
- **Release velocity**, and per-note expression stored in clips (a later addition to [notes](module-data.md#notes)).
- **The M3 sources:** the note cycle (MT-ARR-01), Strum, Arpeggiator, and the other note effects. They are followed above only to check the model. The note cycle has [its own specification](note-cycle.md). Each gets its ports and parameters in its own spec, on these rules; the note effects are in [Note effects and players](note-effects.md). Chord and the chord sequencer have theirs in [P2 modules](p2-modules.md#chord-sequencer-mt-seq-07).
- **Recording notes** (OQ-15) and **launching cycles** ([arrangement](arrangement.md)).
- **MIDI out** beyond the sketch above ([#510](https://github.com/brylie/LoomDSP/issues/510)).
- **Retuning MIDI notes to the tuning** ([scale and tuning](scale-and-tuning.md#out-of-scope)).
- **A voice count on a patch or sub-patch.** FR-VOICE-01 is met by the count on the source (rule 12).
- **A playable keyboard** (MT-UI-04): a source like Note input, specified with its widget.
- **A voice's MIDI channel as a signal.** Note input does not output it, so [Note filter](note-effects.md#note-filter-mt-note-07) does not route by channel: one Note input per channel does.

## Allocator interface (implemented, #673)

- `voice::Allocator` owns 16 fixed slots and a 16-note mono held list. Call
  `begin_frame` once per sample, apply events in arrival order, then read `voices`.
  There is no block clock or MIDI dependency. `NoteId` is an opaque caller key.
- `voices_for` finds the held voices of a note; `update_note` changes their pitch
  and expression without changing gates or order. A Voice assigner can call it
  every sample. Released voices hold their last values.
- `configure` changes capacity, mode, and unison. Capacity is clamped to 1 to 16;
  unison is clamped to 1 to capacity. New voices start silent; removed voices
  forget their notes. Reducing to one voice remembers only its surviving note.
- Invalid modes have a runtime fallback, without rewriting the stored mode:
  Oldest and Quietest at one voice act as Legato; Legato and Retrigger above one
  act as Oldest. A later capacity change resolves the stored mode again.
- A return to a held mono key does not retrigger: it is caused by a note-off, not
  a new note-on. Its pitch returns and its gate carries on. Velocity holds the
  last note-on's value, preserving the original mono Note input behavior.
- Unison takes whole groups. If capacity is not divisible by group size, stealing
  releases whole note groups until a new group fits. Any remainder stays free.
  Quietest compares the maximum level of each group's held voices. Ties use
  oldest start order, then lowest voice index. Non-finite levels read as zero;
  a short level slice is padded with zero. Without levels, Quietest is Oldest.
- A different note taking a voice freed on this same frame retriggers it:
  its gate is low on frame f and high from f+1. A gate that was high on the
  previous frame also needs a low output sample before the voice can restart.
  Otherwise an off followed by an on can leave the emitted gate high throughout,
  so the envelope never sees a rising edge. Shared chord notes keep their gates.
- A stolen or retriggered note that also ends on frame f keeps its required
  low sample on f, gives a one-sample high gate on f+1, then stays low from f+2.
  A fresh voice still gives its on/off pulse on f itself. A later note-on on a
  different voice does not cancel either pulse. These timing cases are explicit
  exceptions to rule 24's immediate gate drop, as the fresh pulse in rule 26 is.
- Notes begun or released on one frame are ordered by a serial number; free
  voices use release order, then voice index. Timing and order counters saturate
  instead of wrapping. At 48 kHz the frame counter lasts over 12 million years.
- The keyboard, chord-change, and scripted note-cycle cases are covered by
  algorithm tests. Replays in chunks of 1, 77, and 512 check deterministic event
  order; the allocator has no block API. Block-size invariance and reference
  renders are tested in the source modules when those modules exist.

## Open points

- **Lockstep copies for SIMD.** Whether the schedule format needs a per-voice stride for NFR-PERF-03, or the optimisation can stay inside the engine. Not before M2's exit criterion is measured.
- **Any-type ports fade by their declared type.** Voice merge declares `in` as Audio, and Voice split and Voice spread declare Audio and Modulation, so a gate cable re-patched into them ramps for 5 ms, as one into Selector does. The rule for the editor's mixers (a cable fades by what it carries past them, [live patching](live-patching.md), rule 9) could extend to these modules.
