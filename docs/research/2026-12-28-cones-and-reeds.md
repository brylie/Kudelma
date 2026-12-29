# A cone and a double reed

28 December 2026. [Stage C, step C3](../product/instrument-catalogue.md#stage-c-breath) of [physical instruments](../design/physical-instruments.md). The oboe and bassoon have double reeds and bores that open out. A saxophone has one reed on a mouthpiece and a bore that opens out too. A duduk has a large double reed on a cylinder. Each player shapes the note differently.

The [held notes study](2026-12-29-held-wind-notes.md) covers how the baritone changes colour through a breath.

## What the cone gives us

On an ideal cone the standing waves fit one half wavelength, then two, then three, counting from the open end to the imaginary point of the cone. So if the length is L, the first resonance is c / (2 L). Its octave is available. The [clarinet](2026-12-28-clarinets.md) has a cylinder closed at one end and a different series.

We used the approximation of Helmholtz motion in reeds. The pressure has a short part and a long part in each cycle. The missing tip of the cone sets the time of the short part. The shorter this time, the further apart the dips in the spectrum. For example, a quarter of the total time gives a dip at every fourth harmonic. A test checks that result after rounding the edges with cubic curves. The curves are flatter for a soft note.

The pressure wave feeds a few resonances. The reed drives a mode above the pressure needed to start. Either insufficient air or a closed reed lets it decay. This gives independent control of how fast it builds and how long it rings. It leaves out the exact shape of the reed, the tone holes and the pressure wave returning from each one. The sketches fit the broad changes with pitch. They miss some strong changes between neighbours.

## Oboe

Two blades close together. Rolling the reed in raises the note and takes some of the edge off. The space between the blades changes what pressure it takes to close them. At a fixed setting, a light touch on a key produces a less steady note. On a long note, vibrato comes in after the tongue releases. On A4 the roll sweep covered about 40 cents each way. A pressure of 110% closed the blades. Easing off restored the sound without a new attack.

A single peak near 1.36 kHz caught the fifth on C4, but left 8.1 dB between the loudest and softest keys. A second band around 1.64 kHz helped on the way up. The blend changes continuously with pitch. High A now has a stronger second than first. On middle C the pictures show the same bright fifth above a quieter first harmonic. The sketch has too much energy above 4 kHz on medium C and too little in the sixth on C5. The recorded medium C tapers away earlier.

### Beside Kira Wharton's oboe

In Iowa files `Oboe.{pp,mf,ff}.C4B4.aiff`, take C and the medium A. From `Oboe.mf.C5B5.aiff`, take C, E and A. Cut each note before the next one starts. Read the first five harmonics from 0.25 to 0.75 s after the start, using a Hann window. Numbers are dB relative to the strongest harmonic. The power centroid is the mean frequency weighted by energy. The three key velocities are 0.25, 0.68 and 1.

| Key | Take | Sketch | Centroid in Hz, take / sketch |
|---|---|---|---|
| C4 soft | −8 −4 −13 −8 0 | −7 −7 −7 −5 0 | 1035 / 1084 |
| C4 medium | −13 −11 −10 −10 0 | −12 −11 −9 −6 0 | 1189 / 1188 |
| C4 strong | −14 −11 −20 −9 0 | −15 −13 −10 −6 0 | 1274 / 1240 |
| A4 | −18 −9 0 −1 −21 | −15 −7 0 −4 −19 | 1500 / 1380 |
| C5 | −18 −7 0 −16 −35 | −12 −4 0 −13 −27 | 1704 / 1416 |
| E5 | −17 0 −19 −33 −31 | −14 0 −18 −34 −37 | 1329 / 1307 |
| A5 | −7 0 −21 −28 −27 | −6 0 −25 −27 −30 | 1640 / 1585 |

The [ocarina comparison](2026-12-28-air-jets.md#what-changed-after-listening) prompted a second check. On these short notes leave out the first 30% or 410 ms, whichever is shorter, and the last 15% or 190 ms, whichever is shorter. Follow the first harmonic over the held part. On soft, medium and strong middle C, the middle 90% of its level covers 3.65, 0.34 and 0.30 dB in the recordings. The sketch gives 3.83, 0.41 and 0.34 dB. On E5 the sketch wavers more than the take, 1.33 against 0.29 dB. Across the seven notes, the median level away from the harmonics is 32 dB below the first harmonic in both.

## Bassoon

A narrow curved pipe, the bocal, carries pressure between the double reed and the long folded bore. Adding a length d changes the pitch by a factor of 1 / (1 + 2 d f / c). Here c is 345 m/s for warm air. On middle C, the ends of the ±15 mm sweep gave 268 and 256 Hz. The greater the starting frequency f, the larger the bend. The lip cushion changes the closing pressure and the balance of the upper harmonics.

The A to C around middle C, and D above them, can start an octave low. A player briefly opens a vent to help these notes start. The experiment lets alternate pulses differ in strength for the first 190 ms. With less vent, the pulses differ more, and a note half as high briefly joins the sound. The setting is read on each attack. A test compares the low component on fresh attacks of A3 with and without venting, and checks that the two notes settle together.

### Beside Max Wharton's bassoon

From the Iowa file `Bassoon.mf.C2B2.aiff` take C and G. From `Bassoon.mf.C3B3.aiff` take C, E flat, A and B. Use the same times as for oboe, at velocity 0.68.

| Note | Strongest harmonic in both | Centroid in Hz, take and sketch |
|---|---:|---:|
| C2 | 7 | 476 / 448 |
| G2 | 5 | 497 / 478 |
| C3 | 4 | 515 / 494 |
| E flat 3 | 3 | 510 / 476 |
| A3 | 2 | 468 / 464 |
| B3 | 2 | 504 / 498 |

A band near 503 Hz puts a different harmonic in front on each of the first five keys. A weaker one near 1050 Hz helps the higher notes. On A3, the pictures show the second harmonic standing out in both. The recording has more fourth harmonic and less fifth. The sketch has too little low noise and a quicker release. On C3 the fifth in the recording is 33 dB below the fourth. In the sketch the difference is only 22 dB.

For the low notes use an 80 ms window to follow the first harmonic. Use 200 ms windows for the noise, leaving out 25 Hz either side of every harmonic. Over the six takes the median span of level is 1.55 dB, against 1.73 dB in the sketch. In both, the median level away from the harmonics is 23 dB below the first harmonic. The recorded G2 holds steadier than the sketch, 1.35 against 2.05 dB.

## Four sizes of saxophone

A reed beating on a mouthpiece closes against a fixed surface. We can use the same cone with different shapes for the pressure pulse and for the sound that leaves the bell. Two bands bring out the low and middle resonances. Some of the first harmonic goes straight through. The first attempt lost more than 12 dB on high tenor notes. A stronger first harmonic centred on the pulse and a brighter bell on the shorter tubes brought the span below 5 dB. Each size has its own range, body and time to fill.

A lower jaw lets the note fall. The top notes can fall further than the low ones. For subtone the lip cushions the reed. Adding a little air straight to the sound made it brighter. Sending this air through the body and bell instead and softening the reed made both the level and the brightness fall. On tenor C4, from no subtone to full subtone the level fell by 4.9 dB and the lab brightness went from 1005 to 821 Hz. On alto E4 it fell by 2.2 dB and the brightness went from 1563 to 842 Hz. This measure weights frequencies by amplitude. The centroid above weights them by power.

For growl the player hums into the mouthpiece. The sketch varies the pressure pulse at a second frequency near 143 Hz. This puts new lines on either side of the harmonics. At first this hid the played pitch halfway up the control. Squaring the depth leaves it clear to the meter at the middle setting in all four sizes. At full depth the meter can still follow a different pitch.

### Thirty single notes

Use the same measurements as on the bassoon. These are medians, with the recording first. The last column gives the power centroid on just one note. A weak first harmonic can make the noise measure look high, especially on the baritone.

| Instrument | Notes | Level span, dB | Between harmonics, dB | One note in Hz, take / sketch |
|---|---:|---|---|---|
| Soprano | 8 | 2.14 / 2.04 | −35 / −35 | A4, 870 / 761 |
| Alto | 9 | 2.13 / 2.04 | −33 / −33 | C5, 1034 / 1029 |
| Tenor | 8 | 1.61 / 1.72 | −32 / −32 | C4 medium, 525 / 524 |
| [Baritone](#a-closer-look-at-the-baritone) | 5 | 1.94 / 1.87 | −14 / −13 | F2, 936 / 932 |

- Michael Giles, Iowa, medium notes without vibrato. Use velocity 0.68. From `SopSax.NoVib.mf`, A flat 3, C, E and A in octaves 4 and 5, and C6. From `AltoSax.NoVib.mf`, D flat, E and A in octave 3, C, E, G and A in octave 4, C and A flat in octave 5. On soprano A4 the pictures have a strong second harmonic. The first sits 8 dB below it in the recording and 3 dB below in the model. On alto C5 the three lowest harmonics are close together in both. The fifth and sixth are too weak in the sketch. In both sizes the upper lines change together more in the model.
- VCSL tenor saxophone, Non-Vibrato. Use `BrettTenor_NV_Main`, first take, layer 2 at velocity 0.68 on sounding A flat 2, C3, E3, C4, E4 and C5. Layer 3 at full velocity on C4 and E5. Read the sounding pitch, an octave above the file label. On C4 the first is 15 dB below the second at medium strength and 3 dB below on the strong note. In the model the differences are 12 and 4 dB. The upper harmonics hold steady for longer in the sketch.
- Music Technology Group (MTG), Universitat Pompeu Fabra, Good-sounds on Freesound. [C](https://freesound.org/people/MTG/sounds/360240/), [D](https://freesound.org/people/MTG/sounds/360242/), [F](https://freesound.org/people/MTG/sounds/360245/), [G](https://freesound.org/people/MTG/sounds/360247/) and [A](https://freesound.org/people/MTG/sounds/360249/) on baritone, [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). Use short cuts of the high quality previews, mixed to mono and resampled at 48 kHz. Match levels for listening. The pitches measure in octave 2. Use velocity 0.85. The eighth harmonic of F2 is about as strong as the third in the take. The first sketch missed much of this bright sound. The compressed previews also limit the comparison of high frequencies.

## Duduk in A

The Armenian duduk has a wide double reed on a cylindrical tube of apricot wood. The shape matters. On a low, soft note, little sound escapes above the fundamental. The third harmonic comes through before the second. High notes let more of the second through. The loud low notes can gain many upper harmonics as the blades come together. Compare figures 4, 15 and 16 of Maugeais and Dalmont with the model below. On low soft notes they find the other harmonics more than 20 dB below the first. On the high fingerings only the second stands out clearly.

Use one growing mode on a cylinder. The first recipe with three locked harmonics missed the higher lines when played strongly. Add a fourth and fifth as the reed closes. Products of the moving parts give a few higher lines without extra clocks. The table gives dB relative to the fundamental, over 0.4 to 0.9 s. The velocities are 0.25 and 1.

| Key | Second | Third | Fifth |
|---|---:|---:|---:|
| A3 soft | −35 | −26 | −66 |
| A3 loud | −22 | −7 | −16 |
| A4 soft | −16 | −48 | −66 |
| A4 loud | −5 | −29 | −34 |

The bridle sets the gap. A wider gap plays flatter. Covering a hole by degrees moves through a whole tone. The middle of the travel makes more wind noise. A lip bend can raise the top A to B. The [scene](../../crates/kudelma-lab/scenes/duduk.scene) uses a second player for the *dam*, the continuous drone. Endless stands for circular breathing. The scale of the keyboard gives starting pitches. The lip and finger can make smaller intervals between them. The relation between finger travel and pitch here is a first approximation. The scene tests a pair of instruments on held notes.

### A second check on one note

The recording [duduk C3](https://freesound.org/people/blood_of_a_pomegranate/sounds/479213/) by blood_of_a_pomegranate is [CC0](https://creativecommons.org/publicdomain/zero/1.0/). The player shifted a B to C. Its measured pitch is near 262 Hz, sounding C4. Use the first three seconds of the preview, resampled at 48 kHz, with a fade at the cut. This gives another check on colour, with no evidence about the tuning or release of an unaltered note.

At velocity 0.96, the fourth harmonic of the first five-mode model was 32 dB below the strongest, against 20 dB in the recording. Increasing the even harmonics as the reed closes and letting the body fill more slowly brought this to 22 dB. The power centroid went from 350 to 358 Hz against 363 in the take. The pictures still differ. The recording has a clear seventh harmonic and the sixth gets stronger over the first second. In the model the seventh gets lost in the air and the sixth is weaker. With the bassoon measures the level varies through 1.80 dB in the recording and 1.69 dB in the sketch. The energy between harmonics is 39 and 40 dB below the fundamental.

## Checks

Repeat the [pipe checks](2026-12-28-air-jets.md#checks). Play every semitone at velocities 0.25 and 1 and at 44.1, 48 and 96 kHz. Each figure gives the worst reading. Span is the range of loudness at velocity 1. Band gives the change from 48 kHz in octave bands within 30 dB of the strongest. Each scene includes keyboard playing and movements from an LFO and a seeded random source.

| Scene | Sounding range | Cents | Onset, ms | Peak | Span, dB | Band, dB |
|---|---|---:|---:|---:|---:|---:|
| [Oboe](../../crates/kudelma-lab/scenes/oboe.scene) | B flat 3 to A flat 6 | 2.79 | 75 | 0.344 | 5.44 | 0.17 |
| [Bassoon](../../crates/kudelma-lab/scenes/bassoon.scene) | B flat 1 to D5 | 1.94 | 60 | 0.380 | 5.11 | 0.16 |
| [Soprano saxophone](../../crates/kudelma-lab/scenes/soprano-sax.scene) | A flat 3 to E6 | 2.09 | 50 | 0.228 | 3.10 | 0.17 |
| [Alto saxophone](../../crates/kudelma-lab/scenes/alto-sax.scene) | D flat 3 to A5 | 2.03 | 60 | 0.351 | 2.47 | 0.15 |
| [Tenor saxophone](../../crates/kudelma-lab/scenes/tenor-sax.scene) | A flat 2 to E5 | 2.04 | 65 | 0.284 | 4.17 | 0.16 |
| [Baritone saxophone](../../crates/kudelma-lab/scenes/baritone-sax.scene) | C2 to A4 | 2.62 | 75 | 0.463 | 4.63 | 0.54 |
| [Duduk](../../crates/kudelma-lab/scenes/duduk.scene) | F sharp 3 to A4, tested through B4 | 1.69 | 80 | 0.467 | 1.92 | 0.17 |

Sweep each control in eleven positions. Move each continuous control for a minute at half a cycle per second, using Follow for phase and Endless for the rest. The return to normal settings brought each pitch back within 2.13 cents. Twenty seconds of random controls on each instrument gave only finite samples and none at the limit.

On release, keep the gap shut if the player already closed the reed under pressure. Let the remaining vibration die away on a normal note. Using the [same two levels as on the clarinet](2026-12-28-clarinets.md#when-the-key-comes-up), the oboe took 80 to 90 ms, bassoon 120 to 130 ms and the first saxophones 110 to 150 ms. The revised baritone takes about 180 ms.

In the release build at 48 kHz on the M1 Pro, one player took 0.22 to 0.25% of real time. At 64 players the oboe took 13.14%, bassoon 13.48%, soprano 14.44%, alto 15.25%, tenor 14.81%, baritone 15.40% and duduk 13.15%. One player took 192 to 280 bytes. There are no tables of recorded data.

Compare with `kudelma-lab report --against` on the same machine. The 45 earlier instruments kept the same tuning, levels, onset, rate differences, random results and memory as at `b218576`. The only timing change the report flagged was the tambourine. On two more runs at low priority, 64 copies took 8.73 and 6.97% in the earlier build and 8.58 and 6.52% in this one. The increase did not repeat.

## A closer look at the baritone

After playing the [orchestra](2026-12-28-lips-and-bells.md#playing-together), return to the five MTG notes. The third and eighth harmonics on F2 are about equal on the recording. The sketch lost 8 dB on the eighth. It also kept nearly the same balance through the whole note. The other sizes of saxophone have different peaks, so change only the baritone.

### The low F

Give the bell a narrower peak at 700 Hz. A shorter closing pulse on the low middle keys puts more energy there. The eighth harmonic of F2 is near 698 Hz. The seventh of G2 falls in the same band. A short pulse also made a second bright strip between 8 and 10 kHz in the picture. Over the five notes its median share of the total power was −37 dB, against −53 dB in the recordings. Let the sound from the reed and the noise through the gap fall away together above 2.56 kHz. The share fell to −51 dB. Use 250 ms Hann windows at half overlap, from 0.60 to 2.85 seconds in the aligned clips. The recordings are compressed, so the exact level at the top is uncertain.

Compare power centroids from 0.25 to 0.75 seconds into each note. Take the peak near each of the first 14 harmonics relative to the strongest peak. The mean absolute difference over the 70 pairs fell from 4.24 to 3.74 dB. On F2 the eighth came within 1 dB of the third. The second harmonic of bottom C is still about 10 dB too weak. There is also too much of the second on G2.

| Note | Take, Hz | First sketch, Hz | Revised, Hz |
|---|---:|---:|---:|
| C2 | 493 | 593 | 501 |
| D2 | 600 | 647 | 640 |
| F2 | 936 | 712 | 932 |
| G2 | 911 | 734 | 915 |
| A2 | 728 | 662 | 674 |

### Moving the balance

The pressure changes the pitch, how much the low end carries, and the level of the whole note. Let the lower lip follow the pressure with a time constant of 60 ms. The difference between the two movements changes the contribution of the bell. Slow targets and a straight line between them, as on the [pan flute](2026-12-28-air-jets.md#a-closer-look-at-the-pan-flute), leave the filters and the pressure pulse running at the audio rate.

Start 0.41 seconds into the sound, stop 0.19 seconds before its end or 2.84 seconds from its start, whichever comes first. Measure the whole sound as the root mean square in 160 ms Hann windows every 5 ms. The median span between the fifth and 95th percentiles grew from 1.82 to 2.74 dB, against 2.87 dB on the takes. Using 80 ms Hann windows, the first harmonic alone went from 1.88 to 1.87 dB, against 1.94 dB. This missed most of the change. To see the balance on F2, follow pitch by the change of phase of the strong third harmonic in 128 ms Hann windows 10 ms apart. From 0.65 to 2.90 seconds in the aligned clips, the correlation of the third and eighth levels went from 1.00 to 0.65, against 0.16 on the recording. They still move too closely together.

Compare the attacks on the last two Fs in the [scene](../../crates/kudelma-lab/scenes/baritone-sax.scene). The tongue releases a strong note quickly. The soft attack takes longer to open up at the same velocity. At velocity 0.85 the median rise of the five tongued notes from −30 to −6 dB took 10 ms, against 40 ms on the first attempt and 10 ms in the recordings. Use 10 ms windows. The fall through the same levels took 180 ms, against 390 ms over the five full takes. Room sound and the way the player ends the note are hard to separate. Keep enough space for the next tongue stroke.

Across the normal keys at both strengths and three rates, the largest pitch error was 2.62 cents, the latest onset 75 ms and the peak 0.463. The loud span was 4.63 dB and the largest band difference 0.54 dB. The minute of modulation on each continuous control ended within 1.5 cents of the held note. Random controls gave no sample at the limit or outside the finite range.

The release build used 352 bytes and 0.24% of real time for one baritone at 48 kHz on the M1 Pro. Sixty-four took 13.92%. Only the baritone carries the extra filter and lip movement. The other three sizes gave the same samples in their scenes.

## Sources

- N. H. Fletcher, [The nonlinear physics of musical instruments](https://doi.org/10.1088/0034-4885/62/5/202), 1999, sections 3 and 6. See also [Fletcher, 1997](https://newt.phys.unsw.edu.au/music/people/publications/Fletcher1997.pdf), figure 3. The models of the opening, vibrato, pulse shape and losses here are our own.
- J. P. Dalmont, J. Gilbert and J. Kergomard, *Reed instruments, from small to large amplitude periodic oscillations and the Helmholtz motion analogy*, Acustica 86, 2000, pages 671 to 684. See also the comparison of [waveforms and the missing cone tip](https://dael.euracoustics.org/bin/EAA/aaua_dl?document_id=52662).
- UNSW, [double reed acoustics](https://newt.phys.unsw.edu.au/jw/double-reed-acoustics.html) and [saxophone acoustics](https://newt.phys.unsw.edu.au/music/saxophone/). [Mark Burns, 2007](https://libres.uncg.edu/ir/uncg/f/M_Burns_Response_2007.pdf) and [University of South Carolina](https://www.mccutchenhouse.sc.edu/study/colleges_schools/music/community/community_events/all_state_band_recordings/bassoon.php) on using the bassoon vents. [Playing techniques](https://content.byui.edu/file/a2377ea8-4143-4e78-b34e-9e3271a479a6/1/Chapter%209-Adding%20Variety-Sound%20Manipulations.pdf) on saxophone bends, growl and subtone.
- [National Library of Armenia, 2007, pages 105 and 106](https://haygirk.nla.am/upload/1941-/duduk_2007.pdf#page=105), on the range and the *dam*. [Duduk and its music](https://ich.unesco.org/en/RL/duduk-and-its-music-00092), UNESCO, Armenia. [The bridle and fingering](https://duduk.com/Arm-music-ins/Duduk/Duduk-Info/index.html) and [Omo's A duduk](https://www.duduk.com/Arm-music-ins/Duduk/Duduks-main/Duduks-By-OMO/A-duduk/index.html). S. Maugeais and J. P. Dalmont, [What makes the duduk special](https://doi.org/10.1051/aacus/2024037), 2024, for comparison.
- University of Iowa Electronic Music Studios, [oboe](https://theremin.music.uiowa.edu/MISoboe.html), [bassoon](https://theremin.music.uiowa.edu/MISbassoon.html), [soprano saxophone](https://theremin.music.uiowa.edu/MISsopranosaxophone.html) and [alto saxophone](https://theremin.music.uiowa.edu/MISaltosaxophone.html). The [terms](https://theremin.music.uiowa.edu/mis.html) allow use without restriction. [Versilian Community Sample Library](https://versilian-studios.com/vcsl/), CC0. The comparison files stay outside Git and the instrument.
