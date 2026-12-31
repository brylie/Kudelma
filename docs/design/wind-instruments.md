# Wind instruments

- **Kind** Living specification for Acoustic sources. MT-ACOUS-04, MT-ACOUS-05 and MT-ACOUS-06.
- **Status** Agreed for the eighteen instruments below by Brylie, 2026-12-31. [Design and listening notes](https://github.com/brylie/Kudelma/pull/1482).
- **Related** [Physical instruments](physical-instruments.md), [the lab](instrument-lab.md) and [how a breath becomes a note](../learn/how-a-breath-becomes-a-note.md).

## Playing a note

Each instrument has its own entry in the browser. The tables give the last part of its ID after `core.acoustic.`. All pitches are sounding pitches. A player can hold a key, change the note without another tongue stroke, and move a hand, lips or fingers while it sounds.

| Port | Direction | Meaning | Unpatched |
|---|---|---|---|
| Pitch | In | 0.1 per octave. A pitch change with the gate high slurs to the next note. | Middle C |
| Gate | In | A rising edge starts a stroke. Letting go releases the pressure. | Silent |
| Velocity | In | Key strength from 0 to 1. It affects level, attack, tone and air use. | 1 |
| Lungs | In | Breath phase from 0 to 1. Several players can follow one source. | The player sets the length |
| Out | Out | One audio channel per voice | |
| Breath | Out | The share of the breath used, from 0 to 1 | |
| Turn | Out | One trigger at the start of an automatic or led inhale while Gate is high | |

**Breath length** starts on Turns. At unit opening and pressure the supply lasts six seconds. Flow depends on opening times the square root of pressure. A gentle key narrows the opening and spends less air. Several strokes can use one breath. A rest of 180 ms refills it. Running out wraps the phase and leaves a 180 ms pause before a held note resumes. A fresh stroke can cut the pause short. The brass, saxophones and bass clarinet can ease off as they spend air.

**Endless** keeps Breath at zero and sends no Turn. A cable on Lungs takes over from either choice. Breath length dims and reads “Led by Lungs”. The picture shows the phase and the playing state. A phase alone cannot give a time in seconds. The player keeps the air already used until the cable comes out. The last tenth of the incoming phase is for breathing in. Holding that value gives one Turn, even with a slow or stepped source. A held key speaks again when the phase falls below 90%. The gate still has to be high. Endless and Lungs leave the long change of level to the player. Small changes of breath remain.

With Gate low, Breath still follows Lungs but Turn stays low. A key pressed during an inhale waits for the next exhale. It sends no late trigger, even if the key is down on the first frame. Connecting Lungs during a sounding note still sends one Turn if the incoming phase is in its last tenth. This keeps a free-running LFO from firing another part after a [stop](clock.md#rules).

**Technique** applies from the next stroke. Tongued is the starting choice. Soft builds pressure gradually. Accent adds pressure that falls away in 100 ms. Flutter pulses at 22 Hz. Staccato stops the air after 150 ms. On release a closed reed stays closed and an overblown pipe keeps its register through the fade.

**Seed** is a whole number from 1 to 65535, initially 1. A change starts with the next attack. Repeated notes continue the same stream. Each voice has its own small changes of pressure, tuning and air noise. **Octave** in the inspector shifts pitch by up to four octaves either way, initially zero.

## Instruments

The control tables give the starting values. Percentages run from 0 to 100% unless the table gives a range. Pressure runs to 110% on the reeds. 100% represents the static closing pressure. Low pressure can fail to start a note and high pressure can shut the reed. Returning to the middle lets it speak again. Controls move during a note except where the text says otherwise.

### Clarinet and Bass Clarinet

Both have Pressure 50%, Reed opening 49% (15 to 90%), Breath noise 10% and Brightness 50%. Opening the gap spends more air. Try Brightness on a wheel.

| Module | ID ending | Sounding range | What to listen for |
|---|---|---|---|
| Clarinet | `clarinet` | D3 to C6 | B flat clarinet. A stronger key brings out the odd harmonics. The second comes forward near A4. |
| Bass Clarinet | `bass-clarinet` | D flat 2 to B flat 4 | The low notes start slowly and settle from slightly sharp. The third can lead low down and dips in the middle register. |

The reed follows Fletcher (1999), section 6. The reflected waves follow McIntyre, Schumacher and Woodhouse (1983), sections I and II A. The tube runs at 64 steps per period. The player moves the opening and resistance. The bell and the return wave let individual harmonics rise and fall against the overall level. See [the reed](../research/2026-12-28-clarinets.md) and [held clarinets](../research/2026-12-30-held-clarinets.md).

### Saxophones

The four sizes have separate modules. Each has a different bore, bell response, air use and release. A closing reed drives a cone. The bore, mouthpiece and bell respond differently as the pressure changes. See [cones and reeds](../research/2026-12-28-cones-and-reeds.md) and [the measurements of jaw movement](../research/2026-12-29-moving-wind-harmonics.md).

Each starts with Pressure 54%, Reed opening 50% (15 to 85%), Jaw drop 0%, Subtone 0%, Growl 0% and Jaw vibrato 0 cents (0 to 35). The breath and reed still move with Jaw vibrato at zero. Raising it adds a regular movement after the attack. Each panel puts two controls beside Pressure. The inspector has all six. The example wheel moves the first control in the pair, except on Baritone where it moves Jaw vibrato.

| Module | ID ending | Sounding range | Beside Pressure | Playing movement |
|---|---|---|---|---|
| Soprano Saxophone | `soprano-sax` | A flat 3 to E6 | Jaw drop, Jaw vibrato | Releasing the jaw bends the higher notes further down. |
| Alto Saxophone | `alto-sax` | D flat 3 to A5 | Subtone, Reed opening | Cushioning the reed softens the higher harmonics and lets more air through. |
| Tenor Saxophone | `tenor-sax` | A flat 2 to E5 | Growl, Jaw drop | Humming into the mouthpiece changes the flow through the reed. The second harmonic can lead near middle C. |
| Baritone Saxophone | `baritone-sax` | C2 to A4 | Reed opening, Jaw vibrato | A low A key extends the range. On the lowest notes the lip follows the pressure more slowly. |

### Air jets

| Module | ID ending | Sounding range | Controls | Playing movement |
|---|---|---|---|---|
| Flute | `flute` | B3 to C7 | Pressure 60%, Jet angle 50%, Lip opening 50%, Breath noise 20%, Breath vibrato 0% | Jet angle changes the balance of even and odd harmonics. Soft takes longer to focus. Strong breath favours the octave. |
| Piccolo | `piccolo` | D5 to C8 | Pressure 58%, Lip focus 55%, Bore Tapered or Straight (Tapered), Breath noise 16% | Narrow lips reach the octave sooner. Straight brings up the third harmonic and weakens the second. |
| Soprano Recorder | `recorder` | C5 to D7 | Pressure 51%, Thumb leak 0%, Windway height 48%, Tongue hiss 28% | Thumb leak works with Pressure. At higher pressure a smaller leak can bring out the octave. Tongue hiss lasts up to 40 ms. |
| Pan Flute | `pan-flute` | F4 to C7 | Pressure 54%, Tilt away 0%, Lip opening 50%, Percussive air 12%, Breath vibrato 0% | Tilt lowers the pitch up to a semitone. Vibrato changes pressure and pitch at 4.7 Hz. Overblowing favours the third harmonic. |
| Ocarina | `ocarina` | A4 to D flat 6 on Standard, B flat 5 to B6 on Small | Pressure 50%, Area covered 0% (0 to 25%), Finger vibrato 0% (0 to 6%), Vessel Standard or Small (Standard), Wind noise 18%, Breath movement 50% | Coverage lowers pitch. The finger dips it at 5.3 Hz. Strong breath raises pitch without a register jump. |

Fletcher (1999), sections 3 and 8, gives mode growth and jet motion. The flute uses travelling waves at 32 steps per period, after McIntyre, Schumacher and Woodhouse (1983). Aiming the jet follows Fletcher and Douglas (1980), equations 2 and 4. The smaller pipes use two resonances. The ocarina uses one. See [air jets](../research/2026-12-28-air-jets.md) and [held winds](../research/2026-12-29-held-wind-notes.md).

### Double reeds

| Module | ID ending | Sounding range | Controls | Playing movement |
|---|---|---|---|---|
| Oboe | `oboe` | B flat 3 to A flat 6 | Pressure 52%, Blade gap 50% (10 to 90%), Reed roll 50%, Vibrato 1.3 cents (0 to 36) | Rolling the reed bends both ways. A soft note wavers more. |
| Bassoon | `bassoon` | B flat 1 to D5 | Pressure 54%, Bocal 0 mm (−15 to 15), Vent 100%, Lip cushion 50%, Vibrato 3.4 cents (0 to 26) | Vent acts on the next attack of A3 through C4 and D4. Other notes ignore it. The lower octave fades as the vent opens and disappears at 100%. |
| Duduk | `duduk` | F sharp 3 to A4, up to B4 with lips | Pressure 54%, Bridle 50% (10 to 90%), Lip bend 0 cents (−120 to 200), Hole cover 0%, Lip vibrato 1.6 cents (0 to 38) | Duduk in A. Covering the hole lowers the pitch up to a whole tone. The middle of its travel lets more air through. Endless supports a second player's dam. |

The reed closes and a mode grows after Fletcher (1997, 1999). The missing tip of a cone sets the pulse width after Dalmont, Gilbert and Kergomard (2000). On the duduk the two blades drive a cylinder. See [cones and reeds](../research/2026-12-28-cones-and-reeds.md).

### Brass

Lip slur starts at 0% and goes from −100% to 100%. Passing 72% in either direction jumps to a neighbouring resonance. Easing back to 68% brings the player home. A fresh stroke makes a new choice.

| Module | ID ending | Sounding range | Controls | Playing movement |
|---|---|---|---|---|
| Horn | `horn` | B flat 1 to F5 | Pressure 58%, Lip slur, Hand 0%, Cuivré 22% | French horn in F. The hand flattens and quietens the note. Near closure the high harmonics come forward. Cuivré adds edge even with the bell open. |
| Trumpet | `trumpet` | E3 to D6 | Pressure 60%, Lip slur, First, Second and Third valve 0%, Third slide 0 mm (0 to 35), Mute Open, Straight or Cup (Open) | B flat trumpet. The air path narrows halfway through a valve stroke. The third slide lengthens the third valve loop. Mute changes during a held note. |
| Trombone | `trombone` | E2 to C5 | Pressure 60%, Slide travel 0 mm (0 to 620), Lip slur, F trigger 0%, Plunger 0% | Tenor trombone. Slide travel adds length to both arms. The trigger lowers the open note by a fourth. The plunger changes the upper harmonics. |
| Tuba | `tuba` | C1 to C4 | Pressure 60%, Lip slur, First, Fourth and Long fifth valve 0% | CC tuba. Slur down from C2 to the pedal C1. Fourth and Long fifth together reach F1 from C2. |

Valves and the trigger start at 0% and slides at 0 mm. Moving them adds pipe to the note chosen by Pitch. On Trumpet, **First valve** moves the first piston. At 50% the piston partly blocks the air. The inspector also has Second valve, Third valve and Third slide. The example wheel moves the first piston. On Tuba the wheel slurs down. The three valves on this instrument are the first, fourth and long fifth. Flow through the lips follows Fletcher (1999), equation 7.2. The hand follows Watts (2009), figure 14. Pressure changes the pulse and the strength of the reflected wave. See [lips and bells](../research/2026-12-28-lips-and-bells.md) and [moving harmonics](../research/2026-12-29-moving-wind-harmonics.md).

## Faces

Show air remaining beside the part the player moves. The picture reports the playing state. The controls set it. A clarinet shows its reed opening and sounding length. A lower note fills more of the tube. A louder one makes it brighter. With the key up the picture reads “Ready”, even with Breath length set to Endless. During a note the short label gives the first applicable state, Reed shut, Too soft to sound, Breathing in, Endless, or the estimated breath in seconds. With reduced motion the picture updates every 250 ms.

Show the jet or opening on each pipe. Show the oboe blades meeting, the bassoon vent at the attack and the duduk finger with the bend in cents. The saxophone faces show the straight or bent bore and the movement of the jaw, the cushioned reed, the growl or the depth of the jaw vibrato. Pair Hand with Cuivré on the horn. Show the first piston and its halfway point beside the trumpet mute. Pair Fourth valve with Long fifth valve on the tuba. Slide travel on Trombone uses a horizontal fader. Moving it to the right extends the slide in the picture above it. The model leaves out individual key noises and a full fingering system.

## Acceptance

The [physical instrument checks](physical-instruments.md#acceptance-criteria) apply to each instrument. Also check the following.

- Each name opens its own module, help page and example. A keyboard alone plays a note. Gate low leaves silence.
- Repeating a note continues the stream. Changing Seed or Technique while holding a note affects the next attack. Reset repeats the first note. A graph edit keeps an ongoing note and the air already used.
- A strong note spends the same breath faster than a soft one. Endless sends no Turn. A stepped phase on Lungs gives one Turn per inhale. Unplugging returns control to Breath length.
- The lab and the module use the same voice. Check low, middle and high notes, soft and loud. Check each gesture, the upper registers, and recovery after a closed reed or a lip slur.
- The four saxophones have distinct controls on the panel and keep the other movements in the inspector. Each example moves its own playing control.
- On trumpet, compare half with full travel, correct a first and third valve combination with the slide, and change mutes on one stroke. On tuba, compare the first and fourth valves with the fourth and long fifth. Check the pedal slur both ways.
