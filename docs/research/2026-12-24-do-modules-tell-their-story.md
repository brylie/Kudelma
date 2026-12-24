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
| Segment Envelope | Edit it in the same way as Curve, so both are consistent. An envelope should start and end at zero. Brylie agreed to pinned ends that a player can unpin. | It uses the same editor, so new gestures reach both. Give its points and line Curve's colours, and correct its help text, which says the editor is still to come. If points can be smooth, the loop's start and end stay corners unless the player smooths them. Pin the first and last points at 0 in a new module. The last point matters most: the output rests there, so an end above 0 leaves an amplifier open. |
| Voronoi Field | It should show its field. Any module built on fractals or mathematics should show them, because that makes patches more intriguing and beautiful. | The cells as a map that drifts, with the probe on it, its own cell lit, and a line to the nearest edge. Moving the probe by hand needs X and Y settings, which it does not have. |
| Every module built on mathematics | The same rule, for all of them. | Draw the system itself, large enough to enjoy, before the other pictures of the same kind: Voronoi Field, Escape-Time Fractal, Iterated Map, Automaton, Fractal Noise, Coupled Phases, Brownian, and Bounce have none that shows it. Attractor, Pendulum, and Chaotic Source show it in part. |
| Chord | Its purpose is not clear. There can be a Chord and a Chord Sequencer, and it would be good to make sequences from music theory, or with the Tonnetz. A sequencer can do voice leading, while single chords make the player think about inversions. So the present module needs another name, such as Chord Sequence. | Rename the present module Chord Sequencer and keep its lane. Draw each chord as wide as it lasts, named by chord or by its step in the key. Add a Smooth setting that voices each chord from the one before it in the lane, with a set inversion as the exception, and draw the voices as lines from chord to chord. Chord is then a new, small module for one chord. A Tonnetz map ([#1039](https://github.com/brylie/LoomDSP/issues/1039)) finds the next chord, one moved note at a time. |
| Chord, Voice Split | A chord should split into its notes, for orchestration: for example, take out the bass. | The bass works today: Voice Merge set to Lowest gives its pitch and gate, and Highest gives the top. The notes between have no such way out. Voice Split goes by voice, and a source gives each note the voice that has been free the longest, so a voice is not a fixed place in the chord. Proposed: a small module that sorts the notes by pitch, with one output for each part from the bass up. It would work for a keyboard too. |
| Shaker and Scraper | Split it. The güiro is one of the worst sounding models and should not be published as it is, so perhaps drop it. The shaker sounds decent. | Take Güiro out before 0.1 and call the module Shaker. Maracas, Shaker, Tambourine, and Sleigh bells stay. Güiro already has code of its own for the stick, so the shaken model is not what spoils it. The likely cause is that the stick knocks evenly spaced notches at an even speed: 0.6 m/s over 5 mm is 120 knocks a second, which the ear hears as a low note. A Scraper module can return with its own model when it passes a listening test. Two library patches use the güiro. |
| Noise | It would be good to show the distribution. The names can be ambiguous. | Draw how the sound is spread from low to high: flat for White, falling for Pink, falling faster for Brown, with the other two faint behind the chosen one. Mark the ends Low and High. Keep the names, as they are the usual ones, and put what each does beside it: even, softer highs, deep. Brown is named after Robert Brown, who gave Brownian motion its name, and not after the colour. |
| Pulse, and Sine, Saw, and Triangle | Pulse is not a familiar name. Brylie agreed that it is better in one shared module with Saw and Sine, with the pulse width there when Pulse is chosen. | One Oscillator with a Shape list. Width shows only for Pulse, and its picture is the wave itself: drag the edge to make the pulse narrower. Triangle has the same ports, so it joins too. The Oscillator needs an ADR first, as ADR-0017 keeps the built modules apart. |
| Physical instruments, such as Bars and Bells and Bowed String | They may have been grouped too early. A grouping must not lock an instrument into a model that makes it sound unnatural. | Treat a group as a menu for the player, not as a promise that its instruments share a model. The [physical instruments](../design/physical-instruments.md) spec says a family shares code and differs in numbers. Shaker and Scraper already goes further: loose parts, grains, and a scraped stick are three ways to make sound in one module. An instrument gets its own model when better numbers do not bring it close to its recordings, and its own module when it is also played in another way or needs controls the others do not have. Check first: Kalimba, which is plucked and not struck, Singing bowl, which can be rubbed, and Snare drum, which has wires. For the bowed strings the known fault is one they all share, a held note that stands still, so a split alone would not mend it. |
| Fractal Noise | It needs a display. | A mountain outline with a white dot at now, and the slow first layer faint behind it. More layers roughen the outline. Rate squeezes or spreads the hills, and a drag on a hill could set it. The seed fixes the curve in advance, so the picture can show what comes next, with nothing playing. The width follows Rate, so a few hills always show. |
| Automaton | Brylie first read the name as Automation, and expected a visual timeline and not a step sequencer. | The misreading is the finding. The module is a cellular automaton: a row of steps that grows its next row by a rule. Rename it, for example Growing Pattern, and draw the rows stacked as they grow, so nobody needs to know the term. It matters more because a module named Automation is agreed for M3.5 ([automation lanes](../design/automation-lanes.md)), and that one is the timeline Brylie described. |
| Chance | At first, that it could route any signal, as a Bernoulli gate might. Then Brylie read how such a gate works, and took that back. | No change to what it does. It is a Bernoulli gate: each trigger flips a coin and leaves by A or B, and the odds can be modulated. To send any signal to a random output, use Distributor with Mode at Random and Repeats at Allow. Its help page and the page of Chance could each name the other. |
| Clock, and Clock to Phase | They have distinct purposes. Does Clock to Phase take its clock as quarter notes? | They stay apart: Clock makes time from the transport, and Clock to Phase follows triggers from elsewhere. It assumes no note length. Each trigger starts one cycle, and the gap between the last two sets the speed, so quarter notes give one cycle a beat and sixteenths give one cycle each. The tile does not say this. Draw the incoming triggers with the ramp that climbs between them, and write the measured gap beside it. |
| Coupled Phases | It needs a picture, because seeing the phases act on each other would give a stronger intuition. | Four numbered dots go round one ring. When a dot reaches the top it fires, and the other three jump ahead, those late in their cycle the most. So a player sees the pull itself, and sees the dots bunch until they fire as one. Under the ring, four rows of marks show the last few seconds of firings: scattered at first, and lined up when the phases lock. The rows also keep the picture readable at high rates, where the dots go round too fast to follow. |
| Gate Shaper | It may need to be rethought. A player often does not know how long the incoming gate is, so setting a length in seconds takes much trial and error. | Two changes. First, show it: the incoming gate above with its measured length, such as "In 84 ms", and the shaped gate below on the same time scale, with ends to drag. Second, a Length mode that is relative, set in percent of the time from one gate to the next. At 50% each gate fills half of that time, whatever the speed. It uses the last time measured, so it needs steady gates, and the first gate has to use the length in seconds. A percent of the incoming gate's own length is harder: a shorter gate must end before the module knows how long the incoming one is. Seconds, Notes, and From input stay. |
| Phase Mirror | It seems very specific. Why twice the speed, what is it for, and should it have a setting? | Both halves run at twice the speed, because the way out and the way back must fit in one cycle. The sentence reads as if only the second half does, so say it plainly: "Runs a phase to its end and back within one cycle." It is for a pattern, a clip, or a sweep that comes back the way it went. Give it one setting, Turn, the place in the cycle where it turns back, with 50% as now, and let a player drag the peak in the picture. At 100% the phase only runs forward, and at 0% it only runs backward. So this one setting could also replace Phase Reverse, in place of a choice of two. |
| Phase, Phase Reset | Phase Reset is an awkward module. Give Phase a phase input, so it can take a phase from another source, reset it, tune it, and pass it on. | Do that, and drop Phase Reset, which no library patch uses. With no cable, Phase makes its own ramp, as now. With a cable, it follows that phase, and Reset restarts its own copy, so the source and the rest of the patch go on. The oscillators already work this way: a cable in Phase replaces their own phase. Tune and Octave then change how fast it runs next to the source: one octave up is twice as fast. Only whole-number ratios meet the source again on every cycle. With others it drifts against the source until the next reset, so Phase Scale stays for ratios that must lock. Pitch would add to Tune in the same way. The LFO has the same gap: its Reset does nothing while it follows a phase or the bar, and should work there too. |
| Phase Warp | It should have the editable line, so a player clicks the line and bends it, with no list of shapes. | Use the editor of Curve, with both ends pinned to the corners, so the cycles still line up. The three shapes become three gestures: bend the line, bend it both ways round a point for an S-curve, or move a point off the diagonal for a skew. Keep Amount, as how much of the drawn line is used: 0 is straight, and 100% is as drawn, so one control can still be modulated. A line that only rises runs forward. One that falls runs the phase backward there, which a player may want, so allow it and show it. Curve can already bend a phase in this way when its line goes from corner to corner, so say in both help pages when to use which. |
| Phase Trigger | Phase could fire a trigger on every cycle, so that this module is not needed. Then, as a rule: any phase module has an end of cycle, or a trigger, and this module goes. | Yes. Give Phase a Trigger jack that fires at the start of each cycle, as Clock and Span Phase have. With a phase input too, Phase does the whole job: patch any phase into it and take the trigger. Then give the same jack to the other modules that put out one phase, so a player can expect it there. Use one name for it everywhere, Trigger. In a phase that repeats, the end of one cycle is the start of the next, so one jack is enough. Only a phase that runs once and stops needs a separate End. Three cases need a rule in the spec. A phase that runs backward still fires once in each cycle, as today. Phase Mirror never jumps back to its start, so its trigger must come from the cycle that goes in. A phase that is moved by hand can look like a new cycle, and it is not one. |
| Quantise to Clock | It should take a musical subdivision, such as a quarter note. It is basically a clock quantise. | Add a Notes choice to Source, with the Note length list that Clock has, and make it the default, at 1 bar as now. Today a quarter note is Steps at 4, and that is right only in 4/4. Notes follow the transport. Steps then shows only for a phase, and neither shows for a clock. Name it Clock Quantise, which matches Clock Divide. The picture shows the event as it waits, and the grid line that it drops onto. |
| Repeater | Is it a kind of ratcheting? | Yes, in Burst mode: each gate fires a set count of quick repeats. But a ratchet divides one step into equal parts, and here the player must work out the spacing that makes the count fit. Proposed: a Time mode that fits the count into the time from one gate to the next, by the last time measured, as the relative length proposed for Gate Shaper does. Then 3 is always three even hits in a step. Say "ratchet" in the first sentence, as a player will search for it. |
| Span Phase | A trigger should be able to start it: for example, start a phase of 4 bars, and do something when it ends. | Give it a Mode. Repeat is as now: it follows the song, counts from bar 1, and starts again every few bars. Once adds a Start jack and an End jack: a trigger starts one run of the set number of bars, End fires when it is done, and the phase then waits at its end. Started in the middle of a bar, it runs for the full length from there. To start on the bar line, put Clock Quantise before Start. The first sentence, "runs once across a number of bars", reads as if it plays one time only. Say that it repeats. |
| Start and Reset Hub | Start and reset could be pre-wired to everything that takes them. The wiring is tedious, and it adds clutter. | Make the transport's reset the normal of the Reset jacks (ADR-0043), so an unpatched one goes back to its start when the song returns to bar 1. Attractor and Iterated Map already work this way, and 29 other modules read 0 there. A cable still replaces the normal. Sequencers, counters, dividers, and seeded random sources should follow. Transport's own Reset must not, as it would follow itself. Settle in the spec: Phase and a free LFO, where a restart can click or is not wanted, and Clock Quantise, Repeater, and Gate Shaper, where a reset drops a waiting event. Follow the transport and not the hub, because adding a hub should not change other modules with no cable to show it. The jack must show what it follows. The hub is then only for a group with its own reset, or a delayed start. This changes how existing patches play after a return to bar 1, so list it as a break. |

## Does it belong?

**Three possible merges.** Brylie agreed to the first. The other two are still questions:

| Now | Could be | For | Against |
|---|---|---|---|
| Sine, Saw, Triangle, Pulse | One Oscillator with a Shape list | Brylie agreed on 2026-12-24 for Sine, Saw, and Pulse. Same ports. Pulse adds only Width. The LFO already works this way. Changing a wave now seems to mean a new module and new cables. | [ADR-0017](../adr/0017-primitives-traits-and-abstractions.md) keeps the built modules apart, so it needs a new ADR. Many patches change. A shape change in the middle of a note must not click. |
| Phase Mirror, Phase Reverse | One module with a Turn setting, or a choice of two | Same ports, no settings, same tile. | Two patches name Reverse. The choice names must be clear. |
| Constant, Level Constant | Constant with a dB unit | Same ports and tile. No library patch uses Level Constant, and one patch elsewhere in the repository does. | The December module audit advised keeping it, and [ADR-0076](../adr/0076-level-names-saved-values-and-parameter-jacks.md) names it as its own case. |

**Two to drop.** Phase takes over the work of Phase Reset and Phase Trigger, as Brylie's comments above describe. Brylie agreed to drop Phase Trigger, once each phase module has its own Trigger jack.

**Two to question:** Biquad, as above, and the All-pass choice in Slope Filter, which cuts nothing and repeats All-Pass Stage.

**Pairs that look alike but should stay apart:** Mixer and Stereo Mixer, Drive and Shaper, Scale and Remap, Bars and Bells and Modal Resonator, Bowed String and String Section, Envelope and Function Generator, Fractal Noise and Brownian. Their pictures and first sentences must do the work.

**Chord** was decided on a branch on 2026-12-12: one chord, with sequencing elsewhere (ADR-0082, not on `main`). On 2026-12-24 Brylie asked to keep the sequencing, under another name. That fits the second option the ADR turned down, so the ADR needs a new version before it merges.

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
| Quantise to Clock | Clock Quantise | Brylie's words for it, and it matches Clock Divide. |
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

## The overhaul, as five issues

On 2026-12-24 Brylie asked for this audit to be the basis of an overhaul in M3, in as few issues as possible, filed once this report is merged. This is the proposed grouping. Every module falls in one group by its ID, so nothing is left out, and two groups rarely change the same module.

| Issue | Covers | The main work |
|---|---|---|
| 1. Faults, merges, and names | All families | The seven faults. One Oscillator, Constant with a dB unit, Logic with two inputs. Every rename and jack name, in one change with one ADR. |
| 2. Time: phase, clock, and gate | `phase`, `clock`, `gate` | Phase takes a phase in. A Trigger jack on every phase module, then Phase Reset and Phase Trigger go. Phase Mirror's Turn, Phase Warp's drawn line, Span Phase's Once mode. Note lengths for Clock Quantise, the relative times of Repeater and Gate Shaper. Reset jacks that follow the transport. Their pictures. |
| 3. Sound: filters, effects, levels, and sources | `filter`, `fx`, `distort`, `level`, `mix`, `route`, `osc`, `acoustic`, and audio in and out | Audio Out's meter first. Then the filter curves as one batch, the handles on Drive, Remap, and Slew, and the pictures for the rest. |
| 4. Systems and modulation | `mod`, `phys`, `pattern`, `field`, and Automaton | Draw the mathematics itself. One curve editor, with smooth points, for Curve and Segment Envelope. |
| 5. Notes, chords, voices, and logic | `note`, `seq`, `pitch`, `voice`, `logic`, `math`, `control`, `display`, `struct`, and the other inputs (`io`) | One picture for the note effects. The Chord Sequencer, the small Chord, and the module that sorts a chord into parts. |

**Order.** Issue 1 goes first, because the others then use the final names and nothing is renamed and then removed. In issue 1, the merges come before the names. Issues 2 to 5 can then run side by side. Issue 4 shares its curve editor with Phase Warp in issue 2, so the smooth points come before that part.

**Each issue lists its own open decisions,** taken from the settled rulings above. Work on one of those starts only after Brylie's yes.

**Issues that overlap.** [#951](https://github.com/brylie/LoomDSP/issues/951) plans nine kinds of picture, and groups 2 to 5 share them out by family, so it can close in their favour. [#950](https://github.com/brylie/LoomDSP/issues/950) gives a picture the data of every voice, and part of group 5 waits for it. [#1156](https://github.com/brylie/LoomDSP/issues/1156), the oscillator icons, fits in issue 1. All three are in M3.5 today.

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
| Noise | `osc.noise` | 12 | No fitting plan | How the sound is spread from low to high: flat, falling, falling faster, each named in plain words. |
| Swept Sine | `osc.sweep` | 1 | No fitting plan | The path from Start to End; drag both ends. |
| Chaotic Source | `osc.chaotic` | 0 | In part | Where the tone splits, with Chaos as a line to drag. |
| Bars and Bells | `acoustic.bars-and-bells` | 7 | Tells it | Show Hardness; tell the instruments apart. |
| Drum | `acoustic.drum` | 5 | Tells it | Show Hardness. Check the rings in motion. |
| Plucked String | `acoustic.plucked-string` | 4 | Tells it | Show Hardness. |
| Bowed String | `acoustic.bowed-string` | 5 | Tells it | Tell the instruments apart. |
| String Section | `acoustic.string-section` | 3 | Tells it | Tell the instruments apart. |
| Shaker and Scraper | `acoustic.shaker-and-scraper` | 5 | In part | Take out Güiro and rename to Shaker. Let the shell grow with Size; drag its edge. |
| Cymbal | `acoustic.cymbal` | 0 | No fitting plan | Two plates; drag the top one for Pedal. |
| Envelope | `mod.envelope` | 56 | Tells it | Fix: dragging Attack at the defaults moves Hold. |
| LFO | `mod.lfo` | 26 | Tells it |  |
| Curve | `mod.curve` | 3 | In part | Show that the line bends when dragged. Add smooth points. |
| Segment Envelope | `mod.segment-envelope` | 1 | Tells it | Fix: its points are white, not orange, and its help text says the curve editor is still to come. Rename. |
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
| Quantise to Clock | `clock.quantise` | 0 | Planned | An event that waits, then drops onto the grid. A note length for the grid. Rename. |
| Start and Reset Hub | `clock.start-reset` | 0 | Tells it | No face needed. Rarely needed once Reset jacks follow the transport. |
| Chance | `gate.chance` | 3 | Planned | A path that forks by the odds; lamps beside A and B. |
| Euclidean Rhythm | `gate.euclidean` | 12 | In part | Turn the shape for Rotation. Keep the hits when zoomed out. |
| Repeater | `gate.repeater` | 0 | Planned | The gate above, its repeats below; drag the second repeat. |
| Gate Shaper | `gate.shaper` | 0 | Planned | The gate above with its measured length, the shaped gate below; drag both ends. A relative length. |
| Step Select | `gate.step-select` | 0 | Tells it |  |
| Phase | `phase.generator` | 9 | Tells it | Rename. |
| Clock to Phase | `phase.from-clock` | 0 | Tells it | Show the incoming triggers and the measured gap. |
| Span Phase | `phase.span` | 0 | In part | A mark for each bar. A run that a trigger starts, with an End jack. Rename. |
| Phase Mirror | `phase.mirror` | 0 | In part | Merge with Phase Reverse. |
| Phase Reverse | `phase.reverse` | 2 | In part | Merge with Phase Mirror. |
| Phase Reset | `phase.reset` | 0 | Tells it | Drop it. Phase takes a phase in, with its own Reset. |
| Phase Scale | `phase.ratio` | 1 | In part | Marks where the output wraps; drag the first. Rename. |
| Phase Shift | `phase.shift` | 3 | Tells it |  |
| Phase Split | `phase.split` | 0 | In part | Cut the ring into its parts; drag the first divider. |
| Phase Trigger | `phase.trigger` | 0 | Tells it | Drop it, once each phase has a Trigger jack. Brylie agreed. |
| Phase Warp | `phase.warp` | 0 | In part | A dot for the phase now. Curve's editable line in place of the list of shapes. |
| Phase Wrap and Fold | `phase.wrap` | 0 | In part | Show a jump for Wrap and a bounce for Fold. |
| Coupled Phases | `phase.coupled` | 0 | Planned | Four dots on one ring that drift and bunch, over rows of their last firings. |
| Multi-Lane Sequencer | `seq.lanes` | 12 | Tells it | Name each row's type on the tile. |
| Automaton | `seq.automaton` | 0 | No fitting plan | Rows stacked as they grow; click a rule tile to flip it. Rename. |
| Markov | `seq.markov` | 7 | In part | Drag the ends of the note line. Rename. |
| Arpeggiator | `note.arpeggiator` | 3 | No fitting plan | A chord in, steps out. |
| Note Hold | `note.hold` | 0 | No fitting plan | A short bar in, a longer bar out; drag its end. |
| Note Repeat | `note.repeat` | 0 | No fitting plan | A note in, fading echoes out; drag the first echo. |
| Strum | `note.strum` | 1 | No fitting plan | A chord in, a staircase out; drag its second note. |
| Note Variation | `note.variation` | 0 | No fitting plan | A note inside a box of places it could land. |
| Note Filter | `note.filter` | 0 | In part | Its range on a small keyboard, with a mark for the arriving note. Rename. |
| Chord | `note.chord` | 6 | No fitting plan | Rename to Chord Sequencer. Chords as wide as they last, with lines for the voices. |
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
