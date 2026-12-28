# Clarinets in the instrument lab

28 December 2026. [Stage C, step C1](../product/instrument-catalogue.md#stage-c-breath) of [physical instruments](../design/physical-instruments.md). Both instruments are sketches. The numbers below are measurements. Listening is open.

## What makes the note

A [breath, a tongue and an air column](../learn/how-a-breath-becomes-a-note.md) keep different times. A note can start in a partly spent breath. A slur moves the pitch without a new tongue stroke. When a key stays down, the player can run out of air, stop for 180 ms and start again. A rest that long between notes also refills the lungs.

In a steady opening, speed varies as the square root of the pressure. The model uses that speed times the mean opening for the air spent. It leaves out the fast movement of the tip. Six seconds at unit pressure and opening, the gap, the pressure variation and the timings of the tongue are choices for this trial. The player can also hold a drone, or rest for the last tenth of a cycle set from outside. This separates three questions for a future patch. When did the note start? How much air is left? What does the player do on this attack?

The fast part uses a different calculation. In units of closing pressure, with a forward pressure drop `d`, the air flow through the reed is `z (1 − d) √d`. Here `z` sets the opening. The pressure in the bore is the sum of the two travelling waves. Their difference gives the flow, in matching units. Subtract twice the returning wave from the mouth pressure. The result is the drop plus the flow. Two Newton steps on the square root of the magnitude of the drop solve that equation. The flow can reverse. A shut reed passes no air.

## The tube

The old sketch on `6a130c0ae` gave 7.6 cents of pitch error at 880 Hz. At 220 Hz, changing the sample rate from 48 to 96 kHz changed one octave by 8.3 dB. The filter and fractional delay were inside the loop. Each trip through them changed the wave a little differently at each rate.

The new tube has 64 steps per period. The open end sends back an inverted wave after 32 steps. A symmetric spread about the return time keeps it in tune. The weights come from rows 8 and 4 of Pascal's triangle. An extra, wider pair softens quiet notes. The clock moves with the played pitch. Only the sound on its way out uses cubic interpolation. The clock can run slower or faster than the sound card. It gives the reed the same steps in both cases.

The first version on that clock held pitch but reached the lab limit under random controls. The opening now narrows near closure. The bell gives less gain as pressure or brightness rises. The bass needs a steeper cut at the bottom. Without it, the fundamental competed with the third harmonic in the lowest notes. Its attack starts slightly sharp and settles over a third of a second. E2, F2 and G flat 2 in the Iowa take each had a sharp first or second tenth of a second. The curve is an estimate, shared by all notes.

## Beside the recordings

The local Iowa files matched the SHA-256 values in their manifest. Split the scales at gaps over 120 ms, using 10 ms RMS levels within 30 dB of the peak. Take the half second starting 250 ms into each note. Use a Hann window, find the fundamental near the played pitch and compare the peaks at its multiples. The three numbers in each column are the levels of the first three harmonics in dB relative to the strongest. The last column compares the rise from 30 to 6 dB below peak, in 10 ms steps. It uses a different threshold from the lab's time to speak.

| Note | Take at 44.1 kHz, start frame | Velocity at 48 kHz | Take | Sketch | Rise in ms, take / sketch |
|---|---|---|---|---|---|
| C4 soft | `BbClar.pp.C4B4.aiff` 101430 | 0.25 | 0, −38, −27 | 0, −29, −20 | 240 / 80 |
| C4 loud | `BbClar.ff.C4B4.aiff` 90846 | 1 | 0, −31, −3 | 0, −31, −5 | 40 / 20 |
| A4 loud | same, 2063880 | 1 | 0, −9, −8 | 0, −12, −8 | 80 / 20 |
| Bass D flat 2 | `BassClarinet.mf.Db2Bb2.aiff` 93492 | 0.9 | −5, −26, 0 | −5, −28, 0 | 170 / 120 |
| Bass E2 | same, 758520 | 0.9 | −4, −51, 0 | −4, −28, 0 | 250 / 120 |
| Bass F2 | same, 978579 | 0.9 | −5, −44, 0 | −4, −28, 0 | 240 / 110 |
| Bass C4 | `BassClarinet.mf.B3Bb4.aiff` 298557 | 0.9 | 0, −37, −16 | 0, −39, −14 | 130 / 20 |

The loud C4 pictures show steadier lines in the model. The recorded upper harmonics move more and reach higher. The soft take starts much more slowly and runs sharp at 265.15 Hz. The sketch keeps the requested 261.63 Hz. Its third harmonic drops 15 dB between loud and soft C4. The take drops 24 dB.

For the bass at C4 a simple mix of the pressure and the return gave the second and third at −13 and −5 dB. Adding two taps a sixth of a period to either side of one period helped. At the third harmonic, each tap is half a cycle out of step. This only changes what leaves the tube. Lower down the third stands out in both, but the model's upper harmonics differ less from note to note. The longer rise below B flat 3 brings the low notes closer to the takes. The high ones still start sooner. These are differences to listen for.

The E2 pictures also show many more high lines in the take. Between 0.5 and 1.5 s of the comparison files, including 100 ms of lead-in, the band from 1 to 2.5 kHz had −6 dB of the total energy in the take and −22 dB in the model. The gap above 2.5 kHz is larger still. The model's low notes have fewer useful harmonics at 64 steps per period. Check whether the attack lacks air, and whether the bell needs a brighter high end.

## Checks

Every semitone from sounding D3 to C6 and D flat 2 to B flat 4, velocities 0.25 and 1, each at 44.1, 48 and 96 kHz. Each note lasts 1.5 s. Read pitch in 200 ms windows at 0.30, 0.65 and 1.20 s. Use the [lab measures](../design/instrument-lab.md#the-command) over the whole note for level and octave differences. The table gives the worst values. The level span is at full velocity.

| Sketch | Error in cents | Time to speak from C4 | Peak | Span | Change in any counted octave |
|---|---|---|---|---|---|
| Clarinet | 0.51 | 80 ms | 0.440 | 3.25 dB | 0.35 dB |
| Bass clarinet | 1.14 | 80 ms | 0.454 | 2.54 dB | 1.05 dB |

Sweeps of all seven controls at 220 and 110 Hz held through the middle. Below threshold the reed stops. At closing pressure it stops again. Easing off brings back the same note. Staccato ends early by design. A 0.5 Hz LFO at half the control range ran for 60 s on each continuous control separately, at C4 and A2. Follow was on for Phase. Other runs used Endless. Neither instrument hit the limiter, and both returned within 0.03 cents. This checks recovery. Listen for clicks as well.

Play [clarinet](../../crates/kudelma-lab/scenes/clarinet.scene), [bass clarinet](../../crates/kudelma-lab/scenes/bass-clarinet.scene) and [tongue](../../crates/kudelma-lab/scenes/clarinet-tongue.scene) with the [lab commands](../dev/commands.md#the-instrument-lab). The first two start with just keys and velocity. Later an LFO and seeded random steps take over. The last scene compares repeated notes with four attacks and a held note that needs another breath.

## Cost and repeatability

An early run with 64 bass voices reached 16.96% of real time. Keeping the last pitch step and cell avoids a division and a second split of the phase on held notes. Across five runs of the lab cost measure on an M1 Pro at 48 kHz, 64 clarinets took 12.48 to 13.03%, and 64 bass clarinets 13.12 to 14.50%. One copy took 0.17 and 0.18% respectively in the separate instrument reports. Each is under 1 KB. Neither adds a sample bank or a table of note data.

At 48 kHz, every semitone at velocities 0.25, 0.3, 0.9 and 1 gave the same samples before and after keeping the step. The three scenes also matched sample for sample in one block and in blocks of 117. The 20 s random runs peaked at 0.65 and 0.72, with no non-finite or limited samples. The other 39 instruments matched the saved report from `main` for tuning, onset, levels, octave bands, random controls and memory. Timings vary with machine load.

## Sources

- N. H. Fletcher, [The nonlinear physics of musical instruments](https://doi.org/10.1088/0034-4885/62/5/202), 1999, section 6, equations 6.1 to 6.4. Reed opening, flow and threshold.
- M. E. McIntyre, R. T. Schumacher and J. Woodhouse, [On the oscillations of musical instruments](https://www.damtp.cam.ac.uk/user/mem2/papers/MUS-ACOUST/mci-schu-woodh-jasa83.pdf), 1983, sections I and II A. Travelling waves and a spread reflection. The grid size, pressure curves and bell fits are our own.
- Christine Bellomy, University of Iowa Electronic Music Studios, [B flat clarinet](https://theremin.music.uiowa.edu/MISBbclarinet.html) and [bass clarinet](https://theremin.music.uiowa.edu/MISbassclarinet.html). The [collection terms](https://theremin.music.uiowa.edu/mis.html) allow use in projects without restriction. The recordings stay in the local reference folder. The instruments contain no recorded audio.
