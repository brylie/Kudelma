# Sound Sources Specification

Sources that are not a plain oscillator: a sine that sweeps from one frequency to another, a bank of modes that rings like a body, a tone built from many partials, and the signal of a chaotic system. For players who want a sound with a shape of its own from one module, and for anyone who needs a test signal.

- **Kind:** living specification.
- **Status:** Swept sine Implemented, 2026-12-13, as agreed with the navigator that day (M3, [#1005](https://github.com/brylie/LoomDSP/issues/1005)). Modal resonator, Additive oscillator, and Chaotic source follow in their own sections.
- **Use case and requirements:** UC1, FR-LIB-01, FR-LIB-15 (modal resonator), NFR-SND-03.
- **Background:** [phase and cycles](../learn/phase-and-cycles.md), [pitch at 0.1 per octave](../learn/pitch.md), [block-size invariance](../learn/block-size-invariance.md).
- **Issues:** [#1005](https://github.com/brylie/LoomDSP/issues/1005).
- **Code:** algorithms in `crates/loom-dsp/src/sweep.rs`; modules in `crates/loom-modules/src/osc/sweep.rs`.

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

## Acceptance criteria

Swept sine:

- [x] It renders the same at block sizes 1, 77, and 512, and matches its reference render (`crates/loom-modules/tests/reference/`: `sweep`).
- [x] An exponential sweep takes the same number of frames for each octave, and a linear one for each equal step in hertz, within one frame (`loom-dsp` `sweep` tests).
- [x] The wave has no step at a loop, at a trigger, or at a change of Curve: the largest step between frames is no larger than the sine's own slope allows at the higher of the two frequencies (`sweep` tests).
- [x] With nothing patched it makes a sound from the first frame; Once falls silent at a zero crossing after End and fires `done` once; a trigger restarts it (`osc::sweep` tests).
- [x] A phase cable sets the position, and `done` fires at its wrap (`osc::sweep` tests).
- [x] It does not allocate, hold a non-finite value, or leave an input's normal unread (`tests/no_alloc.rs`, `tests/non_finite.rs`, `tests/normals.rs`).
- [x] It has a help page in `docs/modules/`.

## Out of scope

- A fade at the ends of the sweep (ruled out, rule 3).
- A Time in beats: the `phase` input covers it (rule 6).
- The inverse filter Farina uses to measure a system. A sweep here is a source; measuring belongs to the analysis tools.
