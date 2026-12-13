# Hard sync

Why restarting one oscillator from another gives a bright, vocal sound with the other's pitch, why the restart must fall between samples, and why the jump needs a correction on both sides. For players who patch a sync cable and wonder what it does, and for module authors.

- **Kind:** explainer.
- **Used by:** [oscillators, hard sync](../design/oscillators.md#hard-sync), [DSP algorithms, hard sync](../design/dsp-algorithms.md#hard-sync).
- **Related:** [Phase and cycles](phase-and-cycles.md), [Distortion and aliasing](distortion-and-aliasing.md), [Phase modulation and FM](phase-modulation.md).
- **Code:** `loom_dsp::hard_sync`.

## What it does

Two oscillators run at their own pitches. Each time the first, the **master**, starts a new cycle, the second, the **slave**, starts its cycle again too, from wherever it was. So the slave's wave repeats at the master's rate: the sound has the master's pitch. But inside each repeat, the slave runs at its own speed, so the slave's pitch sets how many of its cycles fit before the restart, and where it is cut off.

Sweep the slave's pitch and the pitch you hear stays put while the colour moves, as a vowel does. That sweep is the classic sync sound.

## Where in the sample the restart falls

The master wraps between two samples, not on one. Its phase tells where: if it moved 0.05 of a cycle in the last sample and is now at 0.03, it passed 1 three-fifths of a sample ago. The slave then restarts at that moment, so by now it has already moved three-fifths of its own step.

Rounding the restart to the next whole sample would be simpler, but at 48 kHz one sample is 21 µs. A 1 kHz master has 48 samples a cycle, so a restart that lands up to a sample late makes each cycle a little longer or shorter than the last. That wobble is heard as roughness. This is why LoomDSP's `sync` input takes a phase, which carries the fraction, and not a trigger, which carries only the sample.

## Why the jump aliases, and the correction

A restart is a jump: the wave goes from wherever it was to where it starts. A jump has harmonics all the way up, and those above half the sample rate fold back as tones that do not belong ([distortion and aliasing](distortion-and-aliasing.md)).

The fix is the same one a saw uses at its own wrap. Replace the sudden jump with a smooth step a sample or two wide, by adding a small correction around it. The correction is a fixed curve, scaled by the size of the jump and placed at its fraction of a sample. A saw's own wrap is always a jump of 2, but a sync jump is whatever the wave was doing, so the size is worked out at each restart. A sine or a triangle cut part way up a slope also bends there, so a second, smoother correction rounds that corner.

## Why both sides

The correction reaches into the sample before the jump and the sample after it. But the sample before has already been played by the time the master's wrap is seen. There are two ways round it:

- **Play one sample late.** Then both parts can be added. In LoomDSP's measurements this leaves about 4% of the aliasing of a plain restart, on every shape.
- **Correct only the sample after.** No delay, but it leaves about 10% on a saw and about 40% on a sine or a triangle.

LoomDSP's oscillators play one sample late, from the master's first wrap until the sync cable is pulled. One sample is 21 µs, far too short to hear as a delay. It only matters when the slave must line up with another sound to the sample.

## Further reading

- E. Brandt, "Hard Sync Without Aliasing", ICMC 2001: band-limited steps mixed in at each sync.
- V. Välimäki, J. Pekonen, and J. Nam, "Perceptually informed synthesis of bandlimited classical waveforms using integrated polynomial interpolation", *J. Acoust. Soc. Am.* 131(1), 2012: the polynomial corrections, scaled by each jump's height.
