# Tape Processing: Theory and Conventions

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-12, on main after PR 1136.
- **Question:** what does published theory say about the sound of analogue magnetic tape, and what do tape effects commonly offer? It is the evidence for a Tape module (MT-FX-18) that shares its DSP with the Delay's Tape mode (MT-DELAY-04, [delay effect, rule 20](../design/delay-effect.md#tape)).
- **Used by:** the [Tape specification](../design/tape.md) and the [module catalogue](../product/module-catalogue.md). Decisions go there, not here.

Do not update this snapshot later; write a new one.

## Method

- Read the papers and notes marked **Read** under [Sources](#sources) in full text, and checked the others only against library or publisher records (**Record**). A Record source is named for where an idea comes from. Nothing here rests on a Record source alone.
- Surveyed what tape effects offer from their public manuals and product pages, under [ADR-0018](../adr/0018-clean-room-module-development.md). No other project's source code was read, including the open-source tape model whose paper is read here. Features are written in our own words, and no product's parameter set, names, or text is copied.
- Compared the theory with the Delay's Tape mode as built: `crates/loom-dsp/src/echo.rs` (`Wobble`), `crates/loom-modules/src/fx/delay/colour.rs` (the loss), and `loom_dsp::shaper` (the saturation).

**Limits.**

- Nothing was listened to or measured. The numbers are the sources' own.
- A manual shows which controls a product has and what they mean. It does not show how the product works inside, so a match in controls is not a match in sound.
- The product survey was gathered by a research agent from manuals and product pages. Its numbers are secondary: where a figure matters to the spec, it is marked as one to confirm by listening.
- Bertram's and Camras's books, Wallace's 1951 paper, and the IEC wow and flutter standard could not be opened. Their ideas are reached here through the sources that were read and that cite them.

## Summary

A tape machine colours sound in four ways that a digital model can keep apart:

1. **The magnetisation is a hysteresis loop.** With bias it is close to linear at low levels and saturates softly at high levels. A full model solves the Jiles-Atherton equation, oversampled 16 times, with a high-frequency bias added (Chowdhury 2019). A static `tanh` keeps the soft saturation and drops the loop's memory.
2. **Playback loses treble, and more at a lower tape speed.** Three losses multiply: spacing, thickness, and the gap. Each is a function of wavelength, so of frequency over speed (Wallace's terms, in Kadis and Chowdhury 2019, eq. 13 and 14). At low frequencies the response ripples: the **head bump**, which also moves with speed.
3. **The speed is not constant.** Wow (slow) and flutter (fast) move the pitch. Both papers that measured a machine read it as a delay that changes over time, with periodic parts from the turning parts and a random drift (Arnardottir et al. 2008, Chowdhury 2019 section 4.4, Mikkonen et al. 2023 section 3.1).
4. **The tape adds noise.** Hiss from the particles, plus noise from the electronics and the transport (Mikkonen et al. 2023, section 2). It is added after the nonlinearity, so it does not depend on the input.

The Delay's Tape mode already models 1 (static `tanh`), 2 (one fixed loss), and 3 (a bounded wobble). A Tape module adds the speed, the head bump, hiss, and dropouts, and shares the rest.

## Theory

### The record process and bias

- The tape's magnetisation follows a hysteresis loop. Near zero the loop has a dead zone, so a small signal recorded alone is distorted at every zero crossing (Kadis, "Bias current"; Chowdhury 2019, section 4.3).
- **Bias** is a high-frequency current added to the signal, about ten times its size and well above hearing. It carries the signal past the dead zone and makes the recording close to linear. A low-pass after playback removes it (Kadis; Chowdhury 2019, eq. 28, 55 kHz at a gain of 5 for the machine modelled).
- The bias level trades sensitivity, noise, treble, and distortion against each other. There is no setting that is best for all (Kadis, figure 6). Under-bias brings back the dead zone; over-bias saturates sooner and loses treble (Chowdhury 2019, section 5.3).
- **Record and playback equalisation.** Playback is a differentiating process, so the raw output rises 6 dB per octave. The machine boosts the treble before the tape and cuts it after, which also cuts the noise added in between. NAB and IEC are the common equalisation standards (Kadis, "Equalization"). The boost before the tape means the treble saturates first.

### Hysteresis models

- **Jiles-Atherton.** The magnetisation M follows the field H by a differential equation with five material constants: saturation `M_s`, loop width `k`, the anhysteretic shape `a`, coupling `α`, and the ratio `c` (Jiles and Atherton 1986; Chowdhury 2019, eq. 6 to 10). The anhysteretic curve is a Langevin function.
- **As a function of time.** Holters and Zölzer (2016) rewrite it with derivatives in time, so it fits a circuit simulation. Chowdhury (2019, eq. 18 to 22) solves it per sample with the trapezoidal rule for `dH/dt` and an explicit 4th-order Runge-Kutta step. The trapezoidal rule alone went unstable for high-frequency input with bias.
- **The cost.** The bias must be represented, and the loop makes new harmonics, so the model runs at 16 times the sample rate (Chowdhury 2019, section 5.1). It approximates `tanh` by a continued fraction to save time (eq. 25).
- **What it gives.** Saturation that depends on the bias, the dead zone when under-biased, and hiss from the loop acting on the bias with no input (section 5.2). Mikkonen et al. (2023, figure 3) show the loop and learn it with a recurrent network instead.
- **What the Delay chose.** Rule 20 leaves hysteresis out: it needs a solver run several times a sample for little gain in an echo. A static `tanh` with first-order antiderivative anti-aliasing keeps the soft saturation (Parker et al. 2016).

### Playback loss

For a sine of wavelength `λ` on tape, with wave number `k = 2π / λ = 2πf / v` at tape speed `v` (Chowdhury 2019, eq. 13 and 14, after Kadis and Wallace):

| Loss | Factor | Depends on |
|---|---|---|
| Spacing | `e^(-k d)` | `d`, the distance between the tape and the head |
| Thickness | `(1 - e^(-k δ)) / (k δ)` | `δ`, the thickness of the magnetic layer |
| Gap | `sin(k g / 2) / (k g / 2)` | `g`, the play head's gap |

- All three depend on `f / v` only, so **halving the speed moves every loss down an octave.** This is why a slow tape is darker.
- The spacing loss is the steepest: 54.6 dB for a spacing of one wavelength (Kadis). At 15 ips, 20 kHz has a wavelength of about 19 µm.
- The gap loss reaches zero where the wavelength equals the gap: a play head gap of 1.5 to 6 µm (Kadis; Chowdhury 2019, section 4.2.2).
- Chowdhury (2019, section 3.3.1) builds the loss as an FIR filter of order 100, from the inverse DFT of eq. 13, recomputed for each speed. Figure 3 of the paper uses 20 µm spacing, 5 µm gap, 35 µm tape, and 15 ips. Mikkonen et al. (2023, figure 4) plot the same three losses at 7.5 ips.
- **A real machine corrects part of the loss** with its playback equalisation. So the heard response is flatter than eq. 13 alone. This is why the Delay's rule 20 uses a 6 kHz low-pass that follows the trend, tuned by listening, and not the full model.

### Head bump

- At low frequencies the response has a ripple: a peak, then smaller peaks and dips, which falls away below it. Its frequency moves with the tape speed (Kadis, "Tape transport"; Mikkonen et al. 2023, section 7.1, see it in their measured machine and their model misses it).
- **The cause is given two ways.** Kadis calls it a damped oscillation from the limited length of the head against the wavelength, "a sampling error", and also names the gap loss's peaks and dips at low frequencies. Chowdhury (2019, section 5.3) calls it a resonance tied to the play head gap. McKnight's 1971 paper on the fringing response at long wavelengths is the classic reference (Record only).
- Both agree on what matters for a model: the bump's frequency is proportional to the speed, and its shape depends on the head. A model can place one resonant peak at a frequency that follows the speed, with a fall below it.

### Wow and flutter

- **Wow** is a slow change of speed and **flutter** a fast one. The IEC 60386 measurement weights the change most at 4 Hz, falling about 6 dB per octave on both sides, and measures it on a 3.15 kHz tone (Record: IEC 60386 and AES6; the 4 Hz split between wow and flutter is the usual naming).
- **Measured as a delay.** Arnardottir, Abel, and Smith (2008) model a tape echo's timing as separate periodic parts from the capstan and pinch wheel, plus a drift (Record: the abstract). Chowdhury (2019, section 4.4) records a pulse train through a machine, fits a periodic function to the timing, and moves a delay line with it. Mikkonen et al. (2023, section 3.1) measure the same way at 100 pulses a second and generate new trajectories with a trained model.
- **The Delay's wobble** (rule 20) follows this: a bounded offset of the read, made of a 0.4 Hz sine and a seeded random drift (wow) plus a 6 Hz sine (flutter). A bounded offset is used, not a speed that drifts, because a drifting speed is a random walk with no bound. At 100% its pitch change is about 1%, beyond a machine in good order, set for character.

### Noise

- The tape's noise comes from the random grain of the particles, from modulation noise while recording, from surface roughness, and from the playback electronics (Mikkonen et al. 2023, section 2; Daniel 1972, Record). The particles' random spread is the medium's background noise (Kadis).
- Noise added on the tape passes the playback equalisation. Mikkonen et al. (2023, section 7.3) found most of a measured hiss's energy at low frequencies, with peaks from electrical hum. That is after the machine's playback chain, not raw tape noise.
- In Chowdhury's model the hiss is not a separate source: it is what the hysteresis makes of the bias with no input (section 5.2). With a static curve, hiss must be added as its own source.
- **Signal to noise** on a good professional machine is about 72 dB at 30 ips, against the level that gives 3% distortion (Kadis, citing a manufacturer's figure). Slower and narrower tape is noisier.
- Noise reduction (companding) is a separate system around the recorder. The Delay leaves it out (rule 21).

### Dropouts

- A dropout is a moment where the tape leaves the head, from dirt, a crease, or worn coating. It is the spacing loss over a short time: a level dip that is deepest in the treble, because the loss is 54.6 dB per wavelength of spacing (Kadis).
- Chowdhury (2019, section 5.2) names dropouts and machine noises as the main difference between his model and the real machine, and does not model them. Välimäki et al. (2008) treat the faults of old recordings (Record).
- A model can raise the spacing `d` for a short, random time, which lowers the level and the cutoff together.

### Speeds

- Standard speeds are 30 and 15 ips for professional machines, 7 1/2 and 3 3/4 ips for general use, and 1 7/8 ips for the cassette (Kadis). The machine Chowdhury models runs at 3 3/4 and 7 1/2 ips.
- A faster tape has more output, a wider frequency response, a higher head bump, and less noise (Kadis). Speed is the one setting that moves loss and head bump together.

## What tape effects commonly offer

Fourteen tape effects were looked at, of four kinds: studio machine models (ChowTape, u-he Satin, Universal Audio's Studer A800 model, Waves J37, Softube Tape, Steinberg Magneto II), cassette and lo-fi colour effects (Wavesfactory Cassette, XLN RC-20, Baby Audio TAIP, Aberrant DSP SketchCassette II, Arturia Tape MELLO-FI, Goodhertz Wow Control), Eurorack modules (Ampersand Wear & Tear, Zlosynth Kaseta), and VCV Rack modules (ChowDSP's tape set, AmbushedCat Tape). Their documents are listed under [Product documents](#product-documents). The A800 and Magneto II entries rest on a review and on search excerpts, not on the maker's manual.

### How common each feature is

| Feature | How common | Notes |
|---|---|---|
| Drive into a saturating stage | Nearly all | Often with automatic make-up gain, or input and output linked in opposite directions. |
| Wow and flutter | Nearly all | Only the DAW built-in without a transport model lacks them. |
| Noise (hiss) | Nearly all | Off by default in some, on in others. |
| Output level and dry/wet | Nearly all | Machine models sometimes leave out dry/wet. |
| Tape speed | Common in machine models | 1 7/8 to 30 ips. 15 ips is a usual default. Cassette effects choose a deck and a tape type instead. |
| Treble loss that grows at a lower speed or with age | Common | |
| Tape type or formulation | Common | A choice of measured tapes. |
| Compression | Common | Usually its own control, apart from drive. |
| Dropouts or wear | Common in colour effects | Often with a rate, a depth, and a random spread. |
| Crosstalk between tracks | Some | |
| Oversampling or a quality choice | Some | One physical model also lets the user choose the equation solver. |
| Bias | Some | A trim around a "nominal" setting that is flat. Under-bias is brighter and more distorted, over-bias darker and cleaner. |
| Head bump as its own control | Rare | One machine model, up to 8 dB. Others move it only with the speed. |
| Record and playback EQ standard (NAB, IEC, AES) | Rare | Two machine models. |
| Calibration level (where 0 VU sits in dBFS) | Rare | Two machine models. |
| Azimuth (a time offset between the tracks) | Rare | |
| Modulation noise apart from hiss | Rare | |
| Noise reduction encode and decode | Rare | |
| Tape stop | Some colour effects and Eurorack | Outside the tape sound itself. |

### Conventions

- **Speed moves several things at once.** Where a product has a speed, it moves the treble loss, and usually the head bump and the noise too. Two also scale the wow and flutter with it. This matches the theory: every loss depends on `f / v`.
- **Wow and flutter: one knob or two.** Character effects tend to give one amount, sometimes with a balance between the two. Detailed models and the Eurorack modules give each its own depth and rate. Stated rates: wow from about 0.2 to 5 Hz, flutter from about 5 to 20 Hz. One wobble effect defaults to about 0.55 Hz. One machine model gives its largest wow and flutter as about 0.2 to 0.55%, worse at slow speed.
- **The wobble has a random part** in most products that describe it: drift, variance, or a randomised waveform. One effect exposes a seed.
- **"Flutter" means a fast pitch change** in most products. Two use it for a fast change of level instead. LoomDSP keeps the usual meaning.
- **Hiss.** Levels range down to about -96 dB, and up to about -36 dB on one Eurorack module. Several products mute the hiss when there is no input. Several let it follow or duck under the input. One makes it louder as the input falls. Machine models keep it steady, as a tape's hiss is.
- **Stereo.** Most treat the two tracks as one transport, so the wobble is the same on both. Some colour effects offer a stereo wobble, an offset between the sides, for width. Hiss is stereo where it is described.
- **Drive and level.** Make-up gain is the norm, so turning drive up changes the character more than the level.
- **Physical models expose the physics.** The one physical model shows the head spacing, the gap, and the tape thickness as controls, and the speed moves all three losses.
- **Several instances can be linked** across a mix in three products. LoomDSP's patch has no such need: one module can process a bus.

### Product documents

- ChowTape manual: https://ccrma.stanford.edu/~jatin/chowdsp/Products/ChowTapeManual.pdf
- u-he Satin user guide: https://u-he.com/downloads/manuals/plugins/satin/_Satin-user-guide.pdf
- Universal Audio Studer A800, a review: https://www.soundonsound.com/reviews/universal-audio-studer-a800
- Waves J37 manual (a copy hosted by a third party): https://images.equipboard.com/uploads/item/manual/15102/waves-j37-tape-manual.pdf
- Softube Tape manual: https://softube.com/user-manuals/tape
- Goodhertz Wow Control manual: https://goodhertz.com/wow-ctrl/manual/?v=3.7
- Wavesfactory Cassette manual (a copy hosted by a third party): https://www.pluginboutique.com/system/resources/srcs/000/056/671/original/Cassette-User-Manual.pdf
- XLN RC-20 Retro Color manual: https://assets.xlnaudio.com/documents/rc-20-retro-color_manual.pdf
- Baby Audio TAIP manual (a copy hosted by a third party): https://images.equipboard.com/uploads/item/manual/107062/baby-audio-taip-manual.pdf
- Aberrant DSP SketchCassette II: https://aberrantdsp.com/plugins/sketchcassette/
- Arturia Tape MELLO-FI: https://www.arturia.com/products/software-effects/tape-mello-fi/overview
- Ampersand Wear & Tear manual: https://www.analoguehaven.com/ampersand-ampersand/wear-and-tear/manual.pdf
- Zlosynth Kaseta: https://schneidersladen.de/en/zlosynth-instruments-kaseta-grey
- ChowDSP in the VCV library: https://library.vcvrack.com/ChowDSP
- AmbushedCat Tape in the VCV library: https://library.vcvrack.com/AmbushedCat/Tape
- Steinberg Magneto II: from search excerpts of Steinberg's reference pages, which could not be opened.

## What this means for LoomDSP

- **Share what the Delay already does,** so the two never drift apart: the `tanh` stage with its anti-aliasing, the loss low-pass with the average's make-up, and the wobble. Moving them into one `loom_dsp::tape` module changes no arithmetic, so the Delay's reference renders stay bit-identical.
- **Speed is the main new control.** The theory says one number moves the loss and the head bump together (eq. 14). A short list of the standard speeds is familiar and maps to the theory.
- **Hysteresis is a cost question, not a sound question.** It is the most physical part, and the most expensive: 16 times oversampling and a solver. Oversampling waits for latency compensation (#538). A static curve is the usual first step.
- **Hiss and dropouts are new sources.** Each needs its own seed, to keep a patch deterministic.
- **Wow and flutter need a delay,** and a delay needs a base time so the read never runs ahead. A base that grows with the wobble's amount keeps a module with no wobble free of latency, so it can sit beside its dry signal.

## Sources

Each is marked **Read** (the text was opened) or **Record** (a library or publisher record was checked, the text was not opened).

1. J. Chowdhury, "Real-Time Physical Modelling for Analog Tape Machines", *Proc. 22nd Int. Conf. Digital Audio Effects (DAFx-19)*, Birmingham, 2019, pp. 292-298. **Read** (the DAFx-19 conference copy, through the Internet Archive): eq. 6 to 10 and 18 to 25, sections 3.3.1, 4.2 to 4.4, 5.1 to 5.3.
2. O. Mikkonen, A. Wright, E. Moliner, and V. Välimäki, "Neural Modeling of Magnetic Tape Recorders", *Proc. 26th Int. Conf. Digital Audio Effects (DAFx23)*, Copenhagen, 2023. **Read**: sections 2, 3.1, 7.1, and 7.3, figures 3 and 4.
3. M. Holters and U. Zölzer, "Circuit Simulation with Inductors and Transformers Based on the Jiles-Atherton Model of Magnetization", *Proc. 19th Int. Conf. Digital Audio Effects (DAFx-16)*, Brno, 2016. **Read**: the model rewritten in time.
4. J. Kadis, "Magnetic Recording: Analog Tape", lecture notes, CCRMA, Stanford University. https://ccrma.stanford.edu/~jay/subpages/Lectures/Lecture7-Magnetic_recording.pdf. **Read**: bias, equalisation, the loss terms, head bump, speeds, transport.
5. D. C. Jiles and D. L. Atherton, "Theory of Ferromagnetic Hysteresis", *J. Magnetism and Magnetic Materials*, vol. 61, no. 1-2, pp. 48-60, 1986. **Record**, as sources 1 and 3 cite it.
6. R. L. Wallace, Jr., "The Reproduction of Magnetically Recorded Signals", *Bell System Technical Journal*, vol. 30, no. 4, part II, pp. 1145-1173, 1951. **Record**: the origin of the spacing loss.
7. S. Arnardottir, J. S. Abel, and J. O. Smith III, "A Digital Model of the Echoplex Tape Delay", *Audio Eng. Soc. 125th Convention*, paper 7649, San Francisco, 2008. **Record**: the abstract.
8. E. D. Daniel, "Tape Noise in Audio Recording", *J. Audio Eng. Soc.*, vol. 20, no. 2, pp. 92-99, 1972. **Record**, as source 2 cites it.
9. H. N. Bertram, *Theory of Magnetic Recording*, Cambridge University Press, 1994. **Record**.
10. M. Camras, *Magnetic Recording Handbook*, Van Nostrand Reinhold, 1987, as source 1 cites it. **Record**.
11. V. Välimäki, S. Bilbao, J. O. Smith, J. S. Abel, J. Pakarinen, and D. Berners, "Virtual Analog Effects", in U. Zölzer (ed.), *DAFX: Digital Audio Effects*, 2nd ed., Wiley, 2011, pp. 473-522, section 12.5 (tape-based echo). **Record**.
12. V. Välimäki, S. González, O. Kimmelma, and J. Parviainen, "Digital Audio Antiquing: Signal Processing Methods for Imitating the Sound Quality of Historical Recordings", *J. Audio Eng. Soc.*, vol. 56, pp. 115-139, 2008. **Record**, as source 1 cites it.
13. J. G. McKnight, "The Fringing Response of Magnetic Reproducers at Long Wavelengths", 1971. **Record**: the title and year only, from a search listing; the venue was not confirmed.
14. IEC 60386:1972, "Method of Measurement of Speed Fluctuations in Sound Recording and Reproducing Equipment", and AES6, which follows it. **Record**: the standards' abstracts.
15. J. D. Parker, V. Zavalishin, and E. Le Bivic, "Reducing the Aliasing of Nonlinear Waveshaping Using Continuous-Time Convolution", *Proc. 19th Int. Conf. Digital Audio Effects (DAFx-16)*, Brno, 2016. **Read** for the Delay's rule 20 (eq. 9, 10, and 20), not opened again here.
