# Bowed String Specification

A bowed string with its body, calculated as it is played: violin, viola, cello, double bass, viola da gamba, and erhu. One player, or a section.

- **Kind:** living specification.
- **Status:** Implemented. Agreed by Brylie, 2026-12-16.
- **Code:** `crates/loom-modules/src/acoustic/bowed.rs` and `section.rs`, with what they share in `bowing.rs`; the algorithm in `crates/loom-dsp/src/bowed.rs` and `bowed/section.rs`.
- **Catalogue entry:** MT-ACOUS-03. **Use case and requirements:** UC13, FR-LIB-32, NFR-PERF-09.
- **Evidence:** [the viola](../research/2026-12-16-viola.md), [its techniques](../research/2026-12-16-viola-techniques.md), [the string family](../research/2026-12-16-string-family.md), [string sections](../research/2026-12-16-string-sections.md), and [erhu, viola da gamba, and fiddle](../research/2026-12-16-erhu-viol-fiddle.md).
- **Advice taken:** the module designer's, 2026-12-16.
- **Background:** [How a bow sticks and slips](../learn/how-a-bow-sticks-and-slips.md).
- **Related:** [physical instruments](physical-instruments.md), [module faces](module-faces.md), [modulation](modulation.md).

## Goal

A keyboard plays a long viola note, and the bow turns when it runs out. Then the keys are let go, and a slow LFO becomes the arm that draws the bow. Nothing is recorded.

## Names and IDs

Two modules in the category Acoustic, with the same controls for the player:

| Module | ID | What it is |
|---|---|---|
| Bowed String | `loom.acoustic.bowed-string` | One player for each voice |
| String Section | `loom.acoustic.string-section` | Two to twelve players for each voice |

*Why two:* a section of eight costs eight times as much, and has three controls that one player does not need.

## Behaviour

### Ports

| Port | Kind | What it does | Unpatched |
|---|---|---|---|
| Pitch | Input | The note. It is followed at once, for slides and vibrato. | Middle C |
| Gate | Input | The bow is on the string and moves while the gate is high | Silent |
| Velocity | Input | How much of Speed the bow has, followed while the note is held. For Pizzicato, how far the string is pulled, read when the note starts. | 1 |
| Arm | Input | Where the arm is. Moving it draws the bow, with no gate needed. | Still |
| Out | Output | The sound, one channel for each voice | |
| Bow | Output | Where on the bow the string is, from 0 at its start to 1 at its end. Not on a section. | |
| Turn | Output | A trigger each time the bow begins to go the other way. Not on a section. | |

### Controls

| Control | Range | Default | What it does |
|---|---|---|---|
| Instrument | Violin, Viola, Cello, Double bass, Viola da gamba, Erhu | Viola | The body, the length of the bow, and how long the string rings |
| Technique | Détaché, Legato, Martelé, Staccato, Spiccato, Tremolo, Harmonic, High harmonic, Pizzicato | Détaché | What the bow or the hand does with a note ([techniques](#techniques)) |
| Speed | −0.6 to 0.6 m/s | 0.2 | How fast the bow moves. Below 0 it moves the other way. |
| Weight | 8 to 150% | 40% | How hard the bow presses, as a share of what the string bears. The note holds from about 10 to 60%. Past 100% it growls, and the note is still heard. |
| Position | 4 to 25% | 10% | Where the bow is, from the bridge |
| Bow length | Endless, Turns | Turns, and Endless on a String Section | What happens at the end of the bow |
| Body | 0 to 100% | 80% | From the string alone to the body alone. The string alone has the body's low cut too, so the slow push of a bow that turns is not heard |
| Mute | 0 to 100% | 0% | A weight on the bridge |
| Hair | 0 to 100% | 40% | How rough the bow's hair is, which is its noise |
| Seed | 1 to 65535 | 1 | Picks the noise of the hair, and the players of a section. A new one begins with the next stroke (rule 15). |

A section also has:

| Control | Range | Default | What it does |
|---|---|---|---|
| Players | 2, 3, 4, 6, 8, 12 | 8 | How many play |
| Difference | 0 to 100% | 50% | How much the players differ in tuning, time, bow, and body |
| Vibrato | 0 to 50 cents | 12 | How far each player's hand rocks, at a speed of their own |

### Techniques

The names are the ones that players and scores use. The help page explains each in plain words.

| Technique | What happens |
|---|---|
| Détaché | A new stroke for each note, as long as the note is held |
| Legato | The bow goes on, so the notes run into each other |
| Martelé | A hard, biting start and a short stroke |
| Staccato | A short stroke that the bow itself ends. It draws for 120 ms, or for nine waves of the pitch the note starts on when that is longer, as a low string needs more time to speak. Then the bow slows down and eases off for 200 ms, and comes to rest on the string. So the note fades, and the string is let go without a pluck. |
| Spiccato | The bow drops on the string and springs off, and the string rings a little |
| Tremolo | Very fast strokes, there and back, with a light bow (70% of the Weight) |
| Harmonic | A finger touches the middle of the string. It sounds an octave up. |
| High harmonic | A finger touches a quarter of the string, under a light bow. It sounds two octaves up, thin and soft. |
| Pizzicato | A finger plucks the string, nearer its middle than the bow would be. It rings for less than half as long as a bowed string does, because a soft finger stops it. |

### Rules

1. **Weight follows speed and position by itself,** so one setting fits every stroke. From about 10 to 60% the note holds.
2. **The bow gathers speed only as fast as gives a clean start.**
3. **A fast bow runs out sooner.** A viola's bow at 0.2 m/s lasts about 3 seconds.
4. **A still bow is silent.**
5. **Pitch stays true while Weight is below 60%.** Above that it goes flat and grows rough, and past 100% it growls. The note is still heard in the growl. *Why:* a real string pressed this hard loses its pitch, and becomes noise. No section plays so. So past 70% the weight comes ever nearer to a highest one, which is less near the bridge.
6. **Every note is about equally loud at the defaults.** Half of the loudness that a faster bow gives is evened out.
7. **A note takes its technique when it starts,** and keeps it. A change is heard at the next note.
8. **Martelé, staccato, and spiccato strokes are played to their end,** however short the key is down.
9. **An instrument can play outside its normal range,** where the limits are not promised. The pitch stops at 30 Hz and at 4,410 Hz. A High harmonic gets there soonest, as it sounds two octaves up: it goes no higher than 4,410 Hz, and at 3,520 Hz it is 4 to 12 cents flat.
10. **Each player in a section is a whole instrument.** Nothing is copied or blurred. The bows of a section are endless unless Bow length says Turns. *Why:* the players of a real section turn their bows at moments of their own, so that a listener hears no turn. A bow that turns drops its note by 13 to 30 dB for a moment, and twelve of them are heard as popping.
11. **Bow goes up with one stroke and down with the next.** It tells the place on the bow, so a patch can see the turn coming. An endless bow goes up, or down when Speed is below 0 or the arm moves back. After each length it goes on from the other end.
12. **Turn fires when the bow really begins to go the other way:** at its end, when the arm turns, with each turn of a Tremolo bow, and when Speed crosses 0. With Bow length at Turns, a new stroke turns it too, also one after a rest, as long as the bow has at least a tenth of its length ahead of it that way. With less, the stroke goes on the way it has room, as a player near the end of the bow does, and Turn does not fire. *Why:* a stroke that starts into the end of the bow turns at once, and the note starts with that turn. Measured on the double bass, such a note was 8 dB quieter over its first 300 ms than the same note from rest. The tenth is our own number. It does not fire for a Legato note, which goes on in the same bow, or for the first note. An endless bow has no end and goes on the same way with a new stroke, so only the arm, Speed, and Tremolo turn it.
13. **A new Instrument plays at once,** and what rang fades in a few milliseconds. *Why not at the next note, as on a plucked string:* an arm that moves has no note to wait for.
14. **Players who join or leave a section fade in 20 ms,** and the level follows how many are heard. A player who joins uses the first player's technique until the next note. Their bow starts at the same place and goes the same way. In a Tremolo each player trembles at their own pace, up to 15% from 6.5 times a second, so the bows of a section never turn together for long.
15. **The same Seed gives the same sound.** Each voice has its own noise and its own players, and the Seed decides how each player differs. A new Seed begins with the next note, for the noise of the hair and for the players alike. With the arm alone it begins when the bow next starts, from rest or as it turns, at most 20 times a second. *Why not at once:* other players bring other bodies, which must be built. An LFO on Seed would build them at every sample, and nothing would sound. So a random value for each note gives new players for each note.
16. **A section is about as loud as one player,** so one module can take the other's place. At the usual settings it is 2 to 4 dB softer (measured 2026-12-16; the [first sketch](../research/2026-12-16-string-sections.md) was 4 to 7 dB softer). *Why not the same:* twelve players who move as one must stay below full scale. At full bow speed and the usual Weight they come to 0.45 at most, and with a heavy one to 0.7 at most, from each instrument's lowest note up. A peak above 0.8 bends softly and never reaches full scale. A heavy, fast bow hardly comes to the bend within the range, and an arm that is thrown about does. Far below the range, where nothing is promised (rule 9), a heavy, fast bow would pass full scale without it: twelve erhus come to 1.1 at 42 Hz, with the bow near the bridge.
17. **The bodies of the erhu and the viola da gamba are our own numbers,** and the help page says so plainly.

### Face

The part of the string next to its bridge, where the bow goes: a third of it, broken off at the right by two short strokes. A band shows how far the string swings. It opens from the bridge.

The bow crosses the string at Position, and the handle there moves Position alone. The bow slides as it is drawn. The string touches its one end when none of it is used, and its other end when all of it is, so the player sees the turn coming. It is an outline when the string is still, and filled while it sounds. It is wider when Weight is higher, and past 100% it has teeth on both edges. An endless bow is as high as the face.

A section shows one thin bow for each player, side by side round Position. They all move as the first player's does. *Why not each on its own:* the face shows how many play and when the bows turn. How far the players are apart is heard.

With Technique at Pizzicato there is no bow, and the band has its corner at Position, like the handle. The hand itself plucks 2.5 times as far from the bridge, and never farther than 45% of the string: from Position 18% up it stays there. *Why not draw it there:* the corner would leave the handle that moves it, and the third of the string that is drawn is too short for the highest positions. Speed, Weight, Hair, and Bow length do nothing then.

The words at the top right are the one thing a player most needs to know. The first of these that is true is shown:

1. "Rings 600 ms" when the string is plucked.
2. "Still" when Speed is 0.
3. "Growls" when Weight is past 100%.
4. "Endless" when the bow of a Bowed String has no end. A section's bows are endless as a rule, so a section says how many play.
5. "8 players" on a section.
6. "Bow 3.2 s", how long one bow lasts at this Speed.

## Recipe

Two travelling waves, friction that sticks and slips and lags a little, a limit for the weight, and a tone filter for the body. The friction's curve and the clean start are from K. Guettler, "On the creation of the Helmholtz motion in bowed strings", *Acta Acustica* 88, 2002, which a research agent read.

The first texts on the rest were not opened: M. E. McIntyre, R. T. Schumacher, and J. Woodhouse, 1983, on the waves; J. C. Schelleng, 1973, on the weight; and E. Rabinowicz, 1958, and A. Ruina, 1983, on friction that lags. Our tests measure the pitch, the attack, and the weight that the string bears.

## Acceptance criteria

- [x] Each instrument meets the [limits](physical-instruments.md#limits), and each semitone of its normal range is within 5 cents. A section counts its cost and memory for each player. One player costs 0.25% of real time. 64 players in sections are just over the limit of 16%: they cost 16.7% when 128 play, and about 18% when 512 play. *Why:* every hand rocks, so the pitch of each string moves all the time, and its filters follow it. A small movement gets a new loss filter at every eighth look, 188 times a second at 48 kHz. That makes a player a little dearer than a single string. These small differences in sound are known too. The lab's tolerances stay as they are, and the modules ship with them (Brylie, 2026-12-16):
  - **Nearly the same sound at 96 kHz.** The lab proposes 1.5 dB in each octave. The highest notes differ by more: the violin 3.1 dB, the viola 1.6 dB, the erhu 2.8 dB, and 3.3 dB at 44.1 kHz. Sections of violins differ by 3.0 dB, and of violas by 1.8 dB. *Why:* a period of a high note has few samples, so the slip and the body's highest cut differ a little from rate to rate. At 44.1 kHz all but the erhu and a section of violins (2.2 dB) are within 1.5 dB.
  - **Even loudness in a section.** The softest and the loudest note of the violas are 6.0 dB apart, which is the lab's tolerance itself. The violins are 5.1 dB apart, and one player about 1 dB. *Why:* players who differ come together and drift apart by chance.
- [x] A keyboard alone plays it, and so does an LFO on Arm alone.
- [x] A bow at Weight 150% keeps the note in its growl (`a_growl_keeps_its_note`), more weight is never less (`more_weight_is_never_less`), and a heavy bow still speaks (`a_heavy_bow_still_speaks`).
- [x] Staccato fades while the bow slows down, and is then gone, sooner than Spiccato (`staccato_is_short`), speaks on the lowest note of each instrument (`a_low_staccato_speaks`), and High harmonic is softer than a bowed note (`a_high_harmonic_is_soft`).
- [x] An arm that moves after any stroke starts the string gently (`an_arm_starts_gently_after_any_stroke`).
- [x] An LFO on any control makes no click.
- [x] Bow runs from 0 to 1, and Turn fires once for each turn.
- [x] A change of Technique during a note is not heard in that note.
- [x] Output is the same for every block size and every run.

## Out of scope

Bowed chords on one voice, strings that ring in sympathy, and the erhu's own strokes and finger slides.
