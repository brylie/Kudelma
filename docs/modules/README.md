# Module help pages

<!-- Generated from the module's descriptor by `loom modules --markdown`. Edit the descriptor, not this part. -->

One page for each built-in module and slot role, made from its descriptor. After you change a descriptor, run `mise run help-pages` and commit the pages. Longer notes and example patches go below the marker line at the end of a page. See the [help pages specification](../design/help-pages.md).

## Sources

| Module | ID | Description |
|---|---|---|
| [Additive](loom.osc.additive.md) | `loom.osc.additive` | A tone made of up to 64 sine partials, shaped by Slope, Balance, Stretch, and Drift. |
| [Bars and Bells](loom.acoustic.bars-and-bells.md) | `loom.acoustic.bars-and-bells` | Struck bars, bells, bowls, and tines, calculated as you play: marimba, vibraphone, tubular bells, kalimba, and more. |
| [Bowed String](loom.acoustic.bowed-string.md) | `loom.acoustic.bowed-string` | A bowed string and the body it is tied to, calculated as you play: violin, viola, cello, double bass, viola da gamba, and erhu. A moving arm plays it. |
| [Chaotic Source](loom.osc.chaotic.md) | `loom.osc.chaotic` | A tone at the pitch from a chaotic system: two maps, Lorenz's flow, or a wandering wave. Chaos takes it from steady, through lower octaves, into noise. |
| [Cymbal](loom.acoustic.cymbal.md) | `loom.acoustic.cymbal` | Thin metal plates that are struck, calculated as you play: a hi-hat that a pedal opens and closes. |
| [Drum](loom.acoustic.drum.md) | `loom.acoustic.drum` | A struck skin, calculated as you play: timpani, tom, bass drum, snare drum, frame drum, hand drum, and the kick drum of a drum kit. |
| [Modal Resonator](loom.osc.modal.md) | `loom.osc.modal` | A bank of tuned modes that rings like a string, a bar, a plate, a drum skin, or a tube when it is struck or fed a sound. |
| [Noise](loom.osc.noise.md) | `loom.osc.noise` | White, pink, or brown noise. The same Seed value repeats the same noise sequence. |
| [Plucked String](loom.acoustic.plucked-string.md) | `loom.acoustic.plucked-string` | A plucked string and the body it is tied to, calculated as you play: guitars, harp, lute, koto, and kora. |
| [Pulse](loom.osc.pulse.md) | `loom.osc.pulse` | A pulse wave at the pitch, with a set width and every harmonic that fits, so high notes stay clean. A Phase cable drives it, Phase mod moves where the wave is read, and Sync restarts it when another phase wraps. |
| [Saw](loom.osc.saw.md) | `loom.osc.saw` | A sawtooth wave at the pitch, with every harmonic that fits, so high notes stay clean. A Phase cable drives it, Phase mod moves where the wave is read, and Sync restarts it when another phase wraps. |
| [Shaker and Scraper](loom.acoustic.shaker-and-scraper.md) | `loom.acoustic.shaker-and-scraper` | Many small hits, calculated as you play: maracas, shaker, tambourine, sleigh bells, and güiro. A moving hand plays them. |
| [Sine](loom.osc.sine.md) | `loom.osc.sine` | A sine wave at the pitch. A Phase module on the Phase input drives it with a cable, Phase mod moves where the wave is read, and Sync restarts it each time another phase wraps. |
| [String Section](loom.acoustic.string-section.md) | `loom.acoustic.string-section` | Two to twelve bowed strings that play one part, each a whole instrument with a player of its own. It costs as much as that many Bowed Strings. |
| [Swept Sine](loom.osc.sweep.md) | `loom.osc.sweep` | A sine whose frequency moves from Start to End over a set time, for test signals, risers, and effects. |
| [Triangle](loom.osc.triangle.md) | `loom.osc.triangle` | A triangle wave at the pitch, with few harmonics and smoothed corners for clean high notes. A Phase cable drives it, Phase mod moves where the wave is read, and Sync restarts it when another phase wraps. |
| [Wavetable](loom.osc.wavetable.md) | `loom.osc.wavetable` | Plays a wavetable from its list at the pitch, clean on high notes, with Position picking the cycle. A Phase cable drives it, Phase mod moves where it reads, and a Phase Reset restarts it. |

## Filters and effects

| Module | ID | Description |
|---|---|---|
| [All-Pass](loom.filter.all-pass.md) | `loom.filter.all-pass` | A delay-based filter that passes every frequency at the same level but smears their timing. Chains of them build reverbs and diffusers. |
| [All-Pass Stage](loom.filter.all-pass-stage.md) | `loom.filter.all-pass-stage` | Passes every frequency at the same level and shifts their phase around a chosen frequency, which pitch can move. Chain several and mix with the dry signal for a phaser. |
| [Biquad](loom.filter.biquad.md) | `loom.filter.biquad` | A general two-pole, two-zero filter set by its five coefficients, for filters you design yourself or read from a book. |
| [Bit Reducer](loom.distort.reducer.md) | `loom.distort.reducer` | Lowers the bit depth and the sample rate for digital grit, like a bit crusher. |
| [Buffer Repeat](loom.fx.buffer-repeat.md) | `loom.fx.buffer-repeat` | Loops a slice of the sound while its Repeat gate is high, forwards or backwards, and slows the sound to a halt while its Stop gate is high. |
| [Comb Filter](loom.filter.comb.md) | `loom.filter.comb` | A short tuned delay that boosts or cuts a series of harmonics; with feedback near 100% it rings like a string. The frequency input adds pitch: each +0.1 raises it one octave. |
| [Crossover](loom.filter.crossover.md) | `loom.filter.crossover` | Splits a signal into two or three frequency bands that sum to a flat level. |
| [Delay](loom.fx.delay.md) | `loom.fx.delay` | Echoes a sound in time with the music or in seconds, clean, like a tape, smeared into a wash, dark and rough like a chain of storage cells, backward, or moved in pitch, and bounces the repeats between the sides. |
| [Delay Line](loom.fx.delay-line.md) | `loom.fx.delay-line` | Plays its input back after a set time, for echoes, chorus, and feedback. The time input adds seconds to the time knob. |
| [Drive](loom.distort.drive.md) | `loom.distort.drive` | Six kinds of drive, from gentle saturation to fuzz: pick a Mode, then set how hard to push it. |
| [Dynamics](loom.fx.dynamics.md) | `loom.fx.dynamics` | Compresses, limits, expands, gates, or ducks a signal, with a sidechain that can come from another signal. |
| [EQ](loom.filter.eq.md) | `loom.filter.eq` | Shapes the balance of frequencies with two cuts, two shelves, and a mid band. |
| [Filter Bank](loom.filter.bank.md) | `loom.filter.bank` | Many band-pass filters in parallel, spaced evenly, on a harmonic series, or on the notes of the patch scale. With high resonance it rings as a bank of resonators. |
| [Formant](loom.filter.formant.md) | `loom.filter.formant` | A few resonant peaks spread evenly around a centre frequency, for the coloured, vowel-like body of a voice. The center input adds pitch: each +0.1 raises every peak one octave. |
| [Hilbert Pair](loom.filter.hilbert.md) | `loom.filter.hilbert` | Splits a signal into two outputs with the same level and a phase 90 degrees apart, for frequency shifting and for an envelope that does not ripple. |
| [Ladder](loom.filter.ladder.md) | `loom.filter.ladder` | A resonant low-pass with a 12, 18, or 24 dB slope; high resonance thins the bass and, at 18 and 24 dB, sings on its own. The cutoff input adds pitch: each +0.1 raises the cutoff one octave. |
| [Low-Pass Gate](loom.filter.low-pass-gate.md) | `loom.filter.low-pass-gate` | Closes a low-pass filter and an amplifier together with one control, so a sound gets darker as it gets quieter. Strike it with a trigger for a pluck. |
| [Modulated Delay](loom.fx.modulated-delay.md) | `loom.fx.modulated-delay` | A short delay whose time sweeps, mixed with the dry sound: chorus, ensemble, flanger, vibrato, and doubling. |
| [One-Pole](loom.filter.one-pole.md) | `loom.filter.one-pole` | A gentle 6 dB per octave filter with low-pass and high-pass outputs; low cutoffs smooth control signals. The cutoff input adds pitch: each +0.1 raises the cutoff one octave. |
| [Phaser](loom.fx.phaser.md) | `loom.fx.phaser` | Sweeps a chain of all-pass stages and mixes it with the dry sound, so notches move up and down through it. |
| [Reverb](loom.fx.reverb.md) | `loom.fx.reverb` | Places a sound in a space: a small room, a large hall, a bright, dense plate, a slowly drifting cloud, a bouncing spring, or a hall whose tail climbs in pitch. |
| [Ring Modulator](loom.fx.ring.md) | `loom.fx.ring` | Multiplies the input by a second signal, from tremolo to metallic ring tones. |
| [SVF](loom.filter.multimode.md) | `loom.filter.multimode` | A resonant multimode filter with low-pass, band-pass, high-pass, and notch outputs, all four running at once. The cutoff input adds pitch: each +0.1 raises the cutoff one octave. |
| [Shaper](loom.distort.shaper.md) | `loom.distort.shaper` | Bends a signal through a curve to add harmonics. |
| [Slope Filter](loom.filter.slope.md) | `loom.filter.slope` | A low-pass, high-pass, or all-pass filter with a steepness from 6 to 48 dB per octave and no resonance peak. The cutoff input adds pitch: each +0.1 raises the cutoff one octave. |
| [Subharmonic](loom.fx.subharmonic.md) | `loom.fx.subharmonic` | Follows the pitch of a single-note input and adds a sine at a half, a third, or a smaller fraction of it. |
| [Tape](loom.fx.tape.md) | `loom.fx.tape` | The colour of analogue tape: soft saturation, the wow and flutter of an unsteady motor, hiss, and dropouts. |

## Modulation

| Module | ID | Description |
|---|---|---|
| [Attractor](loom.pattern.attractor.md) | `loom.pattern.attractor` | A point that moves on a strange attractor, Lorenz's or Hénon's, and never repeats or leaves the shape. Chaos moves it from still, through cycles, into chaos. |
| [Bounce](loom.phys.bounce.md) | `loom.phys.bounce` | A ball that keeps a share of its height at each bounce. Its bounces come faster and faster until it rests. |
| [Brownian](loom.phys.brownian.md) | `loom.phys.brownian` | A particle that wanders smoothly between two walls: random pushes move it, and drag slows it. The seed makes it repeatable. |
| [Curve](loom.mod.curve.md) | `loom.mod.curve` | Plays a curve you draw, once each cycle of its phase: a drawn LFO shape, or a rise and fall over a bar. |
| [Envelope](loom.mod.envelope.md) | `loom.mod.envelope` | A level from 0 to 1 that a gate starts: ADSR and AR follow the gate and AD runs once, so a trigger also starts it, with an optional delay, hold, and loop. |
| [Envelope Follower](loom.mod.envelope-follower.md) | `loom.mod.envelope-follower` | Follows how loud a sound is and gives the level out as a control signal, with a gate while it is above a threshold. |
| [Escape-Time Fractal](loom.pattern.escape-time.md) | `loom.pattern.escape-time` | Moves a point over the Mandelbrot set or a Julia set and steps its orbit. Gives how many steps the orbit takes to escape, a trigger when it does, and where the orbit is. |
| [Fractal Noise](loom.mod.fractal-noise.md) | `loom.mod.fractal-noise` | Smooth random curves in layers, each twice as fast and half as tall as the last. One layer drifts; several make a jagged ridge. |
| [Function Generator](loom.mod.function-generator.md) | `loom.mod.function-generator` | A rise to 1 and a fall back to its input, started by a trigger or looped, that smooths its input while nothing runs. |
| [Iterated Map](loom.pattern.iterated-map.md) | `loom.pattern.iterated-map` | Applies the logistic map once per cycle of its phase and holds each new value. Chaos moves it from one settled value, through cycles of 2, 4, and 8, into chaos. |
| [LFO](loom.mod.lfo.md) | `loom.mod.lfo` | A slow wave: Free mode runs at a rate in Hz, Synced mode follows the bar phase, and a phase cable drives it in either mode. Its Wavetable shape reads a table from its list, with Position choosing the frame. |
| [Note Values](loom.mod.note-values.md) | `loom.mod.note-values` | Reads every voice of a chord: how many keys are held, and a gate for each note name they are on. |
| [Pendulum](loom.phys.pendulum.md) | `loom.phys.pendulum` | Two arms hinged end to end, swinging under gravity. Released low they swing almost regularly; released high they tumble and never repeat. |
| [Random](loom.mod.random.md) | `loom.mod.random` | A new random value on each trigger, within a range, or a random walk. The seed makes it repeatable. |
| [Sample and Hold](loom.mod.sample-hold.md) | `loom.mod.sample-hold` | Takes the input's value on a trigger and holds it. With noise on the input, it makes stepped random values. |
| [Segment Envelope](loom.mod.segment-envelope.md) | `loom.mod.segment-envelope` | A drawn envelope that a gate plays over a set length, holding at a point or looping between two while the gate is high. |
| [Slope Detector](loom.mod.slope.md) | `loom.mod.slope` | Says whether a signal is rising, falling, or still, with a gate for each, and how fast it moves. |
| [Voronoi Field](loom.field.voronoi.md) | `loom.field.voronoi` | A plane divided into cells around seed points that wander. A probe reads which cell it is in and how far it is from the edge, and fires a trigger when it crosses into another cell. |

## Time and rhythm

| Module | ID | Description |
|---|---|---|
| [Automaton](loom.seq.automaton.md) | `loom.seq.automaton` | Plays a row of steps as gates, and each time round grows the next row from it by a rule over each step and its two neighbours. Some rules give order, some look random, and some build moving shapes. |
| [Chance](loom.gate.chance.md) | `loom.gate.chance` | Passes each trigger or gate to output A with a set chance, and to output B otherwise. |
| [Clock](loom.clock.clock.md) | `loom.clock.clock` | A phase, trigger, and gate at a musical rate, locked to the transport's bar 1. For a gate at another rate, patch the trigger into Clock Divide, or add a second Clock: every Clock counts from the same bar 1. |
| [Clock Divide](loom.clock.divide.md) | `loom.clock.divide` | With Offset 0 it fires on the first clock after the start or a reset, then once every Division clocks. Offset makes each firing later: with Division 4 and Offset 3 it fires on the 4th, 8th, and 12th clock. |
| [Clock to Phase](loom.phase.from-clock.md) | `loom.phase.from-clock` | Turns a steady clock's triggers into a phase, one cycle per trigger. Patch Phase Scale and Phase Trigger after it to multiply the clock. |
| [Counter](loom.clock.counter.md) | `loom.clock.counter` | Moves one step on each trigger and starts again after the last, and after a reset the first trigger plays step 1. The phase gives the step to Step Select, a sequencer, or any module that reads a phase. |
| [Coupled Phases](loom.phase.coupled.md) | `loom.phase.coupled` | Four phases at their own rates that pull one another forward each time one wraps. With no pull they drift apart; with more, they fall into step. |
| [Euclidean Rhythm](loom.gate.euclidean.md) | `loom.gate.euclidean` | Spreads a number of hits as evenly as possible over a number of steps, driven by a phase or a clock. A cable in the phase input drives it in either mode. |
| [Gate Shaper](loom.gate.shaper.md) | `loom.gate.shaper` | Gives each gate a set length, delays it, or both. It also fires when the gate starts and when it ends. |
| [Markov](loom.seq.markov.md) | `loom.seq.markov` | Plays a line in the patch scale that moves as melodies do, each note picked from a style (Folk, Hymn, Song, or Wide) and from what you teach it. What it learns is not saved yet: reopening or Panic forgets it. |
| [Multi-Lane Sequencer](loom.seq.lanes.md) | `loom.seq.lanes` | Four rows of steps, each with its own length and rate, that drift against each other and line up again. |
| [Phase](loom.phase.generator.md) | `loom.phase.generator` | A phase generator: a ramp from 0 to 1 at a pitch, to share between oscillators or to bend. |
| [Phase Mirror](loom.phase.mirror.md) | `loom.phase.mirror` | Runs a phase forward in the first half of its cycle and backward in the second, at twice the speed. |
| [Phase Reset](loom.phase.reset.md) | `loom.phase.reset` | Restarts a phase at zero on a trigger. After that, the phase moves at the input's speed. |
| [Phase Reverse](loom.phase.reverse.md) | `loom.phase.reverse` | Runs a phase backward, at the same speed. An input of 0 stays 0, so the cycles still line up. |
| [Phase Scale](loom.phase.ratio.md) | `loom.phase.ratio` | Runs a phase at a ratio of its speed, multiply / divide, locked to the input. With no cable it follows the bar. |
| [Phase Shift](loom.phase.shift.md) | `loom.phase.shift` | Moves a phase along its cycle, at the same speed. Put it before a Phase Trigger to fire at a chosen point. |
| [Phase Split](loom.phase.split.md) | `loom.phase.split` | Divides each cycle of a phase into equal parts, and gives each part a phase of its own that runs from 0 to 1 across it. With no cable it splits the bar. |
| [Phase Trigger](loom.phase.trigger.md) | `loom.phase.trigger` | Fires a trigger each time the phase wraps, forward or backward. |
| [Phase Warp](loom.phase.warp.md) | `loom.phase.warp` | Speeds a phase up and slows it down inside its cycle. The cycles still line up. |
| [Phase Wrap and Fold](loom.phase.wrap.md) | `loom.phase.wrap` | Brings any signal into the phase range, 0 to 1. Wrap goes round the edge; fold turns back at the edges. |
| [Quantise to Clock](loom.clock.quantise.md) | `loom.clock.quantise` | Holds a trigger or a gate until the next grid point, so a launch lands on time. In Phase mode with no phase cable, the grid is the bar line, or each part of the bar set by Steps. |
| [Repeater](loom.gate.repeater.md) | `loom.gate.repeater` | Repeats a gate at a set spacing while it is high, or fires a burst of a set count from each rising edge. The first repeat fires on the edge itself. |
| [Span Phase](loom.phase.span.md) | `loom.phase.span` | A phase that runs once across a number of bars, counted from bar 1, so it has the same value at the same place in the song after any stop, jump, or reset. |
| [Start and Reset Hub](loom.clock.start-reset.md) | `loom.clock.start-reset` | Turns a run gate and a reset into start, stop, and reset triggers for many modules, and resets them all once, a set time after the patch opens. With no cables it follows the transport. |
| [Step Select](loom.gate.step-select.md) | `loom.gate.step-select` | Divides a phase into equal steps, with one gate for each. Exactly one gate is high at a time, or none while it is not enabled. |
| [Transport](loom.clock.transport.md) | `loom.clock.transport` | The patch's tempo, time signature, and play state. Every patch has exactly one. |

## Notes and pitch

| Module | ID | Description |
|---|---|---|
| [Arpeggiator](loom.note.arpeggiator.md) | `loom.note.arpeggiator` | Plays the held notes one at a time, in a pattern, at a rate. |
| [Chord](loom.note.chord.md) | `loom.note.chord` | Plays a progression of chords from its own lane, as notes on several voices. |
| [Note Filter](loom.note.filter.md) | `loom.note.filter` | Passes notes inside a pitch and velocity range on one gate, and the rest on another. |
| [Note Hold](loom.note.hold.md) | `loom.note.hold` | Sets or scales how long notes last, or keeps them sounding after the keys are released. |
| [Note Repeat](loom.note.repeat.md) | `loom.note.repeat` | Repeats notes as fading echoes, at a steady rate while held, or faster or slower each time like a bouncing ball. |
| [Note Variation](loom.note.variation.md) | `loom.note.variation` | Small random changes to each note: whether it plays, how late it starts, its velocity, and its pitch. |
| [Pitch Constant](loom.pitch.constant.md) | `loom.pitch.constant` | Outputs a fixed pitch, set in semitones from middle C. |
| [Pitch Math](loom.pitch.math.md) | `loom.pitch.math` | Moves a pitch by scale steps, octaves, semitones, or a ratio, adds a second pitch, and gives a pair spread around it. |
| [Pitch Quantiser](loom.pitch.quantise.md) | `loom.pitch.quantise` | Snaps a pitch to the nearest note of a scale, and pulses when the note changes. |
| [Scale and Tuning](loom.pitch.scale.md) | `loom.pitch.scale` | Holds the patch's tuning and up to eight scales, and switches the active scale on a trigger. Pitch modules that follow the patch scale use the new scale on the same sample. |
| [Strum](loom.note.strum.md) | `loom.note.strum` | Spreads the notes of a chord in time, from low to high or high to low. |

## Logic and math

| Module | ID | Description |
|---|---|---|
| [Add](loom.math.add.md) | `loom.math.add` | Adds two signals. To add a fixed amount, use Scale's offset or a Constant. |
| [Bits to Number](loom.logic.from-bits.md) | `loom.logic.from-bits` | Turns one gate per bit into a number from 0 to 1: the code of the high bits, divided by 2 to the power of the bits. |
| [Compare](loom.logic.compare.md) | `loom.logic.compare` | Compares signals A and B: a gate while A is above, below, equal to, or near B, or one short pulse when A crosses B, with hysteresis to stop chatter. |
| [Constant](loom.math.constant.md) | `loom.math.constant` | Outputs a constant value. Useful for pitch offsets, gates, and testing. |
| [Convert](loom.math.convert.md) | `loom.math.convert` | Converts between decibels and level, and between pitch and frequency in Hz. |
| [Divide](loom.math.divide.md) | `loom.math.divide` | Divides signal A by signal B. Outputs 0 while B is near zero. |
| [Function](loom.math.function.md) | `loom.math.function` | Applies one chosen function to A, and to B where it takes two values: power, root, exponential, logarithm, rounding, absolute value, sign, minimum, maximum, mean, sine, or cosine. |
| [Logic](loom.logic.logic.md) | `loom.logic.logic` | Combines up to four gates with And, Or, or Xor; only inputs with a cable count. Invert gives Nand, Nor, Xnor, and Not. |
| [Memory](loom.logic.memory.md) | `loom.logic.memory` | Remembers a gate, in set and reset, toggle, or data mode, where it takes A on each rising edge of B, as a D flip-flop does. In set and reset or toggle mode, reset wins a tie. |
| [Multiply](loom.math.multiply.md) | `loom.math.multiply` | Multiplies two signals, for ring modulation or to shape one signal by another. For loudness use Amplifier; to scale by a fixed amount use Scale, or set an assignment's depth. |
| [Number to Bits](loom.logic.to-bits.md) | `loom.logic.to-bits` | Turns a number from 0 to 1 into one gate per bit: the code is the number times 2 to the power of the bits, rounded down. |
| [Shift Register](loom.logic.shift-register.md) | `loom.logic.shift-register` | Passes gates or values down a chain of stages on each clock, and adds the first eight into a stepped value. In a loop the last stage feeds the first, and Change sets the chance that it changes on the way round. |
| [State Machine](loom.logic.state-machine.md) | `loom.logic.state-machine` | Moves between numbered states when an event rises, by a table of moves, with one gate out per state. At first, event 1 steps through the states in turn. |
| [Subtract](loom.math.subtract.md) | `loom.math.subtract` | Subtracts signal B from signal A. |
| [Value Stack](loom.logic.value-stack.md) | `loom.logic.value-stack` | Stores values on a trigger and gives them back on another, oldest first or newest first. On one frame it clears, then pops, then pushes. |

## Level and routing

| Module | ID | Description |
|---|---|---|
| [1-Sample Delay](loom.route.one-sample-delay.md) | `loom.route.one-sample-delay` | Delays the input by one sample. Marks where a feedback loop is broken. |
| [Amplifier](loom.level.amplifier.md) | `loom.level.amplifier` | Scales a signal by a control signal, with a linear or exponential response. |
| [Clamp](loom.level.clamp.md) | `loom.level.clamp` | Limits a signal to the range between two limits. NaN becomes 0 first, so Clamp makes a signal safe. |
| [Crossfade](loom.mix.crossfade.md) | `loom.mix.crossfade` | Blends two signals. Equal power keeps the loudness of audio steady; linear is exact for control signals. |
| [Distributor](loom.route.distributor.md) | `loom.route.distributor` | Sends one input to one of up to eight outputs: the next on a trigger, the one a value points at, or one at random. |
| [Join](loom.mix.join.md) | `loom.mix.join` | Combines two signals into a stereo cable. |
| [Level Constant](loom.level.constant.md) | `loom.level.constant` | Outputs a fixed level, set in decibels. 0 dB is a factor of 1. |
| [Matrix](loom.route.matrix.md) | `loom.route.matrix` | Connects four inputs to four outputs, with a level and a mute at each crossing. A trigger turns every input one output on. |
| [Mid/Side Join](loom.mix.mid-side-join.md) | `loom.mix.mid-side-join` | Makes a stereo cable from a mid part and a side part: left is mid plus side, right is mid minus side. |
| [Mid/Side Split](loom.mix.mid-side-split.md) | `loom.mix.mid-side-split` | Turns a stereo cable into its mid part, what both sides share, and its side part, how they differ. |
| [Mixer](loom.mix.mixer.md) | `loom.mix.mixer` | Adds four signals, each with its own level, mute, and solo. For pan, use Stereo Mixer. |
| [Mute](loom.route.mute.md) | `loom.route.mute` | Silences a signal while its button is on, with a fade out and a fade in so it never clicks. While a cable is in the gate, the gate decides instead. |
| [Pan](loom.mix.pan.md) | `loom.mix.pan` | Places a sound between left and right, keeping its loudness. A stereo cable is balanced instead. |
| [Receive](loom.route.receive.md) | `loom.route.receive` | Plays the input of the Send of the same name on this level of the patch, as a cable would. With no Send of its name, it outputs 0. |
| [Remap](loom.level.remap.md) | `loom.level.remap` | Maps a range of input values onto a range of output values; with the defaults it turns bipolar into unipolar. |
| [Scale](loom.level.factor-offset.md) | `loom.level.factor-offset` | Multiplies a signal by a factor and adds an offset: an attenuverter, which is a depth knob that can also flip a signal. To map one range onto another, use Remap. |
| [Selector](loom.route.selector.md) | `loom.route.selector` | Picks one of up to eight inputs: the next on a trigger, the one a value points at, or one at random. |
| [Send](loom.route.send.md) | `loom.route.send` | Passes its input, with no cable, to every Receive of the same name on this level of the patch. The name is set in the inspector. |
| [Slew](loom.level.slew.md) | `loom.level.slew` | Limits how fast a signal can rise and fall. Times are per 1.0 of change: the same speed on any signal; a larger jump takes longer. |
| [Split](loom.mix.split.md) | `loom.mix.split` | Separates a stereo cable into its two sides. |
| [Stereo Mixer](loom.mix.stereo.md) | `loom.mix.stereo` | Adds four signals into a stereo mix, each with its own level, mute, and pan, which balances a stereo input. For a mix with no pan, use Mixer. |
| [Voice Assigner](loom.voice.assign.md) | `loom.voice.assign` | Gives notes from any source to this module's own voices, with unison. |
| [Voice Merge](loom.voice.merge.md) | `loom.voice.merge` | Sums or averages voices, or follows one voice selected by its gate. |
| [Voice Split](loom.voice.split.md) | `loom.voice.split` | Takes the voices of a bundle out on separate outputs, from voice First on. For the two sides of a stereo cable, use Split. |
| [Voice Spread](loom.voice.spread.md) | `loom.voice.spread` | Gives each voice its own offset from one control. On a one-voice cable it does nothing. |
| [Width](loom.mix.width.md) | `loom.mix.width` | Makes a stereo sound narrower or wider, keeping what both sides share where it is. A mono cable passes unchanged. |

## Interface

| Module | ID | Description |
|---|---|---|
| [Audio In](loom.io.audio-in.md) | `loom.io.audio-in` | Brings a pair of channels from the selected audio input into the patch. |
| [Audio Out](loom.io.audio-out.md) | `loom.io.audio-out` | Sends a mono or stereo signal to the audio output. |
| [Button](loom.control.button.md) | `loom.control.button` | Sends a gate from a large button. Toggle keeps it on; Momentary is high only while held. |
| [Key State](loom.io.key-state.md) | `loom.io.key-state` | Reports whether one key is held on the MIDI input, whether any key is, and how many are. |
| [Keyboard](loom.control.keyboard.md) | `loom.control.keyboard` | A piano keyboard on the tile. Pressing keys plays notes on its own voices. |
| [Level Meter](loom.display.meter.md) | `loom.display.meter` | Shows the peak and RMS level of its input. Passes the input through unchanged. |
| [MIDI Controller](loom.io.midi-controller.md) | `loom.io.midi-controller` | Turns a MIDI controller, the pitch bend, or channel aftertouch into a signal. Controllers and aftertouch go from 0 to 1, bend from -1 to 1. |
| [MIDI Note](loom.io.midi-note.md) | `loom.io.midi-note` | Allocates MIDI notes to voices, with pitch bend, pressure, and timbre. |
| [Macro](loom.control.macro.md) | `loom.control.macro` | One knob whose value is a signal. Assign it to many parameters, so one knob shapes a whole sound. |
| [Note Monitor](loom.display.note-monitor.md) | `loom.display.note-monitor` | Shows the last note and the last controller the MIDI input sent, to check a setup. |
| [Number](loom.display.number.md) | `loom.display.number` | A readout that shows its input as a number: a value, a pitch as a note or in Hz, or a level in dB. Passes the input through unchanged. |
| [Patch Input](loom.struct.input.md) | `loom.struct.input` | An input port of a sub-patch. Inside a sub-patch, cables into the port continue from here; at the top level it outputs silence. |
| [Patch Output](loom.struct.output.md) | `loom.struct.output` | An output port of a sub-patch. Inside a sub-patch, the cable into it continues out of the port; at the top level it does nothing. |
| [Scope](loom.display.scope.md) | `loom.display.scope` | Shows its input over time. Passes the input through unchanged. |
| [Spectrum](loom.display.spectrum.md) | `loom.display.spectrum` | Shows the frequency content of its input. Passes the input through unchanged. |
| [XY Pad](loom.control.xy-pad.md) | `loom.control.xy-pad` | A point on a square: its X and Y, and four corner levels that blend at a steady loudness. |
| [XY Scope](loom.display.xy.md) | `loom.display.xy` | Shows one signal against another. Passes both inputs through unchanged. |

## Slot roles

| Role | ID | Description |
|---|---|---|
| [Effect](loom.role.effect.md) | `loom.role.effect` | Processes audio. |
| [Envelope](loom.role.envelope.md) | `loom.role.envelope` | Makes a level that rises when a gate goes high and falls when it goes low. |
| [Filter](loom.role.filter.md) | `loom.role.filter` | Shapes the spectrum of a signal around a cutoff frequency. |
| [Modulator](loom.role.modulator.md) | `loom.role.modulator` | Makes a moving level to modulate parameters with. |
| [Shaper](loom.role.shaper.md) | `loom.role.shaper` | Distorts a signal. |
| [Sound source](loom.role.source.md) | `loom.role.source` | Makes a sound. An oscillator plays at its pitch, or follows a phase cable; phase mod moves where its wave is read, and sync restarts it. |
| [Voice](loom.role.voice.md) | `loom.role.voice` | Plays one note from a pitch, a gate, and a velocity. |
