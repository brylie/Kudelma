# Drums

A kit of separate voices. Each one shapes a complete stroke with one envelope.

- **Kind:** living specification.
- **Status:** Implemented. Agreed by Brylie, 2027-01-01.
- **Catalogue entry:** MT-ACOUS-01, MT-ACOUS-07 and MT-ACOUS-13. **Use case and requirements:** UC13, FR-LIB-32, NFR-PERF-09.
- **Evidence:** [Drums](../research/2026-12-15-drums.md), [Kit drums](../research/2026-12-21-kit-drums.md).
- **Advice taken:** the module designer's, 2026-12-15.
- **Background:** [How struck things ring](../learn/how-struck-things-ring.md).
- **Related:** [physical instruments](physical-instruments.md), [module faces](module-faces.md), [modulation](modulation.md).
- **Code:** `crates/kudelma-modules/src/acoustic/drum.rs`; the algorithms in `skins`, `clap` and `cymbals` in `kudelma-dsp`.

## Goal

A trigger plays a tom, and a hard one makes it fall in pitch. A random source moves the stick over the skin, so no two strokes are alike. Nothing is recorded.

## Named voices and envelope

**Agreed.** Each row is a module in Acoustic. Its ID is `core.acoustic.` followed by the short name below. Tune sets the skin note, the palm resonance or a reference frequency for the whole plate. A cymbal has many unrelated pitches.

| Module | Short name | Tune (Hz) | Decay (s) | Sound |
|---|---|---|---|---|
| Kick | kick | 50 | 0.6 | Sweep sets the pitch fall |
| Snare | snare | 183 | 0.8 | Noise sets the wires and Tension tightens them |
| Tom | tom | 116 | 1 | Sweep sets the pitch fall |
| Rim | rim | 183 | 0.4 | Hoop moves the stick to the edge of a snare with its wires off |
| Clap | clap | 1370 | 0.35 | Spacing separates palm contacts by 2 to 35 ms. Spread goes from one pair of hands to four |
| Hat | hat | 380 | 1.5 | Open moves continuously from pressed to apart |
| Crash | crash | 210 | 4 | Wash brings out the noise between the ringing modes |
| Ride | ride | 260 | 5 | Bell brings out a pair of close tones |
| Concert Bass Drum | bass-drum | 40 | 6 | Wide skin with a long tail |
| Timpani | timpani | 172 | 6 | A skin over a kettle |
| Frame Drum | frame-drum | 98 | 2 | An open frame |
| Hand Drum | hand-drum | 313 | 1 | A bare hand on the skin |
| Djembe | djembe | 350 | 1 | Stroke selects Bass, Tone or Slap at the next gate |
| Bongo | bongo | 480 | 0.7 | High open, high mute, low open or low mute |
| Tabla | tabla | 260 | 1.5 | Na, Tin, Ge or Ke |

**Agreed.** Each pair has a single modulatable Stroke selector. The first two
choices play the higher drum and the last two the lower one. Each drum has its
own ringing skin and envelope. Striking one leaves the other free to ring.
Tune follows the high drum. Low tune sets the low drum independently, at
320 Hz on Bongo and 100 Hz on Tabla by default. A pitch cable moves the pair
together. The bongo has an open and a muffled touch on each drum. Tabla's
dayan has nearly harmonic low modes, with a bright edge stroke and an open
stroke. The bayan has a ringing and a stopped stroke.

Djembe models the air in the shell near 75 Hz and the skin near 350 Hz at the
usual tuning. Bass pushes the middle with a broad palm. Tone strikes nearer
the edge and leaves the skin free to ring. Slap has a briefer contact near
the edge and excites more high modes. Tone is the default. The tuning and
mode weights are estimates for one drum. See [sources](../research/2027-01-01-kit-voices.md).

Each rising Gate samples Velocity (0 to 1, normally 1). Zero skips the stroke.
Attack rises from the present level to full in 0 to 100 ms, normally at once.
Decay falls to silence in 5 ms to 12 s. Both use the Envelope module's one-shot
curve at power 2. A held gate cannot extend or repeat the stroke. The envelope
limits the whole sound including wires, wash and delayed hand contacts. The
instrument can die away sooner. A stroke after silence starts with no old ring.
Level scales the sound from silence to +6 dB, normally 0 dB. The upgrade
sets it to +3 dB to offset the drop per channel at centre pan.
Pan places it between the two
sides of a stereo Out at equal power. The face shows the two stages with
a dot for each playing voice. The knobs below the picture set the times.

Hat's Open input replaces its knob when patched. A falling value presses the
plates together and chokes a ringing stroke without another gate. Crash and
Ride use the [cymbal](cymbal.md) resonators with separate estimated distributions
of modes and no pedal. Clap uses short noise bursts through two resonant bands,
one for the palm and one for the impact. The [recorded strokes](../research/2027-01-01-kit-voices.md#listening-against-cc0-strokes)
guide the balance of the modes, the noise and the attack. No recording plays
in a module.

### Acceptance checks

- Each voice appears by name, plays at its defaults and repeats with the same seed.
- Short Decay stops every component even with Gate high. A second edge plays again.
- Closing Hat during a stroke reduces its tail. Pan at either end silences the other side.
- Old Drum patches open with the saved skin. Changes of instrument need separate voices.

## Wood and metal percussion

**Agreed.** Four Acoustic modules use the kit's Gate, Velocity, one-shot
Attack and Decay, stereo Out, Level, Pan, Variation, Seed and envelope
face. Each samples Tune in Hz and Hardness at the strike. Each Tune
covers an octave either side of its starting value. Hardness runs from
0 to 100%, starting at 50%. Harder contact excites higher modes.

| Module | Short name | Tune (Hz) | Decay (s) | Playing control |
|---|---|---:|---:|---|
| Agogô | agogo | 1047 | 0.8 | Bell chooses Low or High. Low starts selected. Tune sets the low bell. The high bell follows at 1486/1047 times that pitch. |
| Cowbell | cowbell | 460 | 0.5 | Mute runs from open at 0% to a stopped hit at 100%. It starts open. |
| Claves | claves | 2000 | 0.35 | Pair selects I or II. I starts selected. Tune sets the main tone of I. II sounds higher at 2352/2000 times that pitch. |
| Woodblock | woodblock | 1390 | 0.35 | Position moves from edge to centre. It starts halfway. |

Assign a modulation source to Bell, Pair or Position to change it
between strokes. Each agogô bell has its own ringing modes and
envelope. Striking one leaves the other free to ring.
Claves plays one pair at a time. On Cowbell,
Mute changes the balance of the next hit and can stop a ringing note.
Opening Mute again cannot bring back the energy lost. On Woodblock
a centre hit brings out the hollow low tone.

A short mallet pulse drives eight main modes per body. High and
Cowbell add two pairs of modes whose responses start in opposition.
As the faster one dies away,
[its partner becomes audible](../learn/how-struck-things-ring.md#a-rising-tone-in-a-fading-note).
A strong hit excites less of this late ring on High. Mute reduces it on Cowbell. The modes
follow OpenStax, University Physics I, §15.5 (2016). A harder strike
shortens the pulse. Each body has its own frequencies and decay times
fitted to VCSL strikes (2027). On wood, the high agogô and a stopped
cowbell, seeded noise also drives two broad resonances, one in the
body and one at the contact. On the sticks and bells, a brief tap
sits over a quieter, longer texture. This follows the tonal and noise model of Serra and Smith
(1990). The one-shot shapes the complete hit.

The [comparison with recordings](../research/2027-01-02-wood-and-metal.md)
gives the mode frequencies and explains the limits of these fits.

## Skins

### Ports

| Port | Kind | What it does | Unpatched |
|---|---|---|---|
| Pitch | Input | The tuning of the skin, followed while it rings, as a timpani's pedal does | Tune |
| Gate | Input | A rising edge strikes | Silent |
| Velocity | Input | How hard: louder, brighter, and a deeper fall of pitch | 1 |
| Out | Output | The sound, a stereo pair for each voice | |

### Controls

| Control | Range | Default | What it does |
|---|---|---|---|
| Hardness | 0 to 100% | 50% | From felt to wood, or from the palm to the fingers. On the kick drum, from a soft felt beater to a hard plastic one. 50% is the usual one. |
| Position | 0 to 100% | 50% | Where it is struck: 0% at the rim, 100% in the middle. 50% is the instrument's usual place. On the snare drum, the stick catches the hoop below about 8%: a rimshot. |
| Sweep | 0 to 3 | 0.4 on Tom, 1 elsewhere | How far a hard stroke falls, as a multiple of the real drum's fall |
| Ring | 0.2 to 3 | 1 | How long the main tone rings, as a multiple of its usual time. On bass drum, turn up to 3 for the long concert tail. |
| Damp | 0 to 100% | 0% | A hand on the skin. On bass drum, halfway gives a short, muffled stroke. Fully up stops the ring. |
| Noise | 0 to 100% | 60% | How loud the wires are. Shown for the snare drum. |
| Tension | 0 to 100% | 40% | Tighter wires need a harder stroke, and stop sooner. Shown for the snare drum. |
| Variation | 0 to 100% | 50% | How much one stroke differs from the next, as a player's do: its strength, its place and how hard the stick or beater lands. 0% repeats every stroke exactly. |
| Seed | 1 to 65535 | 1 | Picks the upper ring of the bass drum, the sound of the snare wires, and how the strokes vary. Each voice has its own repeatable pattern. |
| Octave | −4 to 4 | 0 | Shifts the pitch in octaves. In the inspector only. |

### Rules

1. **Each skin has its own tuning.** Ring, Damp and Octave are in the inspector. Stroke replaces Position and Hardness on Djembe, Bongo and Tabla. On Rim, Hoop replaces Position.
2. **Hardness, Position, Stroke and Hoop act at the next stroke.** Pitch, Sweep, Damp and Ring follow the ringing skin.
3. **The note is the pitch the drum settles on.** A hard stroke starts above it.
4. **A stroke takes half of what rings first,** so a roll builds up a little and stays bounded.
   Before the next attack, the ringing body keeps only the share still audible
   through the envelope. A soft stroke cannot bring back a loud stroke that
   has faded. The transition starts at the old level even when Attack takes
   time. On paired drums this applies only to the head that is hit.
5. **Stroke sets the touch on Djembe, Bongo and Tabla.** A slap is a hard hand near the rim, and a bass stroke is a soft one in the middle.
6. **The gate's end does nothing.** Damp stops a drum.
7. **Pitch is a switched input.** With no cable, each drum plays the note on Tune. *Why:* one number cannot be the usual note of a bass drum and of a hand drum, and a drum with no tuning cable has to sound like itself. A cable tunes it in the usual way, so a timpani plays a melody.
8. **Hand Drum combines two measurements.** The skin modes come from a doumbek and the air tone from a darbuka.
9. **Ring and Damp do different jobs.** Ring sets the free decay. Damp takes energy from what is already ringing. On bass drum, a hand in place at the next stroke also weakens the lowest mode and brings out a thump near twice the note. Moving the hand after the blow never changes the pitch or brings back lost energy.
10. **The same seed repeats the same performance.** It picks the fine detail of the snare wires, the upper ring of the bass drum, and how the strokes vary. Changing it leaves the skin ringing.
11. **Variation is a player's hand.** Each stroke lands a little harder or softer, a little nearer the rim or the middle, and with a slightly harder or softer touch than the one before. At 100% the strength moves by up to 18% (about 1.5 dB), the place by up to 5% of the knob and the hardness by up to 10%, most often by less. The hardness moves the high tones most: two takes of one VCSL stroke differ by 2 to 4 dB in each third of an octave above 1 kHz, and much less below. The draws come from the seed. At 0% the same velocity gives the same touch. The noise stream continues. *Why:* a real player never strikes twice alike, and an exact repeat sounds like a machine. Velocity still sets the accent, so a programmed rhythm keeps its shape.
12. **A rimshot is a stroke at the rim.** On the snare drum, a stick that lands within the outer 12% of the way to the middle also hits the metal hoop, and the hoop and shell ring with many close tones from 360 to 1400 Hz. At the rim itself the hoop takes most. This is not a separate technique: it is a place, as rule 5 says.
13. **The kick drum has two skins and the air between them.** Its lowest mode splits in two: one where the skins move together, near the note, and a stronger one 1.43 times higher where they move apart. Something soft inside rests on the batter skin, so the skin dies fast and the punch is short. The beater's click is the skin's own high modes, which the felt or plastic wakes and the filling stops within a few milliseconds.
14. **Octave moves the note by whole octaves.** With a cable in Pitch it adds to the cable's note, so a slide still follows. With none it moves Tune. It acts at once, as Pitch does.
15. **The note stops at 8 Hz and at 20,000 Hz,** a cable's note and a moved usual note alike. A mode of the skin at 45% of the sample rate or above is left out. *Why:* these are the limits the module already has, written down so that Octave adds no rule of its own.

## Recipe

The low modes of the round skin each have a pitch, a level and a time to fall by 60 dB. A hard blow stretches the skin and raises these pitches together. See H. Fletcher and I. G. Bassett, "Some experiments with the bass drum", *JASA* 64(6), 1978, figure 1 and tables II and III, and S. Dahl, "Spectral changes in the tom-tom related to striking force", *TMH-QPSR* 38(1), 1997.

On tom, bass drum and snare drum, a few short tones stand for clusters of higher modes. They follow the tuning cable but stay still during the fall. Sweeping each through the fall would give one clear sliding note where the recording has many close tones. The tom has a short strong mode at 1.84 times the note. It takes 0.46 s to fall by 60 dB at the usual tuning.

On Tom, Timpani, Frame Drum, Hand Drum, Bongo and Tabla, four bands
of contact noise follow the push. The higher bands fall away sooner.
The lower ones spread the sound around the strong modes. The hand
and stick controls set their strength when the blow lands.

On the bass drum, four bands of seeded noise stand for the close modes that keep ringing after the blow. Each fades at its own rate. The mallet excites them and a hand stops them with the skin. The room is separate. The idea of adding filtered noise to tones comes from X. Serra and J. O. Smith, [Spectral Modeling Synthesis](https://mtg.upf.edu/node/251), 1990. The band levels and decay times are our own fit to VCSL Bass Drum 2. The muffled stroke is our own fit to VCSL Bass Drum 1.

At 40 Hz, the lowest mode of the bass drum takes four seconds to fall by 60 dB. Ring at 3 gives twelve seconds. At half Damp, the thump near 84 Hz grows as two short modes start in opposite directions and one dies away first. Only the next strike takes this shape. The hand also takes energy from every mode and band already ringing.

The snare wires leave the skin only above a threshold. Their return takes time, so the stick speaks before the rattle. The wires can keep moving after the skin falls below the threshold. Tighter wires land sooner and need more movement to lift them.

The wires also take energy from the skin. The wires that land on the lower skin take a little of its motion in every sample, so the skin dies sooner and has no single clear tone. Wires at rest on the skin take a quarter as much as thrown ones. With Noise at 0 they take none, and the skin rings as it does with the wires off. In VCSL Snare Drum, Modern 1, v6, the skin near 200 Hz dies about nine times faster with the wires on than with them off. The model's dies about six times faster. The method is our own.

The standard texts on the skin (P. M. Morse, 1948) and on modal synthesis (J. M. Adrien, 1991) were not opened. A test checks the skin's numbers. The [evidence](../research/2026-12-15-drums.md#sources) names the source of each drum's numbers.

### The kick drum

The kick drum is the bass drum of a drum kit: 50 to 56 cm across, with a batter skin, a skin in front, and the air shut between them. The air couples the two skins, so the lowest mode splits in two, as on the tom and the snare drum (T. D. Rossing, *Physics Today*, March 1992). Its usual note is 50 Hz, and it is the strongest part of the sound. A partner mode just above it dies within 0.1 s, so the low end falls fast at first and then rings on a little. A soft filling lies on the batter skin, so every mode dies within half a second. The beater is a felt or plastic head that touches for 4 ms (soft felt) down to 0.08 ms (hard plastic). A harder beater wakes more of the skin's high modes: the click. A hard blow starts about 15% sharp and settles within 0.1 s.

The levels and rings are our own fit to the kick of Karoryfer Big Rusty Drums, velocity layers 10 and 11, rr1 (CC0, by Karoryfer Samples, measured in 2026), a kit kick with a felt beater. Its own note is lower, near 30 Hz: the pitch cable reaches it. The model's third-octave levels in its first 100 ms are within about 5 dB of the recording's from 50 Hz to 4 kHz. Its high tones fall by 20 dB in 4 to 5 ms, against 2 to 5 ms in the recording. The whole sound falls by 20 dB in about 0.06 s, against 0.03 s in the recording. VCSL Bass Drum 1, a damped orchestral drum, checks the spread between two strokes.

### The rimshot

Rim adds the vibration of the stick and a short burst of filtered noise
to a snare with its wires off. Hoop shifts the eight stick modes and brings
up the burst. Hardness lifts its centre frequency. The snare module uses
only the hoop and shell below.

The hoop and shell of the snare drum are 32 tones, drawn from 360 to 1400 Hz with steps that never repeat. They take 0.6 to 0.3 s to fall by 60 dB, and the higher ones are weaker. The numbers are our own fit to VCSL Snare Drum, Modern 3, rimshot v2 and v4, rr1, against HitSN v5. There, a rimshot adds many close peaks in that range, 10 to 20 dB above a plain stroke, which ring for 0.5 to 1.2 s. The model's rimshot is 5.6 dB louder than its plain stroke in the octave at 1 kHz, against 7.5 dB in the recording. Its added tones stand 17 to 20 dB above their neighbours, against 11 to 22 dB in the recording.

### Strikes against recordings

The levels, times and mallet settings use CC0 recordings from
[VCSL](https://versilian-studios.com/vcsl/) 1.2.2-RC and Karoryfer Big Rusty
Drums. The [kit measurements](../research/2027-01-01-kit-voices.md) average
the channels. The earlier [VCSL measurements](../research/2026-12-15-drums.md)
use the left channel. A second take checks the fit where there is one. The labels for strength belong to the recordings. They give an order, not an exact velocity.

| Drum | Takes used for the fit | What sets the numbers |
|---|---|---|
| Tom | Karoryfer 14 inch tom, t14_vl6, first take | The second round mode, mallet and upper clusters at a tuning of 116 Hz |
| Timpani | Timpani4_Hit_v4_rr1_Sum | The two lowest modes. At 172 Hz the main mode takes 1.45 s to fall by 60 dB. The lower mode at 0.81 times that frequency takes 0.51 s |
| Frame Drum | HDrumL_Hit_v3_rr1_Sum | The 98 Hz tuning and the 1.94 s fall of the lowest mode. The ratios come from a smaller frame drum tuned to 177 Hz |
| Hand Drum | Darbuka_1_hit_vl2_rr1 | The air tone near 144 Hz and its 1.74 s fall under a 313 Hz skin tone |
| Bass drum, open | Bass Drum 2, ff, mf1, mp1 | The strength of the low modes, the spread of peaks in each octave and how the octaves die away |
| Bass drum, hand on the skin | Bass Drum 1, v3, v5, v7, rr1 | The strong thump and the fall in level after it |
| Snare drum | Snare Drum, Modern 1, HitSN v3, v6 and v9 and HitNS v2 and v6, rr1. Modern 3, HitSN v4, rr1 and rr2 | The skin with the wires off, then the delay, colour and decay of the rattle with the wires on, and how much faster the skin dies with them. The weight of the skin near 160 to 200 Hz |
| Snare drum, rimshot | Snare Drum, Modern 3, rimshot v2 and v4 and HitSN v5, rr1 | The tones of the hoop and shell |
| Kick drum | Karoryfer Big Rusty Drums, kick, velocity layers 10 and 11, rr1 (not VCSL). Bass Drum 1, v5, rr1 and rr2 | The note, the third-octave levels, and how fast the beater's click dies. The spread between two strokes |

The four bands on the open bass drum centre on 350, 700, 1400 and 2800 Hz at the usual tuning. They take 1.65, 0.80, 0.51 and 0.25 seconds to fall by 60 dB at Ring 1. Their centres follow the pitch cable. Their times scale with the square root of Ring, so the extra time at the top of the control goes mainly to the low note.

The dry model leaves out the room. A room can keep high frequencies in a recording after the instrument itself has stopped making them. The [tour](../dev/acoustic-review.md#play-a-build) compares a dry voice with the recording as it stands.

The review tour compares Bass Drum 1 with Damp at 50% and Bass Drum 2 with Ring at 3. Other controls keep their defaults. The usual bass drum has no hand on the skin and a shorter free ring than the concert drum.

## Acceptance criteria

- [x] Each instrument meets the [limits](physical-instruments.md#limits), with the pitch read once it has settled. The [lab](instrument-lab.md) measures the octave levels at 44.1 and 96 kHz against 48 kHz. The snare's pitch is checked with Noise at 0, where it is within 0.1 cent. *Why:* with the wires on, they damp the skin so much that its tone has no single pitch, as on a real snare (VCSL Snare Drum, Modern 1, SN against NS), and a reading with them on comes out 25 to 80 cents off. The lab reads the snare's pitch with Noise at 0, and its other measurements with the wires on.
- [x] A hard stroke falls in pitch, and a soft one hardly does.
- [x] A very soft stroke on the snare drum does not rattle the wires.
- [x] A hand halfway on the bass drum brings out the thump. Ring at 3 keeps more of the low note after two seconds than Ring at 1.
- [x] An LFO on any control that acts at once makes no click.
- [x] Output is the same for every block size and every run.
- [x] The kick drum's third-octave levels in its first 100 ms are within 6 dB of the Karoryfer kick from 50 Hz to 4 kHz, and it falls by 20 dB within 0.15 s.
- [x] A harder beater makes a brighter kick.
- [x] On the snare drum, the skin near 200 Hz dies at least four times faster with Noise at the default than at 0.
- [x] On the snare drum, a stroke at the rim is at least 5 dB louder in the octave at 1 kHz than one at the usual place.
- [x] At Variation 0, two strokes with the same velocity use the same touch. Above 0, they differ, and the same seed repeats them.
- [ ] Octave 0 leaves Tune unchanged. Octave −1 on middle C plays the C below, within 1 cent where the instrument is in tune; and a note pushed past the range plays as the range rule says.
- [ ] With no cable in Pitch, Octave 1 plays Tune one octave up.

## Out of scope

The sound of the shell alone (a cross-stick), brushes, rubbed drums and gongs. Sacred drums are not made.
