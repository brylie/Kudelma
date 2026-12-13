# Sound Sources Specification

Sources that are not a plain oscillator: a sine that sweeps from one frequency to another, a bank of modes that rings like a body, a tone built from many partials, and the signal of a chaotic system. For players who want a sound with a shape of its own from one module, and for anyone who needs a test signal.

- **Kind:** living specification.
- **Status:** Swept sine and Modal resonator Implemented, 2026-12-13, as agreed with the navigator that day (M3, [#1005](https://github.com/brylie/LoomDSP/issues/1005)). Additive oscillator and Chaotic source follow in their own sections.
- **Use case and requirements:** UC1, FR-LIB-01, FR-LIB-15 (modal resonator), NFR-SND-03.
- **Background:** [phase and cycles](../learn/phase-and-cycles.md), [pitch at 0.1 per octave](../learn/pitch.md), [block-size invariance](../learn/block-size-invariance.md).
- **Issues:** [#1005](https://github.com/brylie/LoomDSP/issues/1005).
- **Code:** algorithms in `crates/loom-dsp/src/sweep.rs` and `crates/loom-dsp/src/modal.rs`; modules in `crates/loom-modules/src/osc/sweep.rs` and `crates/loom-modules/src/osc/modal.rs`.

## Goal

> I want one module that makes a sound with nothing patched, and does something a plain oscillator cannot: rises like a riser, rings like a bar, or never quite repeats.

## Rules for these sources

1. **Each makes a sound with nothing patched** (ADR-0043). Every input reads its declared default, and the module runs from the first frame, as every module enters its first step on the first frame. *Why:* a player adds a source and hears it at once.
2. **Algorithms live in `loom-dsp`** (ADR-0035), with tests against their theory. The modules add ports, parameter mapping, and guards.
3. **Counted in frames,** never in blocks (hard rule 2).
4. **A bound for any input** (ADR-0037). Each section names its bound. A setting or input that is not a finite number moves nothing.
5. **State is handed over on a swap** (ADR-0022): each module's state is plain data that `copy_state` copies.

## Swept sine (MT-SRC-05)

`loom.osc.sweep`, Oscillator. A sine whose frequency moves from Start to End over a set time, for test signals, risers, and effects.

**Theory.** An exponential sweep (A. Farina, "Simultaneous Measurement of Impulse Response and Distortion with a Swept-Sine Technique", 108th AES Convention, 2000) spends the same time on each octave: at position `p` from 0 to 1 through the sweep, its frequency is `f(p) = Start × (End / Start)^p`. A linear sweep (J. O. Smith, *Mathematics of the Discrete Fourier Transform*, 2nd ed., 2007, the linear chirp) spends the same time on each hertz: `f(p) = Start + (End − Start) × p`. The wave is `sin(2π φ)`, where the wave's phase `φ` rises by `f / sample rate` each frame. The module takes `φ` from that sum, frame by frame, not from the closed form Farina gives, so the frequency can change mid-sweep and the wave never jumps.

| Port | Kind | Unpatched | What it does |
|---|---|---|---|
| Trigger (`trigger`) | Gate in | 0 | A rising edge starts the sweep again from Start. |
| Phase (`phase`) | Phase in | Own position | The position in the sweep, 0 to 1. A cable replaces the own position. |
| Out (`out`) | Audio out, −1 to 1 | | The sine. |
| Done (`done`) | Trigger out | | Fires when the sweep reaches End. Not named End, which is the parameter. |
| Pitch (`pitch`) | Pitch out | | The frequency now, at 0.1 per octave, so a filter can follow the sweep. |

| Parameter | Range | Default | Notes |
|---|---|---|---|
| Start (`start`) | 1 Hz to 20 kHz, logarithmic | 20 Hz | The frequency at position 0. |
| End (`end`) | 1 Hz to 20 kHz, logarithmic | 20 kHz | The frequency at position 1. End below Start sweeps down. |
| Time (`time`) | 10 ms to 60 s, logarithmic | 2 s | How long one sweep takes on the own position. |
| Curve (`curve`) | Exponential, Linear | Exponential | Equal time per octave, or per hertz. |
| Repeat (`repeat`) | Loop, Once | Loop | What the own position does at End. |

Rules:

1. **It runs from the first frame.** With nothing patched, the own position starts at 0 on the first frame and rises by `1 / (Time × sample rate)` each frame. *Why:* a source makes a sound with nothing patched (rule 1 above). The trigger reads 0 with no cable, so nothing restarts it.
2. **Loop starts again at Start,** and `done` fires on that frame. The position wraps, carrying what passed 1, so the sweeps keep their length at any sample rate.
3. **The wave never steps.** A loop, a trigger, and a change of any setting change only the frequency, never the wave's phase `φ`, so the output is continuous. *Why:* the jump from End back to Start must not click (navigator, 2026-12-13: no fade, keep the phase continuous). There is no fade at either end: as a test signal the sweep stays exact, and a patch can shape it with an envelope.
4. **Once sweeps once, then falls silent.** At End, `done` fires, and the sine keeps End's frequency until its phase reaches the next zero crossing (`φ` at a whole or half cycle). The output is then 0 until a trigger. *Why:* stopping mid-cycle would be a step in the wave. With nothing patched, Once sweeps once from load.
5. **A trigger restarts the own position in both modes.** A rising edge sets the position to 0. After a silent Once, the wave starts from `φ = 0`, so it starts without a step.
6. **A phase cable replaces the own position,** like a normalled jack. The position is the cable wrapped to 0 to 1, and `done` fires when it wraps: a jump of more than half in either direction, so a phase running backward wraps too, and on the first frame only at position 0. This is the shared wrap rule (`WrapDetector`, [phase and cycles](../learn/phase-and-cycles.md)), so `done` counts the same cycles as every other module that follows a phase. `trigger`, `time`, and `repeat` do nothing while the cable is there, and the own position holds. *Why:* a bar phase from the transport gives a sweep a bar long, so timing in beats needs no switch of its own (TR-02, navigator ruling, 2026-12-13).
7. **Bounds.** The frequency is held below half the sample rate (the phase step of `Phasor::step_for`). Start and End stay in their range, and Time in its range, on a modulated value too. A setting that is not a finite number keeps the last good one, and a phase cable that is not a finite number holds the position.
8. **Pitch out** is `log2(f / middle C) × 0.1`, the frequency the wave plays on that frame, also while Once is silent (End's).
9. **Face:** none yet. The panel is Start, End, and Time knobs over select lists for Curve and Repeat ([select lists](panel-widgets.md)). Its look comes from the module designer's boards, after the working build.

## Modal resonator (MT-SRC-06)

`loom.osc.modal`, Oscillator. A bank of tuned modes that rings like a string, a bar, a plate, a drum skin, or a tube when it is struck or fed a sound. It rings on its own from a trigger, so it is a drum voice with one cable.

**Theory.** A body that vibrates rings as a sum of modes: each a sine at its own frequency that dies away at its own rate (J. O. Smith, *Physical Audio Signal Processing*, 2010, modal synthesis). Each mode here is a two-pole resonator, `y[n] = 2r cos θ · y[n−1] − r² · y[n−2] + sin θ · e[n]`, with `θ = 2π f / sample rate` and `r = e^(−σ / sample rate)`. An impulse `e = 1` gives `rⁿ sin((n+1)θ)`: a sine of height 1 that falls by `σ` nepers a second. A body sets the modes' frequencies as ratios to the first (N. H. Fletcher and T. D. Rossing, *The Physics of Musical Instruments*, 2nd ed., 1998; P. M. Morse, *Vibration and Sound*, 1948). Where a body is struck sets how loud each mode rings: a mode's height there, its mode shape.

| Port | Kind | Unpatched | What it does |
|---|---|---|---|
| In (`in`) | Audio in | 0 | A sound that excites the modes. |
| Strike (`strike`) | Gate in | 0 | A rising edge strikes the body: an impulse into every mode. |
| Pitch (`pitch`) | Pitch in | 0 (middle C) | The first mode's pitch, 0.1 per octave. |
| Out (`out`) | Audio out | | The modes' sum. |

| Parameter | Range | Default | Notes |
|---|---|---|---|
| Body (`body`) | String, Bar, Plate, Membrane, Tube | String | The modes' frequency ratios and shapes. |
| Modes (`modes`) | 1 to 32, whole | 16 | How many modes ring. |
| Tune (`tune`) | −48 to 48 semitones | 0 | As the oscillators'. |
| Octave (`octave`) | −10 to 10, whole | 0 | As the oscillators'. |
| Decay (`decay`) | 10 ms to 30 s, logarithmic | 1.5 s | The first mode's time to fall 60 dB. |
| Damping (`damping`) | 0 to 1 | 0.5 | How much faster the higher modes die. |
| Position (`position`) | 0.02 to 0.5 | 0.2 | Where the body is struck, from near its edge (0.02) to its middle (0.5). |

The bodies, with `k` from 1 and position `p`:

| Body | Ratios to the first mode | Shape at `p` |
|---|---|---|
| String, fixed at both ends | 1, 2, 3, ... (`k`) | `sin(kπp)` |
| Bar, free at both ends | `(β_k / β_1)²`: 1, 2.757, 5.404, 8.933, ..., where `cos β cosh β = 1` | The free-free beam shape at `p` (Morse), scaled to 1 at the ends |
| Plate, square and simply supported | `(m² + n²) / 2`: 1, 2.5, 4, 5, 6.5, ... | `sin(mπp) sin(nπp)` on the diagonal, summed over every `(m, n)` with that frequency |
| Membrane, circular and fixed at its rim | `j_mn / j_01`: 1, 1.593, 2.136, 2.295, ..., the zeros of the Bessel function `J_m` | `J_m(j_mn · (1 − 2p))`, on one line from the rim (`p` = 0) to the centre (`p` = 0.5) |
| Tube, closed at one end | 1, 3, 5, ... (`2k − 1`) | `sin((2k − 1)πp / 2)`, from the open end |

Rules:

1. **A strike rings with nothing else patched.** A rising edge on `strike` adds an impulse of 1 to every mode, so with only a trigger the module rings like a struck body. *Why:* the module is a drum voice in one (navigator ruling, 2026-12-13: keep `strike`).
2. **`in` is scaled so a mode's peak gain is 1.** The input reaches each mode times `2(1 − r)`, so a sine at a mode's frequency comes out at about its own level, whatever the decay. *Why:* a two-pole resonator's gain at its peak grows like `1 / (2(1 − r))`, which is thousands at a long decay.
3. **The sum is scaled by the strike gains.** The output is `Σ g_k y_k / Σ |g_k|` over the modes that ring, where `g_k` is the mode's shape at Position, so a strike peaks near 1 at any Modes, Position, or Body.
4. **Damping.** A mode's decay rate is `σ_k = σ_1 (1 − d + d · ratio_k²)`, with `σ_1 = ln(1000) / Decay` and `d` the Damping. At 0 every mode falls at the first mode's rate; at 1 the rate grows with the square of the frequency. *Why:* real bodies lose energy in this form, a constant part and a part that grows with the square of the frequency (J. Bensa et al., "The simulation of piano string vibration", *JASA* 114(2), 2003).
5. **A mode at or above 0.45 of the sample rate is silent,** and its state is cleared, so it starts at rest if a lower pitch brings it back. *Why:* a resonator at Nyquist aliases. 0.45 is the filters' own limit (filters.md, rule 2).
6. **Coefficients follow their inputs frame by frame.** A pitch, a setting, or a modulation computes the coefficients again on the frame it changes, never once per block (hard rule 2). The modes' state is kept, so a pitch bend glides the ring.
7. **A Body change clears every mode,** because the old ring belongs to another body. A smaller Modes clears the modes it drops.
8. **Bounds.** `in` is held at ±1000, as the filters' ringing input (`guard_ringing`). A setting that is not a finite number keeps the last good one, a pitch that is not a number keeps the last good pitch, and a mode whose state is not finite starts again at rest. A state smaller than 10⁻²⁰ is set to 0, so a ring ends in exact silence and never runs on subnormal numbers (filters.md, rule 6).
9. **Not the Filter Bank.** The Filter Bank (MT-FILTER-09) splits a sound passing through into even bands. The Modal resonator rings at a body's own ratios, with a decay in seconds, and makes a sound from a trigger alone.
10. **Face:** none yet. The panel is Body and Modes over Tune, Octave, Decay, and Damping, then Position. Its look comes from the module designer's boards, after the working build.

## Acceptance criteria

Swept sine:

- [x] It renders the same at block sizes 1, 77, and 512, and matches its reference render (`crates/loom-modules/tests/reference/`: `sweep`).
- [x] An exponential sweep takes the same number of frames for each octave, and a linear one for each equal step in hertz, within one frame (`loom-dsp` `sweep` tests).
- [x] The wave has no step at a loop, at a trigger, or at a change of Curve: the largest step between frames is no larger than the sine's own slope allows at the higher of the two frequencies (`sweep` tests).
- [x] With nothing patched it makes a sound from the first frame; Once falls silent at a zero crossing after End and fires `done` once; a trigger restarts it (`osc::sweep` tests).
- [x] A phase cable sets the position, and `done` fires at its wrap (`osc::sweep` tests).
- [x] It does not allocate, hold a non-finite value, or leave an input's normal unread (`tests/no_alloc.rs`, `tests/non_finite.rs`, `tests/normals.rs`).
- [x] It has a help page in `docs/modules/`.

Modal resonator:

- [x] It renders the same at block sizes 1, 77, and 512, and matches its reference render (`modal`).
- [x] Each body's table meets its defining equation: the bar's `cos β cosh β = 1`, the membrane's `J_m(j) = 0`, and the plate's sums of squares (`loom-dsp` `modal` tests).
- [x] A struck mode rings at its frequency and falls 60 dB in its decay time, and Damping makes the higher modes fall faster (`modal` tests).
- [x] With one mode, a sine into `in` at its frequency comes out within 1 dB of its own level, at a short and a long decay (`modal` tests).
- [x] A strike with nothing else patched rings; a mode above 0.45 of the sample rate is silent (`osc::modal` tests).
- [x] It does not allocate, hold a non-finite value, or leave an input's normal unread.
- [x] It has a help page in `docs/modules/`.

## Out of scope

- A fade at the ends of the sweep (ruled out, rule 3).
- A Time in beats: the `phase` input covers it (rule 6).
- The inverse filter Farina uses to measure a system. A sweep here is a source; measuring belongs to the analysis tools.
- Modal: bodies other than the five, a mode table the player draws, a stiffness that bends a string's ratios, and coupling between modes.
