# Sound Sources Specification

Sources that are not a single shape read from a phase: a sweep between two frequencies, a body that rings when struck, a tone built from many sine partials, and chaos at audio rate. For players who want a test tone, a riser, a bell, or an organ they can shape partial by partial.

- **Kind:** living specification.
- **Status:** Proposed (draft for Brylie), 2026-12-12. No section is Agreed. Each section's open points are on the M3 sources question list.
- **Use case and requirements:** UC1, FR-LIB-02, FR-LIB-15. Catalogue entries MT-SRC-03, MT-SRC-04, MT-SRC-05, MT-SRC-06 ([sound sources](../product/module-catalogue/sound-sources.md)).
- **Builds on:** [Oscillators](oscillators.md) (the own phase, `pitch`, `phase`, `phase_mod`, `tune`, `octave`), [DSP algorithms](dsp-algorithms.md), [Filters](filters.md) (the Comb Filter's peak level rule).
- **Background:** [additive synthesis](../learn/additive-synthesis.md), [modal synthesis](../learn/modal-synthesis.md), [phase and cycles](../learn/phase-and-cycles.md), [pitch](../learn/pitch.md).
- **Issues:** [#1005](https://github.com/brylie/LoomDSP/issues/1005).
- **Code:** not built yet. Algorithms go in `crates/loom-dsp/src/` (`sweep`, `modal`, `additive`), modules in `crates/loom-modules/src/osc.rs` and `filter.rs`.

## Goal

> I trigger a sweep from 20 Hz to 20 kHz through a filter and look at its response. I strike a bar and hear it ring, then change it to a membrane. I build an organ tone from sixteen partials, then stretch them until it sounds like a bell.

## Swept sine (MT-SRC-05)

**Status:** Proposed (draft for Brylie).

`loom.osc.sweep`, Oscillator. A sine whose frequency moves from a start to an end over a set time, once per trigger.

**Theory.** An exponential sweep spends the same time in every octave. Its phase, in cycles, is `φ(t) = f1 T / ln(f2/f1) · (exp(t ln(f2/f1) / T) - 1)`, so its frequency `dφ/dt` is `f1` at `t = 0` and `f2` at `t = T` (A. Farina, "Simultaneous Measurement of Impulse Response and Distortion with a Swept-Sine Technique", 108th AES Convention, 2000, preprint 5093). A linear sweep's phase is `φ(t) = f1 t + (f2 - f1) t² / (2T)`. Both start at phase 0, so the output starts at 0.

| | Name | Signal | With no cable | What it does |
|---|---|---|---|---|
| Input | `trigger` | gate | Playing | A rising edge starts a sweep. |
| Input | `start` | pitch | 0 | Adds to the Start knob, at 0.1 per octave. |
| Input | `end` | pitch | 0 | Adds to the End knob, at 0.1 per octave. |
| Output | `out` | audio | | The sweep, from -1 to 1. 0 between sweeps. |
| Output | `done` | trigger | | Fires on the frame a sweep stops. |
| Output | `progress` | phase | | How far through the sweep, from 0 to 1. |

| Parameter | Range | Default | Notes |
|---|---|---|---|
| Start (`start`) | 20 Hz to 20 kHz, logarithmic | 20 Hz | The frequency at the start. |
| End (`end`) | 20 Hz to 20 kHz, logarithmic | 20 kHz | The frequency at the end. Below Start, the sweep falls. |
| Time (`time`) | 0.01 to 60 s, logarithmic | 10 s | How long from start to end. |
| Shape (`shape`) | Exponential, Linear | Exponential | Equal time per octave, or equal time per hertz. A select list. |

Rules:

1. **The phase is the closed form,** worked out in `f64` from the frames since the trigger, never added up step by step. *Why:* a measurement divides by the sweep it expects, so the sweep must be that sweep, at any length and any block size.
2. **Start, End, Time, and Shape are read at the trigger and held for the sweep.** *Why:* the closed form needs fixed values; a knob turned mid-sweep would bend it. The next trigger reads them again.
3. **The sweep ends at the end of its last cycle.** At `t = T` it plays on until its phase reaches the next whole cycle, then stops at 0, and `done` fires on that frame. *Why:* a sine stopped mid-cycle clicks. At the end frequency the extra time is at most one period.
4. **A trigger during a sweep starts a new one at once,** from phase 0. *Why:* a riser retriggered on the beat must start on the beat. Patch `done` into `trigger` to loop with no jump.
5. **Frequencies are held below 0.49 of the sample rate,** as `Phasor::step_for` holds every step. *Why:* above half the rate the sine folds back as a lower tone.
6. **`progress` holds at its last place between sweeps** and starts at 0 with each one. *Why:* a Remap or an Amplifier fed from it then holds its end value, as a fade should.
7. **`trigger` is normalled to Playing,** so the sweep starts when the transport starts. **Open for Brylie:** this (recommended, so one module makes sound), or no normal.
8. **Why a module, not a patch.** A ramp into a Sine's `pitch` already sweeps exponentially. This module earns its place by the exact closed-form phase, the clean end at a zero crossing, and the `done` and `progress` outputs that a test or a riser needs. **Open for Brylie:** keep it (recommended) or ship a patch.
9. **Face:** none yet. It takes the Time trace archetype when that is built.

## Modal resonator (MT-SRC-06)

**Status:** Proposed (draft for Brylie).

`loom.filter.modal`, Filter (Q7: or `osc`). A bank of 16 tuned resonances, the modes of a body, that ring when the input strikes them.

**Theory.** A struck body vibrates as a sum of modes. Each mode is a damped sine at its own frequency, and a mode is a two-pole resonator (J. O. Smith III, *Physical Audio Signal Processing*, 2010, "Modal Synthesis"). Each mode here is the complex one-pole form: a state `s` that turns by `r e^{iω}` each sample and takes the input on its real part, read from its imaginary part (M. Mathews and J. O. Smith, "Methods for Synthesizing Very High Q Parametrically Well Behaved Two Pole Filters", Stockholm Music Acoustics Conference, 2003). Its frequency and decay can move every sample and it stays stable while `r < 1`. The body sets the ratios of the mode frequencies.

| Body | Mode ratios (lowest 16) | Source |
|---|---|---|
| String | 1, 2, 3, ... 16 | Ideal string: harmonic |
| Bar | `(β_n / β_1)²`, with `β_n` the roots of `cos β cosh β = 1`: 1, 2.76, 5.40, 8.93, ... | Free-free beam (Euler-Bernoulli): B. E. Anderson, *Proc. Mtgs. Acoust.* 29, 025004, 2016, equations 8 and 9 (Read, to two decimals) |
| Plate | `(m² + n²) / 2`, distinct values sorted: 1, 2.5, 4, 5, 6.5, 8.5, 9, 10, 12.5, 13, 14.5, 16, 17, 18.5, 20, 20.5 | Square plate, simply supported (Kirchhoff): first principles, since its frequency goes as `m² + n²`. A. W. Leissa, *Vibration of Plates*, NASA SP-160, 1969, states it; not read yet (its scan did not open) |
| Membrane | `j_mn / j_01`, the zeros of the Bessel functions `J_m`, sorted: 1, 1.593, 2.136, 2.295, 2.653, 2.917, 3.155, 3.500, 3.599, ... | Ideal circular membrane. Zeros from E. W. Weisstein, "Bessel Function Zeros", MathWorld, which cites M. Abramowitz and I. A. Stegun, *Handbook of Mathematical Functions*, table 9.5 (MathWorld Read; Abramowitz and Stegun Record) |
| Tube | 1, 3, 5, ... 31 | Tube closed at one end: odd harmonics |

A test works the Bar's and the Membrane's ratios out again from their equations, to more digits than the sources give. Each source goes into [DSP algorithms](dsp-algorithms.md#algorithms-and-sources) when the module is built.

| | Name | Signal | With no cable | What it does |
|---|---|---|---|---|
| Input | `in` | audio | 0 | What strikes the body: a click, a short burst of noise, or any sound. |
| Input | `frequency` | pitch | 0 | Adds to the Frequency knob, at 0.1 per octave. |
| Output | `out` | audio | | The ringing body. |

| Parameter | Range | Default | Notes |
|---|---|---|---|
| Body (`body`) | String, Bar, Plate, Membrane, Tube | Bar | A select list. |
| Frequency (`frequency`) | 20 Hz to 5 kHz, logarithmic | 220 Hz | The lowest mode. |
| Decay (`decay`) | 0.01 to 30 s, logarithmic | 2 s | The time the lowest mode takes to fall 60 dB. |
| Damping (`damping`) | 0 to 1, shown as a percent | 0.5 | How much faster the higher modes die. |
| Brightness (`brightness`) | -1 to 1, shown as a percent | 0 | Tilts the modes' levels towards the low or the high ones. |

Rules:

10. **Mode `m` falls 60 dB in `decay · (f_1 / f_m)^damping`.** At Damping 0 every mode rings as long as the lowest; at 1 a mode twice as high dies twice as fast. *Why:* losses grow with frequency in most real bodies, and one control covers the range from glassy to woody.
11. **Mode `m`'s level is `(f_m / f_1)^(brightness - 1)`.** At 0 a mode's level falls as its frequency rises; at 1 every mode is equal; at -1 it falls as the square. *Why:* one control from dull to bright, with the default near a struck body.
12. **The peaks are at the input's level.** Each mode's gain at its own frequency is its level, and the sum is divided by the sum of the levels, as the Comb Filter's highest peak is at the input's level ([filters](filters.md)). *Why:* turning Decay up makes the ring longer, not louder.
13. **Modes above 0.45 of the sample rate fade out** and are silent from 0.5. *Why:* a mode above half the rate folds back; a fade, not a cut, means a sweep of Frequency never clicks.
14. **Each mode flushes itself to 0** below a level of 1e-20. *Why:* a long decay reaches numbers too small for the CPU to handle quickly, and WebAssembly cannot turn on flush-to-zero ([DSP algorithms](dsp-algorithms.md#what-a-caller-must-do)).
15. **Frequency and Decay are smoothed; a change of Body is not.** The modes keep their state when the body changes, so the ring jumps in pitch, not in level. *Why:* the complex form keeps its amplitude while its frequency moves.
16. **No strike position in M3.** **Open for Brylie:** leave it out (recommended; Brightness covers the main effect) or add it for String and Tube, where it is `sin(m π x)`.
17. **Face:** the Response curve archetype, its peaks at the modes.

## Additive oscillator (MT-SRC-03)

**Status:** Proposed (draft for Brylie).

`loom.osc.additive`, Oscillator. A tone built from up to 64 sine partials, with their levels set by a few controls.

**Theory.** Any periodic wave is a sum of sines at whole multiples of its frequency (J. O. Smith III, *Spectral Audio Signal Processing*, 2011). With levels `1/k` the sum is a saw; with only the odd partials it is a square. A stiff string's partials sit above the whole multiples, at `k f_0 sqrt(1 + B k²)` (H. Fletcher, "Normal Vibration Frequencies of a Stiff Piano String", *J. Acoust. Soc. Am.* 36(1), 1964).

It has the oscillators' ports and knobs: `pitch`, `phase`, `phase_mod`, `tune`, `octave`, and `out` ([oscillators](oscillators.md#behaviour)), and follows their rules 1 to 17.

| Parameter | Range | Default | Notes |
|---|---|---|---|
| Partials (`partials`) | 1 to 64, whole | 16 | How many partials. |
| Slope (`slope`) | -12 to 0 dB per octave | -6 dB/oct | How the level falls with the partial's number. -6 is a saw's slope. |
| Even (`even`) | 0 to 1, shown as a percent | 1 | The even partials' share of their level. 0 leaves the odd ones: hollow, like a square. |
| Stretch (`stretch`) | 0 to 1, shown as a percent | 0 | Moves the partials above the whole multiples, from in tune to bell-like. |
| Drift (`drift`) | 0 to 1, shown as a percent | 0 | Slow seeded wandering of each partial's pitch, up to ±10 cents. |
| Seed (`seed`) | 1 to 65,535 | 1 | Picks the drift. In the inspector. |

Rules:

18. **The wave is `(2/π) Σ a_k sin(2π θ_k)`,** with `a_k = k^(slope/6.02)`, times Even for even `k`. So at Slope -6 and Even 1 it is the Fourier series of a falling saw, and at Even 0 of a square. Like Wavetable, it can pass 1 slightly near an edge (the Gibbs overshoot). *Why:* tests can check it against known series, and its level matches the other shapes.
19. **In tune and still, the partials come from one phase.** With Stretch and Drift at 0, `θ_k = k θ`, and the sines come from the recurrence `sin kx = 2 cos x · sin (k-1)x - sin (k-2)x`, worked out in `f64`: one sine and one cosine a sample for any number of partials. *Why:* cost, and a phase cable reads them exactly. The recurrence's error grows with `k`, so it runs in `f64`, and a test checks 64 partials against 64 sines within 1e-5.
20. **Stretched or drifting partials each run their own phase.** A partial at a frequency that is not a whole multiple cannot be read from one wrapping phase, because a fraction of a cycle times a non-whole number jumps at the wrap. Each partial then runs its own `f64` phase at `k f_0 sqrt(1 + B k²) / sqrt(1 + B)` times its drift, with `B = 0.001 · stretch²`; dividing by `sqrt(1 + B)` keeps partial 1 at the pitch. Partial 1 never drifts. *Why:* the pitch stays where the player set it.
21. **With a phase cable, the partials are whole multiples of it,** and Stretch and Drift do nothing; the help says so. *Why:* a cable replaces the own phase ([oscillators](oscillators.md#rules), rule 2), and only whole multiples can be read from it. This departs from the knobs elsewhere, which keep working: **Open for Brylie**, with the alternative of Stretch on a cable as a phase-step estimate.
22. **`phase_mod` moves every partial's read position,** partial `k` by `k` times as much (its frequency ratio, when stretched). *Why:* it then moves the whole wave, as on the other oscillators (rule 10).
23. **Partials above 0.45 of the sample rate fade out** and are silent from 0.5. *Why:* a partial above half the rate folds back, and a fade means a pitch sweep never clicks as a partial crosses.
24. **A change of Partials fades the partial that comes or goes over 5 ms.** *Why:* a partial that appears at full level clicks.
25. **No Quality setting.** The fade near half the rate always runs, so a High level would have nothing to add. The catalogue's Quality trait is dropped. **Open for Brylie.**
26. **Per-partial levels are not in M3.** A Curve slot, a level drawn over the partial number, is Proposed for later. **Open for Brylie:** this (recommended) or the Curve slot now.
27. **Drift repeats from its seed:** each partial's offset is a `random::Drift` with a period of 2 s, from its own stream (Seed trait, TR-07).
28. **Face:** the Response curve archetype, a bar per partial.

## Chaotic source (MT-SRC-04)

**Status:** Proposed stub (draft for Brylie). It waits for the chaotic systems of [living systems](living-systems.md) ([#995](https://github.com/brylie/LoomDSP/issues/995), its second part): exact trigonometry, the fixed system-time `Stepper`, and the Lorenz, Hénon, and logistic systems in `loom-dsp`. No one builds that part yet.

`loom.osc.chaos`, Oscillator. One system at a time, chosen from a select list (Logistic, Hénon, Lorenz), run at audio rate and scaled to -1 to 1, its speed set by `pitch`. It shares the algorithms of Attractor (MT-MOD-06) and Iterated map (MT-MOD-11), and the same determinism rules: `f64` state, exact operations only, and a fixed step in system time. **Open for Brylie:** build it once that part lands, or move it to M4 (recommended if it does not land this weekend). Stochastic waveforms, the catalogue's third kind, are Proposed for later.

## Acceptance criteria

- [ ] Swept sine: the frequency, from the phase difference, matches the closed form at the start, the middle, and the end, for both shapes.
- [ ] Swept sine: an exponential sweep takes the same time for each octave, within one frame.
- [ ] Swept sine: the output ends at a zero crossing, and `done` fires on that frame, at 44.1 and 48 kHz.
- [ ] Modal resonator: each mode's frequency and 60 dB time, measured from an impulse, match the settings within 0.5 cent and 5%.
- [ ] Modal resonator: the Bar's and the Membrane's ratios, worked out from their equations, match the table to 4 digits.
- [ ] Modal resonator: a fast sweep of Frequency keeps the output bounded, and silence after the decay reaches exactly 0.
- [ ] Additive oscillator: at Slope -6 it matches the saw's Fourier series, and at Even 0 the square's, within 1e-5, at 64 partials.
- [ ] Additive oscillator: no partial above half the sample rate is in the spectrum.
- [ ] Additive oscillator: with a phase cable, Stretch and Drift change nothing, bit for bit.
- [ ] Each module: a reference render at block sizes 1, 77, and 512, a help page, a module sheet, and its catalogue row.

## Out of scope

- A strike position on the Modal resonator (rule 16).
- Per-partial levels on the Additive oscillator (rule 26).
- The Chaotic source, until its algorithms land.
- A synced or phase-driven Time on the Swept sine (the Timebase trait's other modes), as for Fractal Noise.
