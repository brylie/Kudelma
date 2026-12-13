# Spike Recovery, the Bell near Nyquist, and Make-up Gain

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-12, on main after PR 1148.
- **Questions:** three research issues on Dynamics, All-Pass, and EQ. [#587](https://github.com/brylie/LoomDSP/issues/587): how long do Dynamics and the All-Pass stay affected after a huge spike? [#560](https://github.com/brylie/LoomDSP/issues/560): can the EQ's bell follow its analogue shape near half the sample rate and stay stable under audio-rate modulation? [#557](https://github.com/brylie/LoomDSP/issues/557): what should automatic make-up gain on Dynamics be?
- **Used by:** the fixes for #587 changed [Dynamics, rule 6](../design/dynamics-eq-crossover.md#dynamics-rules), [delay, rule 12](../design/delay.md#rules), and [filters, rule 5](../design/filters.md#rules) in the same pull request. The #560 and #557 recommendations wait for the maintainer. Decisions go in specs, not here.

Do not update this snapshot later; write a new one.

## Method

- Measured our real modules and our real `f32` state variable filter. The code that produced every table is in the repository, and each table names the command that reproduces it. The one column the Rust code does not build, Orfanidis's design, comes from `2026-12-12-spike-recovery-and-bell.py` beside this snapshot, in closed form.
- Checked each measurement against theory first: a dB-domain release, a feedback loop's loss per period, and the closed forms of the filter designs.
- Read published theory under [ADR-0018](../adr/0018-clean-room-module-development.md). No other project's source code was read. Sources marked **Read** were read in full text. Sources marked **Not read** are named only for where an idea comes from, and nothing here rests on them alone. Vicanek's paper was read from its PDF, which the fetch tool saved while reading it. Werner and McClellan, Simper, and the MathWorks pages were read by research sub-agents, whose reports are what this snapshot uses.

**Limits.**

- Nothing was listened to.
- Recovery is measured on one test signal, a sine at -12 dBFS, after a spike held for 960 frames at 48 kHz, as `extreme.rs` holds one. A louder or quieter signal changes the times somewhat, not their order.
- The stability proof for the time-varying state variable filter was read in a later paper's account of it. The original paper could not be opened. See [Stability under modulation](#stability-under-modulation).
- The CPU figure is one machine, one run, as a ratio.

## Summary

- **#587.** A spike held at the input guard's 300 dB left Compress about 238 dB down, and the All-Pass with a 300 dB value in its loop. The release in dB, and the loop's fixed loss per period, made recovery grow with the size of the spike: 8.3 s at Dynamics' longest release, and 136 s for the All-Pass at its longest time and highest feedback. Both now read huge values at a ceiling the project already uses elsewhere: +24 dB for the Dynamics detector, as the Envelope Follower's, and +60 dB for the All-Pass input, as the long-ringing filters'. Recovery is now 4.2 s and 28 s at those settings, and every signal under those ceilings is untouched.
- **#560.** Vicanek's matched bell runs exactly on the EQ's own state variable filter, with other settings and another output mix. Every matched bell has a positive cutoff gain and damping, which is what the time-varying stability proof for that filter needs. The proof uses another arrangement of the filter's state, so it is strong evidence for our code, not a proof, until the change of state coordinates is checked. A sweep of every knob at audio rate stays bounded. Its largest measured error against the analogue bell, for a bell at 16 kHz, +12 dB, Q 1 at 44.1 kHz, falls from 8.0 dB to 0.6 dB. A cut is best built as the exact inverse of the matched boost of the same size: then a 24 dB cut there is 0.8 dB off, against 13 dB today. It needs `f64` for its coefficients, costs about eight times as much to work out, and needs a special case so that 0 dB stays bit-exact. **Recommendation:** change the bell to it, in a pull request of its own.
- **#557.** A draft for the maintainer, under [Make-up gain](#make-up-gain-a-draft-for-the-maintainer). **Recommendation:** a fixed gain from the curve, in Compress only, before `match`, `mix` and `output`, chosen from one select list with `match`.

## #587: recovery after a huge spike

### Theory

**Dynamics.** The gain is smoothed in dB (Dynamics rule 5), so after the key falls it releases as `D × exp(-t / τ)`, from a depth of `D` dB below where it settles. To be within 1 dB takes about `τ × ln(D / 1 dB)`. A key held at 1e15 (300 dB) gives Compress at its defaults (-18 dB, 4:1) a target of `-0.75 × 318 ≈ -238 dB`: 5.5 release times. Limit's target is `-318 dB`: 5.8 release times. So recovery depends on the logarithm of the spike's size, and any bound on the depth shortens it. With the key read no louder than +24 dB, Compress goes no deeper than `-0.75 × 42 = -31.5 dB`, 3.5 release times.

**All-Pass.** The Schroeder all-pass loses `-20 log10|g|` dB per period `T` (delay rule 9). At its defaults, 50% and 10 ms, that is 602 dB a second. At 95% and 200 ms it is 2.2 dB a second, so a peak at 300 dB needs about 320 dB, 143 s, to fall to within 1 dB of a signal near -12 dBFS. A full-scale hit needs about 20 dB at the same rate. The loop is linear, so nothing but the size of what enters it sets the time.

### Measured

`cargo test --release -p loom-modules --test integration spike_recovery::print_recovery_table -- --ignored --nocapture` (code: `crates/loom-modules/tests/spike_recovery.rs`). Seconds from the end of the spike until the output's level, in 10 ms windows, stays within 1 dB of a clean render. "Full-scale hit" holds 1.0 for the same 960 frames, the yardstick of what a real signal can do.

| Setting | Full-scale hit | Spike, before | Spike, after |
|---|---|---|---|
| Dynamics Compress, defaults | 0.20 s | 0.65 s | 0.34 s |
| Dynamics Compress, release 2 s | 2.29 s | 8.30 s | 4.15 s |
| Dynamics Compress, release 2 s, held 1 s | 2.52 s | 8.58 s | 4.42 s |
| Dynamics Compress, RMS | 0.35 s | 1.30 s | 0.53 s |
| Dynamics Compress, spike on `sidechain` | 0.20 s | 0.65 s | 0.34 s |
| Dynamics Limit, defaults | 0.19 s | 0.65 s | 0.34 s |
| Dynamics Limit, release 2 s | 2.58 s | 8.63 s | 4.47 s |
| Dynamics Expand, Gate, Duck, defaults (sine above the threshold) | 0 s | 0 s | 0 s |
| Dynamics Gate, RMS, sine under the threshold (-9 dB) | 0.55 s | 1.30 s | 0.62 s |
| Dynamics Expand, RMS, sine under the threshold (-9 dB) | 0.41 s | 1.14 s | 0.49 s |
| EQ, 24 dB low cut at 40 Hz (unchanged) | 0.02 s | 0.39 s | 0.39 s |
| EQ, 24 dB low cut at 10 Hz (unchanged) | 0.09 s | 1.50 s | 1.50 s |
| All-Pass, defaults (10 ms, 50%) | 0.04 s | 0.54 s | 0.14 s |
| All-Pass, 10 ms, 95% | 0.21 s | 6.91 s | 1.49 s |
| All-Pass, 200 ms, 50% | 0.60 s | 9.80 s | 2.80 s |
| All-Pass, 200 ms, 95% | 1.60 s | 135.60 s | 27.60 s |
| All-Pass, 200 ms, 95%, held 1 s | 6.99 s | 141.50 s | 33.78 s |

"Held 1 s" holds the spike for a whole second, as a runaway feedback loop holds its value for as long as it runs (ADR-0037). It changes little: the release starts from the same depth, and at 95% and 200 ms the All-Pass loop holds about five periods of the value, which adds some seconds.

The "before" column agrees with theory: 136 s against 143 s predicted for the All-Pass, and the -39 dB at 0.25 s that `extreme.rs` recorded for Dynamics. RMS was slower than Peak before the fix because its 10 ms power filter held about 1e30 and fell only about 434 dB a second, so the level read high for about 0.7 s after the key had fallen.

With a signal above the threshold, Expand, Gate, and Duck are not affected: a huge level is simply also above it. With a signal under the threshold, RMS detection was: the filled power filter read the level as above the threshold for about 0.7 s, so the gate opened and let the quiet signal through. Peak detection with a signal under the threshold was not measured.

### What professional tools do

No real level detector reads 300 dB. An analogue detector saturates near its supply rail, roughly 20 to 30 dB above the nominal level, and a fixed-point one at full scale, so a feedback spike in hardware leaves at most the state that its loudest real input leaves. A floating-point detector has no such limit, which is why a modular environment where a cable can carry 1e15 (ADR-0007) has to choose one. LoomDSP already did, twice: the Envelope Follower reads at most +24 dB ([modulation sources, rule 9](../design/modulation-sources.md#rules)), and the long-ringing linear filters hold their input to +60 dB ([filters, rule 5](../design/filters.md#rules)).

### Options compared

| Option | Effect | Cost |
|---|---|---|
| Leave it, and explain it | Recovery up to 4 times a real hit's in Dynamics, and 85 times in the All-Pass | A compressor can stay nearly silent for 8 s on stage, which output safety cannot undo |
| Lower the shared guard for feedback paths | Every module recovers faster | The guard is the overflow rule of ADR-0037; lowering it everywhere clips cables, against ADR-0007 |
| **Dynamics: read the key at most +24 dB** (chosen) | Compress, Expand, Gate, Duck, and RMS act as on a +24 dB key | Limit needs care, below |
| Dynamics: bound the gain target only | Peak modes recover | RMS power stays filled, so RMS still waits about 0.7 s |
| **All-Pass: hold the input at +60 dB** (chosen) | The loop stays exactly linear below +60 dB | Only an input past +60 dB changes |
| All-Pass: soft limit on the loop write, as the Comb's Peaks | Bounds the loop itself | Inside the loop a value can reach `1 / (1 - \|g\|)`, 20 times the input at 95%, and each chained stage can raise a peak by up to `1 + 2g`. A knee low enough to help bends loud real signals. Gain 0 would no longer equal the Delay Line |

**Limit.** Reading the key at +24 dB would let a louder key pass the threshold, against rule 8. So Limit reads the real key, and its gain on that sample is the full reduction. Only the gain it keeps for the next sample is held no deeper than a +24 dB key leaves. Limit's attack is 0, so the ceiling holds on every sample, and below +24 dB nothing changes. `a_limiter_holds_a_huge_key_and_releases_from_the_ceiling` checks both.

**The EQ's 24 dB low cut** (the note on #587 from #610) is left as it is. It recovers in 0.39 s at its 40 Hz default and 1.5 s at its lowest 10 Hz, its slowest pole's own time, within a few times a full-scale hit. An input hold would break EQ rule 4, that a flat EQ passes its input exactly, for every value past the hold.

### Decision

Both fixes are in the same pull request: [Dynamics, rule 6](../design/dynamics-eq-crossover.md#dynamics-rules) and [delay, rule 12](../design/delay.md#rules). `extreme.rs` no longer needs an exception for the All-Pass. Dynamics keeps its exceptions, with their reasons updated: at its 150 ms default, a release from +24 dB still takes 0.34 s, longer than that check's 0.25 s.

## #560: the bell near half the sample rate

### What limits today's bell

The EQ's bell is the bilinear transform of the analogue bell, run on a trapezoidal state variable filter (EQ rule 3). Its centre is prewarped, so the centre and its gain are right, and the bell narrows around it ([explainer](../learn/filters-near-half-the-sample-rate.md)). EQ rule 8 keeps it, because the published fixes are usually written as direct-form filters, and rule 4 asks for stability under audio-rate modulation.

### The matched bell on the same filter

Vicanek's matched bell (Vicanek 2016, section 4.4) takes its poles from impulse invariance, which does not cramp, and fits the numerator so that the gain is 1 at DC and `G` at the centre, with its peak there. Orfanidis's design (1997, as Vicanek's section 3.3 gives it) instead prescribes the gain at half the sample rate.

The key step is our own, and the tests check it: **any stable second-order filter runs exactly on the trapezoidal state variable filter.** Its three outputs have the numerators `(1 - z⁻¹)²` (high), `1 - z⁻²` (band), and `(1 + z⁻¹)²` (low), which together span every second-order numerator. And its denominator, with integrator gain `g` and damping `k`, is `(1 + g k + g²) + 2 (g² - 1) z⁻¹ + (1 - g k + g²) z⁻²`. Given any stable pair of poles `1 + a1 z⁻¹ + a2 z⁻²`:

```text
g = sqrt((1 + a1 + a2) / (1 - a1 + a2))
k = 2 (1 - a2) / ((1 - a1 + a2) g)
```

and the stability triangle (`1 + a1 + a2 > 0`, `1 - a1 + a2 > 0`, `1 - a2 > 0`) is exactly `g > 0` and `k > 0`. The mix of the three outputs is then set by matching the numerator at DC, at half the sample rate, and in its odd part. Simper's paper shows the same for the analogue prototypes; it does not state the general digital case. `matched_bells_keep_positive_g_and_k` checks every setting in the EQ's range at 44.1 to 192 kHz.

### Stability under modulation

Werner and McClellan (2022, section 6.3) prove that the trapezoidal state variable filter stays stable when its coefficients change on every sample, as long as `g > 0` and `k > 0` at every sample. They give a two-step proof of a result first shown by Wishnick (2014), and they say that bounded output mixing coefficients cannot make it unstable, since they are outside the state. So the matched bell, run on this filter, meets the proof's condition just as today's bell does, with the caution below.

Two cautions. The proof is for one arrangement of the filter's state, Wishnick's; ours follows Simper's. A change of state coordinates that itself moves with `g` and `k` can in principle change a time-varying result, so this is strong evidence, not a proof for our exact code. And a uniform bound needs `g` and `k` kept away from 0, which a finite range of settings does. `a_matched_bell_swept_at_audio_rate_stays_bounded` sweeps the centre, gain, and Q through their whole ranges at 1.7 to 3 kHz on full-scale noise, and the output stays finite and below 100.

### Measured accuracy

`cargo test --release -p loom-modules --test integration matched_bell -- --include-ignored --nocapture --test-threads 1` (code: `crates/loom-modules/tests/matched_bell.rs`). The largest error in dB against the analogue bell, measured with sines on the real `f32` filter every third of an octave from 20 Hz and at 20 kHz, each fitted by least squares to a sine and a cosine. "Steps in `f32`" rounds each named step of the design to `f32`, but some sums of products inside a step run in `f64`, so it is mixed precision: it shows the trend, not the exact error of a pure `f32` implementation. "Today at 2×" is today's bell run at twice the rate, which is what oversampling could at best give.

| Bell | Rate | Today | Today at 2× | Matched, `f64` coefficients | Matched, steps in `f32` | Cut as the inverse of a matched boost |
|---|---|---|---|---|---|---|
| 16000 Hz, +12 dB, Q 1 | 44.1 kHz | 8.01 dB | 1.18 dB | 0.62 dB | 0.62 dB |  |
| 16000 Hz, +12 dB, Q 1 | 48 kHz | 6.22 dB | 0.96 dB | 0.33 dB | 0.33 dB |  |
| 16000 Hz, +12 dB, Q 1 | 96 kHz | 0.96 dB | 0.21 dB | 0.01 dB | 0.01 dB |  |
| 8000 Hz, +12 dB, Q 1 | 48 kHz | 2.19 dB | 0.60 dB | 0.43 dB | 0.43 dB |  |
| 8000 Hz, -12 dB, Q 1 | 48 kHz | 2.19 dB | 0.60 dB | 0.65 dB | 0.65 dB | 0.43 dB |
| 16000 Hz, -12 dB, Q 1 | 44.1 kHz | 8.01 dB | 1.18 dB | 1.45 dB | 1.45 dB | 0.62 dB |
| 16000 Hz, -24 dB, Q 1 | 44.1 kHz | 13.06 dB | 2.05 dB | 3.68 dB | 3.68 dB | 0.83 dB |
| 16000 Hz, -24 dB, Q 0.3 | 44.1 kHz | 9.59 dB | 0.99 dB | 0.82 dB | 0.82 dB | 0.71 dB |
| 16000 Hz, +24 dB, Q 10 | 44.1 kHz | 7.69 dB | 1.32 dB | 0.42 dB | 0.42 dB |  |
| 16000 Hz, +12 dB, Q 0.1 | 44.1 kHz | 3.30 dB | 0.61 dB | 0.09 dB | 0.09 dB |  |
| 1000 Hz, +12 dB, Q 1 | 48 kHz | 0.04 dB | 0.01 dB | 0.01 dB | 0.01 dB |  |
| 40 Hz, +12 dB, Q 1 | 96 kHz | 0.00 dB | 0.00 dB | 0.00 dB | 0.76 dB |  |
| 40 Hz, -24 dB, Q 10 | 192 kHz | 0.05 dB | 1.71 dB | 0.05 dB | 24.72 dB | 0.05 dB |

Read across:

- At 16 kHz at 44.1 and 48 kHz, the matched bell is 13 to 37 times closer than today's for a boost, and closer than 2× oversampling.
- Matched directly, a cut gains less: the fit matches DC and the centre, not half the sample rate, so a deep cut near the top misses there, 3.7 dB at -24 dB. **The cut built as the exact inverse of the matched boost** fixes this: within 0.9 dB in every case measured. The analogue bell at `1 / G` is the inverse of the bell at `G`, and the boost's zeros are minimum phase (Vicanek, eq. 28), so its inverse is stable, and `matched_bells_keep_positive_g_and_k` checks that it maps to a positive `g` and `k` too.
- **Rounding the steps to `f32` fails at low frequencies** (mixed precision, as above; a pure `f32` design rounds at more steps still): the fit divides by `sin⁴(ω0 / 2)`, about 3e-12 at 40 Hz and 96 kHz, as Vicanek warns for his low-pass. In `f64` the same design is as good as today's there.
- **Orfanidis's design**, with the bandwidth and band-edge gain that Vicanek's eq. 18 chooses to match our bell, has no solution where it is needed most. Its square roots then need the centre at least half a bandwidth below half the sample rate (Vicanek's eq. 19): for Q 1, below 11 kHz at 44.1 kHz. So it cannot place that bell at 16 kHz with Q 1 at 44.1 or 48 kHz (the script beside this snapshot). Orfanidis's own paper was not read; it may allow other choices of bandwidth that avoid this.

### The spec's other rules

| Rule | Today | Matched bell |
|---|---|---|
| 2: the curve shares the audio's math | Yes | Yes: the curve evaluates the same second-order filter on the unit circle |
| 4: flat is untouched, bit for bit | Yes: the band mix is `(a² - 1) k`, exactly 0 | Not by itself: at 0 dB the mix comes out as 1, 1e-14, -1e-15. Needs a special case at 0 dB, or a mix written with `G - 1` as a factor |
| 4: stable under audio-rate modulation | Yes | Strong evidence: it meets the proof's condition, the proof's state arrangement differs from ours, and the audio-rate sweep stays bounded |
| 5: the gain at the centre is the knob's | Yes | Yes, by construction, with the peak at the centre; the inverse cut has `1 / G` there |

### Cost and latency

| Option | Coefficient cost | Latency | Notes |
|---|---|---|---|
| Today | 1× (3.4 ns) | 0 | Narrows near half the sample rate |
| Matched, `f64` coefficients | about 7.6× (26 ns) | 0 | When a knob is modulated, the EQ works them out on every sample: 48,000 × 26 ns is about 0.13% of one core per bell. With fixed knobs they are cached, as now |
| Oversampling by 2 | the filter twice, plus two half-band filters | The half-band filters' delay | Waits for [#538](https://github.com/brylie/LoomDSP/issues/538); still 1.18 dB off for the 16 kHz, +12 dB, Q 1 bell at 44.1 kHz (table above) |
| Orfanidis | not measured | 0 | No solution for a high bell with our bandwidth, above |

`matched_bell::print_coefficient_cost` in the same file gives the timing.

### Recommendation

**Change the bell to the matched design on the same state variable filter**: a boost is Vicanek's matched bell, and a cut is the exact inverse of the matched boost of the same size. Work the coefficients out in `f64`, keep a 0 dB case that is exact, and draw the curve from the same coefficients. Keep the shelves and cuts as they are. The proposed text of EQ rule 8, for the maintainer to agree before it is built:

> **The bell keeps its analogue shape up to half the sample rate.** A boost is Vicanek's matched bell, and a cut is the exact inverse of the boost of the same size. Both run on the same state variable filter with another cutoff gain, damping, and output mix, their coefficients worked out in `f64`. At 0 dB the bell is the input exactly. *Why:* the bilinear bell narrows near half the sample rate, 8 dB short for a bell at 16 kHz, +12 dB, at 44.1 kHz. The matched bell is within 0.9 dB in every case measured, and every setting has the positive gain and damping that the filter's proof of stability under modulation needs. That proof is written for another arrangement of the filter's state, so it is strong evidence for this code, not a proof, and an audio-rate sweep of every knob stays bounded.

The shelves cramp too, and less, since they do not narrow. That is outside #560.

## Make-up gain: a draft for the maintainer

*Since built (2026-12-13), with a +24 dB cap, Compress only, and one select list, named `make_up` (Make-up), since ADR-0076 keeps Level for dB: [the spec](../design/dynamics-eq-crossover.md#make-up-gain), rules 17 to 20. The matched bell was built in the same change ([EQ rule 8](../design/dynamics-eq-crossover.md#eq-rules)).*

This answers the questions of [#557](https://github.com/brylie/LoomDSP/issues/557). It is a recommendation, not a decision. Nothing is built.

**What tools do.** MATLAB's Audio Toolbox documents an automatic mode for the make-up gain of its compressor and its limiter. The gain is the curve's reduction at a steady 0 dB input, turned into a boost, so it depends only on the threshold, the ratio, and the knee, never on the signal. It is added after the gain smoothing. Those pages cite Giannoulis, Massberg, and Reiss (2012) in their references. The [conventions review](2026-11-dynamics-eq-crossover-conventions.md#3-medium-match-is-not-the-auto-make-up-that-users-will-look-for) found the same control in Cubase's Compressor and VCV's.

Recommendations, one for each question of the issue:

1. **Form.** A fixed gain from the curve: `makeup_db = -curve.gain_db(0 dB)`. It is simple, repeatable, and shares the curve's function (rule 2). Not a measured gain: `match` already measures, and two measurements would fight.
2. **Reference level.** 0 dBFS, as documented above. The trap is real: at -60 dB and 20:1 the gain is +57 dB, and a quiet passage below the threshold rises by all of it. **Question:** cap it (for example at +24 dB, the range of `output`), or leave it, as the documented tools do? I lean to the cap, with the curve showing it.
3. **Modes.** Compress only. Expand, Gate, and Duck lose nothing at 0 dB, so the gain would always be 0: hide the control there (ADR-0030).
4. **Limit.** **Question.** In Limit the gain is `-T`, so the ceiling moves to 0 dBFS, and output safety's -1 dBFS limiter would then act on every peak. Options: (a) not in Limit, where `output` already sets the level of the ceiling; (b) in Limit, to -1 dBFS rather than 0. I lean to (a).
5. **With `match`.** They exclude each other. `match` follows the processed signal back to the input's loudness, so with both on, the make-up gain is undone within about a second. **Recommendation:** replace the `match` toggle with one select list, `level`: Manual, Auto make-up, Match (a break, allowed in the alpha; every patch and test updated in the same change).
6. **Where it runs.** On the wet path, after the gain and before `match`, `mix`, and `output`. In parallel compression the made-up wet signal then blends with the dry, which is the usual aim: both at similar levels.
7. **The control.** The select list of point 5, in the row that holds `mode` and `detect` today.
8. **What the panel shows.** The curve includes the make-up gain, since its vertical axis is the output level. The `reduction` meter and the `gain` output stay as they are: they show what the detector does, from 0 to 1, and leave out the make-up, as they leave out `match`.
9. **Moving settings.** The gain is worked out on every frame from the same values the curve uses, so it is the same at any block size. Ratio and knee are not smoothed, so an audio-rate ratio would step it: smooth the make-up gain in dB with the 5 ms of `output`.

**Acceptance criteria, if built.**

- Given Compress, Auto make-up, and a steady constant input of 1.0 (0 dBFS, which both Peak and RMS detection read as 0 dB), the settled output is 1.0 within 0.1 dB, for several thresholds, ratios, and knees, and the make-up gain equals `-curve.gain_db(0)` against the formula. A sine is not the reference: Peak detection follows its value through each cycle and RMS reads it about 3 dB low, so its settled level also depends on the detector and the attack and release times.
- The output is the same at block sizes 1, 77, and 512.
- In Expand, Gate, and Duck the control is hidden and the make-up gain is 0.
- The `gain` output and the `reduction` meter are unchanged by it.
- The explainer says how it differs from `match`.

## Questions for the maintainer

1. **#560:** build the matched bell (and the inverse cut) in this pull request, or later? If later, keep #560 open as its tracking issue, since no new issue is filed; if this pull request closes #560, the recommendation has no issue to live on.
2. **#557, reference level:** cap the automatic make-up gain (for example at +24 dB), or leave it uncapped as the documented tools do?
3. **#557, Limit:** no make-up gain in Limit, or make up to -1 dBFS?
4. **#557, the control:** one select list, `level`: Manual, Auto make-up, Match, replacing the `match` toggle?

## Sources

| Source | Status | Used for |
|---|---|---|
| M. Vicanek, "Matched Second Order Digital Filters", 2016, [vicanek.de](https://www.vicanek.de/articles/BiquadFits.pdf) | Read | The matched bell: eqs. 11, 12, 25 to 29, 42 to 45; Orfanidis's design as eqs. 13 to 19; the note that the fit needs double precision |
| K. J. Werner and R. McClellan, "Time-Varying Filter Stability and State Matrix Products", Proc. DAFx20in22, 2022, [paper](http://dafx2020.mdw.ac.at/proceedings/papers/DAFx20in22_paper_41.pdf) | Read | Section 6.3: the trapezoidal state variable filter is stable under any change of `g > 0` and `k > 0`; output mixing cannot make it unstable |
| A. Simper, "Solving the continuous SVF equations using trapezoidal integration and equivalent currents", Cytomic, 2013 | Read | The mixes for the analogue responses; already cited by the spec |
| MathWorks, "compressor" and "limiter" System object reference pages, Audio Toolbox | Read | The documented automatic make-up gain |
| A. Wishnick, "Time-Varying Filters for Musical Applications", Proc. DAFx-14, 2014 | Not read: the site timed out | The first proof of the filter's stability, as Werner and McClellan report it |
| S. J. Orfanidis, "Digital Parametric Equalizer Design with Prescribed Nyquist-Frequency Gain", JAES 45(6), 1997 | Not read: a download | Would confirm Vicanek's summary of the design, and whether another choice of bandwidth avoids its limit near half the sample rate |
| D. Giannoulis, M. Massberg, and J. D. Reiss, "Digital Dynamic Range Compressor Design: A Tutorial and Analysis", JAES 60(6), 2012 | Not read here: a download | Would confirm the make-up gain formula at its source |
| J. Laroche, "On the Stability of Time-Varying Recursive Filters", JAES 55(6), 2007 | Not read: a download | The one-step criterion that Werner and McClellan show is not enough for this filter |
