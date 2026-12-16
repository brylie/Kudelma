# Bowed String Specification

A bowed string with its body, calculated as it is played: violin, viola, cello, double bass, viola da gamba, and erhu. One player, or a section.

- **Kind:** living specification.
- **Status:** Implemented. Agreed by Brylie, 2026-12-16.
- **Code:** `crates/loom-modules/src/acoustic/bowed.rs` and `section.rs`, with what they share in `bowing.rs`; the algorithm in `crates/loom-dsp/src/bowed.rs` and `bowed/section.rs`.
- **Catalogue entry:** MT-ACOUS-03. **Use case and requirements:** UC13, FR-LIB-32, NFR-PERF-09.
- **Evidence:** [the viola](../research/2026-12-16-viola.md), [its techniques](../research/2026-12-16-viola-techniques.md), [the string family](../research/2026-12-16-string-family.md), [string sections](../research/2026-12-16-string-sections.md), and [erhu, viola da gamba, and fiddle](../research/2026-12-16-erhu-viol-fiddle.md).
- **Advice taken:** the module designer's, 2026-12-16.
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
| Velocity | Input | How fast the bow moves, beside Speed, followed while the note is held. For Plucked, how far the string is pulled, read when the note starts. | 1 |
| Arm | Input | Where the arm is. Moving it draws the bow, with no gate needed. | Still |
| Audio | Output | The sound, one channel for each voice | |
| Bow | Output | Where on the bow the string is, from 0 at its start to 1 at its end. Not on a section. | |
| Turn | Output | A trigger each time the bow begins to go the other way. Not on a section. | |

### Controls

| Control | Range | Default | What it does |
|---|---|---|---|
| Instrument | Violin, Viola, Cello, Double bass, Viola da gamba, Erhu | Viola | The body, the length of the bow, and how long the string rings |
| Technique | Long, Joined, Hammered, Bounced, Trembling, Harmonic, Plucked | Long | What the bow or the hand does with a note |
| Speed | −0.6 to 0.6 m/s | 0.2 | How fast the bow moves. Below 0 it moves the other way. |
| Weight | 8 to 150% | 40% | How hard the bow presses, as a share of what the string bears. Past 100% it growls. |
| Position | 4 to 25% | 10% | Where the bow is, from the bridge |
| Bow length | Endless, Turns | Turns | What happens at the end of the bow |
| Body | 0 to 100% | 80% | From the string alone to the body alone |
| Mute | 0 to 100% | 0% | A weight on the bridge |
| Hair | 0 to 100% | 40% | How rough the bow's hair is, which is its noise |
| Seed | 1 to 65535 | 1 | Picks the noise of the hair, and the players of a section |

A section also has:

| Control | Range | Default | What it does |
|---|---|---|---|
| Players | 2, 3, 4, 6, 8, 12 | 8 | How many play |
| Difference | 0 to 100% | 50% | How much the players differ in tuning, time, bow, and body |
| Vibrato | 0 to 50 cents | 12 | How far each player's hand rocks, at a speed of their own |

### Rules

1. **Weight follows speed and position by itself,** so any stroke in the middle of its range holds the note.
2. **The bow gathers speed only as fast as gives a clean start.**
3. **A fast bow runs out sooner.** A viola's bow at 0.2 m/s lasts about 3 seconds.
4. **A still bow is silent.**
5. **Pitch stays true while Weight is below 60%.** Above that it goes flat and then breaks, as on a real string.
6. **Every note is about equally loud at the defaults.** Half of the loudness that a faster bow gives is evened out.
7. **A note takes its technique when it starts,** and keeps it. A change is heard at the next note.
8. **Hammered and bounced strokes are played to their end,** however short the key is down.
9. **An instrument can play outside its normal range,** where the limits are not promised.
10. **Each player in a section is a whole instrument.** Nothing is copied or blurred.
11. **Bow goes up with one stroke and down with the next.** It tells the place on the bow, so a patch can see the turn coming. An endless bow only goes up, and starts again from 0 after each length.
12. **Turn fires when the bow really begins to go the other way:** at its end, with a new stroke, when the arm turns, with each tremble of a Trembling bow, and when Speed crosses 0. It does not fire for a Joined note, which goes on in the same bow, or for the first note. An endless bow has no end, so it never turns by itself.
13. **A new Instrument plays at once,** and what rang fades in a few milliseconds. *Why not at the next note, as on a plucked string:* an arm that moves has no note to wait for.
14. **Players who join or leave a section fade in 20 ms,** and the level follows how many are heard. A player who joins uses the first player's technique until the next note.
15. **The same Seed gives the same sound.** Each voice has its own noise and its own players.
16. **The bodies of the erhu and the viola da gamba are our own numbers,** and the help page says so plainly.

### Face

The part of the string beside its bridge, where the bow goes: a third of it, broken off at the right by two short strokes. A band shows how far the string swings. It opens from the bridge.

The bow crosses the string at Position, and the handle there moves Position alone. The bow slides as it is drawn. The string touches its one end when none of it is used, and its other end when all of it is, so the player sees the turn coming. It is an outline when the string is still, and filled while it sounds. It is wider when Weight is higher, and past 100% it has teeth on both edges. An endless bow is as high as the face.

A section shows one thin bow for each player, side by side round Position. They all move as the first player's does. *Why not each on its own:* the face shows how many play and when the bows turn. How far the players are apart is heard.

With Technique at Plucked there is no bow, and the band has its corner where the string is plucked. Speed, Weight, Hair, and Bow length do nothing then.

The words at the top right are the one thing a player most needs to know. The first of these that is true is shown:

1. "Rings 1.5 s" when the string is plucked.
2. "Still" when Speed is 0.
3. "Growls" when Weight is past 100%.
4. "Endless" when the bow has no end.
5. "8 players" on a section.
6. "Bow 3.2 s", how long one bow lasts at this Speed.

## Recipe

Two travelling waves and stick-slip friction (M. E. McIntyre, R. T. Schumacher, and J. Woodhouse, 1983), K. Guettler's friction curve and clean start (2002), J. C. Schelleng's limit of the weight (1973), friction that lags (E. Rabinowicz, 1958, and A. Ruina, 1983), and a tone filter for the body.

## Acceptance criteria

- [x] Each instrument meets the [limits](physical-instruments.md#limits), and each semitone of its normal range is within 5 cents. A section meets the limits of cost and memory for each player.
- [x] A keyboard alone plays it, and so does an LFO on Arm alone.
- [x] An LFO on any control makes no click.
- [x] Bow runs from 0 to 1, and Turn fires once for each turn.
- [x] A change of Technique during a note is not heard in that note.
- [x] Output is the same for every block size and every run.

## Out of scope

Bowed chords on one voice, strings that ring in sympathy, and the erhu's own strokes and finger slides.
