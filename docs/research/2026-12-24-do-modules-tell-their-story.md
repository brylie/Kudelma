# Do the Modules Tell Their Story?

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-24, at commit `9e9207c55`.
- **Question:** does each module show what it does, what is set, what is happening now, and what a change will do? Does it belong, and does its name say its job?
- **Follows:** [Module audit](2026-12-06-module-audit.md) and [Built-in copies audit](2026-12-12-built-in-copies-audit.md).
- **Answer:** 63 of the 157 modules tell their story today. 26 tell part of it. 41 have an agreed picture that is not drawn yet. 27 have no plan that fits. A handful of names and three possible merges should be settled before 0.1.

Do not update this snapshot later; write a new one. Nothing here is decided. Each proposal needs Brylie's yes, and each new look needs the module designer first.

## Method

The app drew a sheet of every module: at rest, driven by test signals, at each end of its controls, and in each choice. Eight passes, one per family, compared each sheet with the module's help page and specification. The reader in mind is a musician who is new to the ideas. Brylie looked at several modules at the same time, by voice. Those comments have [a section of their own](#brylies-comments-and-what-they-suggest), kept apart from the proposals.

Four words sort the modules:

| Word | Meaning | Modules |
|---|---|---|
| **Tells it** | The picture, or the plain tile, is enough. Small fixes may remain. | 63 |
| **In part** | There is a picture, but it hides a setting, hides the present, or cannot be dragged where a player would try. | 26 |
| **Planned** | [Module faces](../design/module-faces.md) or the module's own spec gives it a picture that is not drawn ([#951](https://github.com/brylie/LoomDSP/issues/951)). | 41 |
| **No fitting plan** | No picture is planned, or the planned one would not explain the module. | 27 |

The yardsticks are the Drive's curve, which bends as you turn Drive, and the Multi-Lane Sequencer. In the sequencer the picture is the data: you press and drag the steps themselves, and the step playing now is marked in the same place.

## Faults to fix first

These mislead a player today. Each was seen on a sheet, in the code, or in a render.

1. **Envelope: Attack cannot be dragged at the defaults.** Hold is 0, so its point lies on Attack's, and the later one wins. Dragging Attack sets Hold to 200 ms.
2. **Mute: the button looks off while a cable is in the gate.** The button's setting is then ignored, so the tile cannot say whether the sound is muted.
3. **Ring Modulator: its picture becomes a solid block.** A 2 second trace is too long to show a sound wave. Bit Reducer and Subharmonic are to get the same picture, so change that plan first.
4. **Pendulum shows a speck, and Escape-Time Fractal a few short lines.** Neither sets how long its trail is. Attractor does, and its picture is good. This is probably a small fix.
5. **State Machine: a lamp stands beside "Event 2" but means "state 2".**
6. **Ladder: the help page is wrong.** It says that the filter becomes an oscillator "with nothing at the input". See the test below.
7. **Segment Envelope: its points are white, not orange.** White means "now" everywhere else.

### Test: can the filters sing on their own?

Brylie asked. Each filter had its cutoff at 440 Hz and its resonance at 1, and ran for 10 seconds.

| Filter | After a short sound | From silence |
|---|---|---|
| Ladder, 24 dB | Sings at 440 Hz, steady | Silent |
| Ladder, 18 dB | Sings at 764 Hz, steady | Silent |
| Ladder, 12 dB | Fades | Silent |
| SVF | Fades | Silent |

On the 24 dB slope it fades at resonance 0.94 and sings at 0.96. Two ways forward: correct the help page, or add a tiny, seeded signal inside the loop so that it starts by itself. The second is what players expect, but the newer filters promise silence out for silence in ([filters](../design/filters.md), rule 6), so it needs a decision.

## Findings that cross families

1. **Many pictures cannot be held.** The curve, band, or ring moves with its knob, but a player who grabs it finds nothing. Examples: Drive, Remap, Random, Euclidean Rhythm, Phase Split.
2. **Nothing happens on many tiles when sound plays.** On Phaser, Drive, Phase Warp, Bounce, and most note effects, the driven tile matches the resting one except at the jacks. Audio Out is the plainest case.
3. **A picture is often of a moment, not of the rule.** Phase Scale and Phase Reset at rest look the same. The Phase Mirror's hand does not say that it turns back.
4. **A player cannot tell a part from a finished effect.** One-Pole, All-Pass Stage, and Delay Line are parts to build with. Ladder, Delay, and Phaser are finished. They share icons and categories. A "building block" mark in the browser, and a first sentence that says so, would settle it without new categories.
5. **The header's icon stands for the family, not the module.** A low-pass curve heads Delay, Reverb, and Drive. An envelope heads Pendulum. Each module already has an icon of its own for pictures of patches ([Module icons](../design/visual-system.md#module-icons)), so the header could show that one. Today's rule keeps the family icon there, so this is a question for Brylie.
6. **Five note effects can share one picture:** a note or a chord goes in, and its notes come out. Hold draws a longer bar, Strum a staircase, Repeat fading echoes.

## Brylie's comments, and what they suggest

The left column sums up what Brylie said, on a voice call that was transcribed by software. The right column is this audit's proposal. Brylie has not agreed to the right column.

| Module | Brylie said | Proposal |
|---|---|---|
| All-Pass, All-Pass Stage | There are two. "First order" means nothing to a newcomer, and the Stage shows nothing. | All-Pass smears a sound in time, as in a reverb. The Stage turns the phase around one frequency, as in a phaser. Rename the first. Give the second a phase line that reaches half a cycle for First and a whole cycle for Second. |
| Biquad | A grid of numbers that does not say how they affect the sound. | Its curve beside a circle with two kinds of point to drag. Keep the numbers for people who have a recipe. If that is not worth building, question the module. |
| Delay, Delay Line | They seem to do similar things. | Keep both. Delay Line is one repeat with a Time jack and no feedback or Mix, a part to build with. Delay is the finished effect. Name them apart. |
| Filter Bank | It shows nothing, only knobs and a select list. | A row of peaks. Frequency slides them, Spacing spreads them, Resonance sharpens them, Bands adds more. |
| Hilbert Pair | It could use a picture, and its text is dense. It seems interesting and somewhat important. | A dot going round a circle. One output moves it sideways, the other up and down, and the circle's size is the envelope. |
| Ladder, SVF | They look the same. Can they sing on their own? | Mark where Ladder starts to sing. Show all four of SVF's curves from the start, not only the ones with a cable. |
| One-Pole | It is a building block. | Say so. It splits a sound in two, and smooths control signals down to 1 Hz. Slope Filter has a 6 dB setting too, but gives one half at a time and stops at 20 Hz. |
| Low-Pass Gate | It sounds interesting, but has no picture of its values. | The filter curve, which rises and stretches as the gate opens, so level and brightness move together. It needs a new display value. |
| Phaser | It does not show phase shifting. | The notches the spec plans, with a phase line above them on the same axis. Each notch sits under a place where the copy is opposite the original. |
| Reverb | It looks fairly good. The dashed and solid lines are not clear. | The dashed line is the ten early reflections that stand too close to draw apart, merged into one. It looks like a second curve. Draw short stems, and name the parts on hover. |
| Drive | It is a good example. | Let the curve itself be dragged, and mark how far the sound reaches. |
| Logic | It probably needs only two inputs. | Two inputs, and a gate lane for each above the result. No library patch or help example uses more than two. One input must still work alone, for Not. To join more, chain modules, with Invert only on the last. Two of our tests join four gates and would need three modules. |
| Shift Register | The Clock jack should perhaps say Trigger, because any trigger can shift it. | Trigger, for this module and for the four others that move one step on each pulse: Counter, Selector, Distributor, and Scale and Tuning. Clock stays where a module takes its timing from the pulses, such as Clock Divide, Clock to Phase, and the sequencers in Clock mode. |
| Brownian | It has no display, and would be a good one to have it. | A particle between two walls with its path behind it, over about 20 seconds. At the default speed it needs about 10 seconds to cross, so the time trace's 2 seconds are too short. |
| Curve | Could a drag on the middle of the line make it a smooth curve, through many points and with no Bezier handles? | A drag on the line bends that section today, but nothing says so. Light the section under the pointer, show a handle at its middle, and say it in the hover text. Then let each point be a corner or smooth. A smooth point takes its slope from its neighbours, and the line stays within 0 to 1. Segment Envelope and the automation lanes should follow the same rule. |
| Fractal Noise | It needs a display. | A mountain outline with a white dot at now, and the slow first layer faint behind it. More layers roughen the outline. Rate squeezes or spreads the hills, and a drag on a hill could set it. The seed fixes the curve in advance, so the picture can show what comes next, with nothing playing. The width follows Rate, so a few hills always show. |

## Does it belong?

**Three possible merges**, each a question for Brylie:

| Now | Could be | For | Against |
|---|---|---|---|
| Sine, Saw, Triangle, Pulse | One Oscillator with a Shape list | Same ports. Pulse adds only Width. The LFO already works this way. Changing a wave now seems to mean a new module and new cables. | [ADR-0017](../adr/0017-primitives-traits-and-abstractions.md) keeps the built modules apart, so it needs a new ADR. Many patches change. A shape change in the middle of a note must not click. |
| Phase Mirror, Phase Reverse | One module with a choice of two | Same ports, no settings, same tile. | Two patches name Reverse. The choice names must be clear. |
| Constant, Level Constant | Constant with a dB unit | Same ports and tile. No library patch uses Level Constant, and one patch elsewhere in the repository does. | The December module audit advised keeping it, and [ADR-0076](../adr/0076-level-names-saved-values-and-parameter-jacks.md) names it as its own case. |

**Two to question:** Biquad, as above, and the All-pass choice in Slope Filter, which cuts nothing and repeats All-Pass Stage.

**Pairs that look alike but should stay apart:** Mixer and Stereo Mixer, Drive and Shaper, Scale and Remap, Bars and Bells and Modal Resonator, Bowed String and String Section, Envelope and Function Generator, Fractal Noise and Brownian. Their pictures and first sentences must do the work.

**Chord** is already decided on a branch: one chord, with sequencing elsewhere (ADR-0082). The built module still sequences, and the ADR is not on `main`.

52 modules appear in none of the 80 library patches. That says where an example would help. It is not a reason to remove a module.

## Names

[ADR-0075](../adr/0075-one-set-of-rules-for-module-ids-categories-and-names.md) set the rules when there were about half as many modules. The rules still hold. What fails is the choice of words. The test used here: the name says the job to someone new, it agrees with the ID and the category, and the technical word stays in the description so that search finds it.

**Rename: the present name misleads.**

| Now | Proposal | Why |
|---|---|---|
| All-Pass | Diffuser | Clashes with All-Pass Stage. Says what it does. Moves to Effect. |
| Buffer Repeat | Stutter | "Buffer" is a programmer's word. |
| Delay Line | Simple Delay | "Line" is a textbook word. "Single Delay" would read like 1-Sample Delay. |
| Scale | Depth and Offset | Reads as a musical scale. |
| Phase Scale | Phase Ratio | Same clash. The ID is already `phase.ratio`. |
| Note Values | Notes to Gates | A note value is a length. It gives a gate for each note name, and the pattern matches Clock to Phase. "Held Notes" would read like Note Hold. Move to Note. |
| Note Filter | Note Split | It sends notes two ways and loses none. |
| Value Stack | Value Queue | It opens as a queue. |
| Number | Number Display | Reads as something to set. |
| Patch Input, Patch Output | Sub-patch Input, Sub-patch Output | Easy to take for Audio In and Audio Out. |
| Join, Split | Stereo Join, Stereo Split | Stand beside Voice Split and Phase Split. |
| Modal Resonator | Resonant Body | A textbook word. It is silent until struck or fed, so it should leave Oscillator. |
| Quantise to Clock | Quantise to Grid | By default it waits for the bar. |
| Phase | Phase Generator | Same word as its category and its ports. |
| Span Phase | Phase Span | Matches its siblings and its ID. |

**Consider: the present name needs a textbook.**

| Now | Proposal |
|---|---|
| SVF | Multimode Filter |
| One-Pole | Gentle Filter |
| Hilbert Pair | Quarter-Cycle Pair |
| Slew | Glide |
| Function Generator | Rise and Fall |
| Segment Envelope | Drawn Envelope |
| Iterated Map | Chaos Steps |
| Brownian | Wandering Particle |
| Voronoi Field | Drifting Cells |
| Automaton | Growing Pattern |
| Markov | Melody Chain |
| Shaper | Wave Shaper |

Every proposal was compared with all the present names and with the others. Two overlaps remain and look harmless: Glide is also a knob on four modules, and Rise and Fall are knobs on today's Slew.

**Ports and settings:** one spelling for Phaser's Centre and Formant's Center; Hilbert Pair's Real and Imaginary to 0° and 90°; Phaser's Phase jack to Sweep; Crossfade's Law to Curve; Memory's A and B to names that follow its mode; Repeat's Velocity to Fade; Clock to Trigger on Shift Register, Counter, Selector, Distributor, and Scale and Tuning.

If these are agreed, make them in one change with one ADR, using `scripts/rename_modules.py`. Merges come first, so that nothing is renamed and then removed.

## Settled rulings these proposals reopen

Agreeing to a proposal here means changing an earlier decision. Each needs a yes of its own.

| Proposal | Ruling today |
|---|---|
| Handles on Remap's four ends | They stay knobs ([module faces](../design/module-faces.md), the number line's handle table) |
| Scale's Factor drawn as a fan | Factor has no handle and "stretches the line". The fan alone adds no handle, but changes the Arithmetic board's picture. |
| Dragging a ring for Euclidean Rhythm, Phase Split, and Phase Scale | A handle edits only a continuous setting, and whole numbers wait for #951 |
| An arc to drag for Clock's Width | A ring drags only a shift or a rotation |
| Feedback on the All-Pass's second echo | Its picture was settled as open point 18 |
| A jump and a bounce on Phase Wrap and Fold | Its number line is Brylie's decision (G22). The proposal keeps the line and adds a mark. |
| New pictures for Hilbert Pair, Low-Pass Gate, Subharmonic, Bit Reducer, Bounce, and Fractal Noise | Each has the time trace, or has it as the plan |
| A curve for Function, bars for Value Stack | Function has the number line, Value Stack the event lanes |
| The module's own icon in the header | The header shows the family icon |
| One Oscillator | ADR-0017 keeps the built modules |
| Logic with two inputs | The M1 modules spec chose four, as a tile-size choice |
| A path over time for Brownian | It has the state space face as its plan |
| Smooth points on Curve | The curve data kind has one bend for each section and no kind of point ([panel widgets](../design/panel-widgets.md#curve)) |
| Constant with a dB unit | ADR-0076 names Level Constant as its own case |

## Suggested order

1. **The seven faults.** Small, and they mislead today.
2. **Merges and names,** before 0.1, because every later change then uses the final words.
3. **Audio Out's level meter.** It is in all 80 library patches and shows only a jack. [#505](https://github.com/brylie/LoomDSP/issues/505) plans an output meter in the stats bar and [#590](https://github.com/brylie/LoomDSP/issues/590) the limiter's activity, so plan the three together.
4. **The filters as one batch:** Slope Filter, Comb Filter, Filter Bank, Phaser, All-Pass Stage, Low-Pass Gate. They share the response curve, and the drawing code for most of the curves exists.
5. **Handles on pictures that exist:** Drive, Remap, Slew, Random, Euclidean Rhythm, Phase Split.
6. **One picture for the note effects,** then one for gates: Gate Shaper and Repeater.
7. **The physical ones:** Pendulum, Bounce, Cymbal. These gain the most delight for the work.
8. **Amplifier.** The most used of the level modules, but a taller tile changes every patch, so the designer should find the smallest useful picture first.

## Not checked

- **Motion and feel.** The sheets are still pictures. Nothing was dragged in the running app.
- **Sound,** except for the filter test above.
- **Screen reader output,** beyond the spoken line each sheet prints.
- **The help pages against the code.** They are taken as right, except where a finding says otherwise.
- **Cost.** No proposal here has an estimate. Several need a new display value, and handles on whole-number settings may need work in the shared handle code.
- **The module designer's board.** It holds mockups, a Phaser among them, and overhauls agreed on 2026-12-18 that this audit could not find. Compare every proposal with the board before starting it.

## Every module

IDs leave out `loom.`. "Patches" counts the library patches that use the module, out of 80. An empty direction means no change is proposed.

| Module | ID | Patches | Picture today | Direction |
|---|---|---|---|---|
| SVF | `filter.multimode` | 39 | Tells it | Show all four curves at rest. Rename. |
| Ladder | `filter.ladder` | 2 | Tells it | Mark where it starts to sing. Let Drive show. |
| One-Pole | `filter.one-pole` | 1 | Tells it | Show both halves crossing. Rename. |
| EQ | `filter.eq` | 2 | Tells it |  |
| Crossover | `filter.crossover` | 2 | Tells it |  |
| Formant | `filter.formant` | 0 | Tells it |  |
| All-Pass | `filter.all-pass` | 1 | In part | Feedback on the second echo. Name the direct sound. Rename. |
| Slope Filter | `filter.slope` | 2 | Planned | The curve, with its steepness. Drop All-pass from the list. |
| Comb Filter | `filter.comb` | 2 | Planned | The row of teeth; Frequency and Feedback as a handle. |
| Filter Bank | `filter.bank` | 1 | Planned | A row of peaks; the lowest moves Frequency, the second moves Spacing. |
| Biquad | `filter.biquad` | 0 | Planned | The curve beside a circle of poles and zeros to drag. Question. |
| All-Pass Stage | `filter.all-pass-stage` | 0 | Planned | The phase line, with Frequency as a handle. |
| Low-Pass Gate | `filter.low-pass-gate` | 2 | No fitting plan | The filter curve, rising and stretching as the gate opens. |
| Hilbert Pair | `filter.hilbert` | 0 | No fitting plan | A dot on a circle: its size is the level. Rename the outputs. |
| Delay | `fx.delay` | 6 | Tells it | Tell the modes apart. |
| Delay Line | `fx.delay-line` | 4 | Tells it | Rename. |
| Reverb | `fx.reverb` | 21 | Tells it | Draw the crowd of early reflections as stems, not dashes. Name the parts. |
| Dynamics | `fx.dynamics` | 2 | Tells it |  |
| Modulated Delay | `fx.modulated-delay` | 1 | Planned | A stem for each copy that moves with the sweep; the dry sound at 0. |
| Phaser | `fx.phaser` | 1 | Planned | The notches moving, under the phase line that causes them. "Phase" jack to "Sweep". |
| Ring Modulator | `fx.ring` | 1 | No fitting plan | One tone splitting in two on a frequency axis. Today sound draws a solid block. |
| Buffer Repeat | `fx.buffer-repeat` | 1 | No fitting plan | The caught slice, with a playhead looping in it. Rename. |
| Subharmonic | `fx.subharmonic` | 0 | No fitting plan | One long wave under two or three short ones. |
| Bit Reducer | `distort.reducer` | 1 | No fitting plan | A smooth wave with its staircase on top; drag a step. |
| Drive | `distort.drive` | 4 | In part | Drag the bend. Mark in white how far the sound reaches. |
| Shaper | `distort.shaper` | 2 | In part | As Drive, with Bias too. Look different from Drive at rest. |
| Amplifier | `level.amplifier` | 64 | Planned | A small curve with Gain as its end and a white dot for the level now. |
| Clamp | `level.clamp` | 3 | Tells it |  |
| Level Constant | `level.constant` | 0 | Tells it | Question: Constant with a dB unit? |
| Scale | `level.factor-offset` | 32 | In part | A fan of lines, so Factor shows at rest. Rename. |
| Remap | `level.remap` | 0 | In part | Two bands on one axis; drag their four ends. |
| Slew | `level.slew` | 4 | In part | The answer to one step; drag its two slopes. Rename. |
| Mixer | `mix.mixer` | 24 | Tells it |  |
| Stereo Mixer | `mix.stereo` | 11 | Tells it |  |
| Crossfade | `mix.crossfade` | 5 | Planned | A falling, B rising, and a handle at Mix. |
| Pan | `mix.pan` | 3 | No fitting plan | A bar over a left and a right meter, with a mark for now. |
| Width | `mix.width` | 0 | No fitting plan | A band growing from a centre line; empty on a mono sound. |
| Join | `mix.join` | 1 | Planned | Two meters. Rename. |
| Split | `mix.split` | 0 | Planned | Two meters. Rename. |
| Mid/Side Split | `mix.mid-side-split` | 0 | Planned | Meters named Mid and Side. |
| Mid/Side Join | `mix.mid-side-join` | 0 | Planned | Meters named Mid and Side. |
| Mute | `route.mute` | 3 | Planned | A meter that goes dark. Today a cable in the gate leaves the button looking off. |
| Selector | `route.selector` | 2 | Tells it | Mark the jacks that Count leaves out. |
| Distributor | `route.distributor` | 0 | Tells it | Mark the jacks that Count leaves out. |
| Matrix | `route.matrix` | 4 | Tells it |  |
| Send | `route.send` | 2 | Tells it | Caption the name. |
| Receive | `route.receive` | 2 | Tells it | Caption the name. |
| 1-Sample Delay | `route.one-sample-delay` | 2 | Tells it | No face needed. |
| Sine | `osc.sine` | 30 | Tells it | Merge into Oscillator. |
| Saw | `osc.saw` | 33 | Tells it | Merge into Oscillator. |
| Triangle | `osc.triangle` | 3 | Tells it | Merge into Oscillator. |
| Pulse | `osc.pulse` | 4 | Tells it | Merge into Oscillator. |
| Wavetable | `osc.wavetable` | 1 | Planned | The waves in the table; drag Position through them. |
| Additive | `osc.additive` | 0 | Planned | One bar for each overtone; Slope as the handle. |
| Modal Resonator | `osc.modal` | 1 | Planned | Its ringing tones, and how fast each dies. Rename. |
| Noise | `osc.noise` | 12 | No fitting plan | A small slope: flat, falling, falling faster. |
| Swept Sine | `osc.sweep` | 1 | No fitting plan | The path from Start to End; drag both ends. |
| Chaotic Source | `osc.chaotic` | 0 | In part | Where the tone splits, with Chaos as a line to drag. |
| Bars and Bells | `acoustic.bars-and-bells` | 7 | Tells it | Show Hardness; tell the instruments apart. |
| Drum | `acoustic.drum` | 5 | Tells it | Show Hardness. Check the rings in motion. |
| Plucked String | `acoustic.plucked-string` | 4 | Tells it | Show Hardness. |
| Bowed String | `acoustic.bowed-string` | 5 | Tells it | Tell the instruments apart. |
| String Section | `acoustic.string-section` | 3 | Tells it | Tell the instruments apart. |
| Shaker and Scraper | `acoustic.shaker-and-scraper` | 5 | In part | Let the shell grow with Size; drag its edge. |
| Cymbal | `acoustic.cymbal` | 0 | No fitting plan | Two plates; drag the top one for Pedal. |
| Envelope | `mod.envelope` | 56 | Tells it | Fix: dragging Attack at the defaults moves Hold. |
| LFO | `mod.lfo` | 26 | Tells it |  |
| Curve | `mod.curve` | 3 | In part | Show that the line bends when dragged. Add smooth points. |
| Segment Envelope | `mod.segment-envelope` | 1 | Tells it | Fix: its points are white, not orange. Rename. |
| Function Generator | `mod.function-generator` | 2 | In part | Handles on the peak and the end; a dot for now; the Loop. Rename. |
| Random | `mod.random` | 10 | In part | Drag the two dashed edges. |
| Sample and Hold | `mod.sample-hold` | 2 | Tells it |  |
| Envelope Follower | `mod.envelope-follower` | 5 | Planned | A Threshold line on the meter. |
| Slope Detector | `mod.slope` | 0 | Planned | The slope over time, with Threshold as a line. |
| Note Values | `mod.note-values` | 0 | Tells it | Rename. |
| Fractal Noise | `mod.fractal-noise` | 0 | No fitting plan | The coming curve as a mountain outline, with the first layer faint behind it and a dot for now. |
| Bounce | `phys.bounce` | 0 | No fitting plan | The whole fall as shrinking arcs; drag the first landing and the second arc. |
| Brownian | `phys.brownian` | 0 | No fitting plan | A particle between two walls, with about 20 seconds of its path behind it. Rename. |
| Pendulum | `phys.pendulum` | 1 | In part | The arms and the bob; drag the bob for Lift. Longer trail. |
| Attractor | `pattern.attractor` | 1 | In part | A faint cloud of the whole shape at rest. |
| Iterated Map | `pattern.iterated-map` | 1 | No fitting plan | The hump with a staircase; drag its top for Chaos. Rename. |
| Escape-Time Fractal | `pattern.escape-time` | 1 | Planned | The set, with the point to drag. Longer trail. |
| Voronoi Field | `field.voronoi` | 1 | Planned | The cells, with the probe to drag (needs parameters). Rename. |
| Transport | `clock.transport` | 80 | Tells it |  |
| Clock | `clock.clock` | 12 | In part | An arc for Width; the note length in words. |
| Counter | `clock.counter` | 1 | In part | Drag the end of the row. |
| Clock Divide | `clock.divide` | 4 | Planned | A row of cells with the firing one lit. |
| Quantise to Clock | `clock.quantise` | 0 | Planned | An event that waits, then drops onto the grid. Rename. |
| Start and Reset Hub | `clock.start-reset` | 0 | Tells it | No face needed. |
| Chance | `gate.chance` | 3 | Planned | A path that forks by the odds; lamps beside A and B. |
| Euclidean Rhythm | `gate.euclidean` | 12 | In part | Turn the shape for Rotation. Keep the hits when zoomed out. |
| Repeater | `gate.repeater` | 0 | Planned | The gate above, its repeats below; drag the second repeat. |
| Gate Shaper | `gate.shaper` | 0 | Planned | The gate above, the shaped gate below; drag both ends. |
| Step Select | `gate.step-select` | 0 | Tells it |  |
| Phase | `phase.generator` | 9 | Tells it | Rename. |
| Clock to Phase | `phase.from-clock` | 0 | Tells it |  |
| Span Phase | `phase.span` | 0 | In part | A mark for each bar. Rename. |
| Phase Mirror | `phase.mirror` | 0 | In part | Merge with Phase Reverse. |
| Phase Reverse | `phase.reverse` | 2 | In part | Merge with Phase Mirror. |
| Phase Reset | `phase.reset` | 0 | Tells it |  |
| Phase Scale | `phase.ratio` | 1 | In part | Marks where the output wraps; drag the first. Rename. |
| Phase Shift | `phase.shift` | 3 | Tells it |  |
| Phase Split | `phase.split` | 0 | In part | Cut the ring into its parts; drag the first divider. |
| Phase Trigger | `phase.trigger` | 0 | Tells it |  |
| Phase Warp | `phase.warp` | 0 | In part | A dot for the phase now; drag the curve. |
| Phase Wrap and Fold | `phase.wrap` | 0 | In part | Show a jump for Wrap and a bounce for Fold. |
| Coupled Phases | `phase.coupled` | 0 | Planned | Four dots on one ring that drift and bunch. |
| Multi-Lane Sequencer | `seq.lanes` | 12 | Tells it | Name each row's type on the tile. |
| Automaton | `seq.automaton` | 0 | No fitting plan | Rows stacked as they grow; click a rule tile to flip it. Rename. |
| Markov | `seq.markov` | 7 | In part | Drag the ends of the note line. Rename. |
| Arpeggiator | `note.arpeggiator` | 3 | No fitting plan | A chord in, steps out. |
| Note Hold | `note.hold` | 0 | No fitting plan | A short bar in, a longer bar out; drag its end. |
| Note Repeat | `note.repeat` | 0 | No fitting plan | A note in, fading echoes out; drag the first echo. |
| Strum | `note.strum` | 1 | No fitting plan | A chord in, a staircase out; drag its second note. |
| Note Variation | `note.variation` | 0 | No fitting plan | A note inside a box of places it could land. |
| Note Filter | `note.filter` | 0 | In part | Its range on a small keyboard, with a mark for the arriving note. Rename. |
| Chord | `note.chord` | 6 | No fitting plan | Waits for ADR-0082: the chord's notes on a short keyboard. |
| Pitch Constant | `pitch.constant` | 14 | Tells it | Read as a note name. |
| Pitch Math | `pitch.math` | 12 | No fitting plan | A dot, an arrow to the result, and its pair. |
| Pitch Quantiser | `pitch.quantise` | 10 | Planned | The pitch number line. |
| Scale and Tuning | `pitch.scale` | 21 | Planned | Drag the root. |
| Voice Assigner | `voice.assign` | 1 | Planned | A row for each voice, filling with note names. |
| Voice Merge | `voice.merge` | 12 | Planned | Many rows into one. |
| Voice Split | `voice.split` | 0 | Planned | A lamp beside each jack that holds a voice. |
| Voice Spread | `voice.spread` | 4 | Planned | A dot for each voice, fanned by Amount. |
| Compare | `logic.compare` | 2 | In part | Drag the edges of the Window and Hysteresis bands. |
| Logic | `logic.logic` | 1 | Planned | Two inputs, with a lane for each over the result. |
| Memory | `logic.memory` | 2 | Planned | A and B over Out. Name the jacks by mode. |
| Shift Register | `logic.shift-register` | 3 | Planned | A lamp beside each stage's jack; mark the loop's end. Clock becomes Trigger. |
| Value Stack | `logic.value-stack` | 0 | No fitting plan | A bar for each stored value; mark the one that leaves next. Rename. |
| State Machine | `logic.state-machine` | 0 | No fitting plan | Arrows from state to state. Move the lamps off the event rows. |
| Number to Bits | `logic.to-bits` | 0 | Tells it |  |
| Bits to Number | `logic.from-bits` | 0 | Tells it |  |
| Add | `math.add` | 19 | Tells it |  |
| Subtract | `math.subtract` | 4 | Tells it |  |
| Multiply | `math.multiply` | 7 | Tells it |  |
| Divide | `math.divide` | 2 | Tells it |  |
| Constant | `math.constant` | 8 | Tells it | No face needed. |
| Convert | `math.convert` | 0 | Tells it |  |
| Function | `math.function` | 2 | No fitting plan | A curve that bends as B moves, with a dot at A. |
| Button | `control.button` | 1 | Tells it | Show Toggle or Momentary. |
| Keyboard | `control.keyboard` | 0 | Tells it |  |
| Macro | `control.macro` | 1 | Tells it |  |
| XY Pad | `control.xy-pad` | 0 | Tells it |  |
| Level Meter | `display.meter` | 1 | Tells it |  |
| Note Monitor | `display.note-monitor` | 0 | Tells it |  |
| Number | `display.number` | 1 | Tells it | Rename. |
| Scope | `display.scope` | 3 | Tells it |  |
| Spectrum | `display.spectrum` | 0 | Tells it | Label the frequencies. |
| XY Scope | `display.xy` | 0 | Tells it |  |
| Audio In | `io.audio-in` | 0 | Planned | A real level, not only a light. |
| Audio Out | `io.audio-out` | 80 | Planned | A level meter. First. |
| Key State | `io.key-state` | 0 | Tells it |  |
| MIDI Controller | `io.midi-controller` | 1 | No fitting plan | The value arriving now, and the smoothed one. |
| MIDI Note | `io.midi-note` | 30 | Planned | The notes held, by voice. |
| Patch Input | `struct.input` | 27 | Planned | Its place on the sub-patch's edge. Rename. |
| Patch Output | `struct.output` | 28 | Planned | Its place on the sub-patch's edge. Rename. |
