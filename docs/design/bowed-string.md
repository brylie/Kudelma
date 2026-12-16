# Bowed String Specification

A bowed string with its body, calculated as it is played: violin, viola, cello, double bass, viola da gamba, and erhu. One player, or a section.

- **Kind:** living specification.
- **Status:** Agreed by Brylie, 2026-12-16. No module is built yet.
- **Catalogue entry:** MT-ACOUS-03. **Use case and requirements:** UC13, FR-LIB-32, NFR-PERF-09.
- **Evidence:** [the viola](../research/2026-12-16-viola.md), [its techniques](../research/2026-12-16-viola-techniques.md), [the string family](../research/2026-12-16-string-family.md), [string sections](../research/2026-12-16-string-sections.md), and [erhu, viola da gamba, and fiddle](../research/2026-12-16-erhu-viol-fiddle.md).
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
| Velocity | Input | How fast the bow moves, beside Speed | 1 |
| Arm | Input | Where the arm is. Moving it draws the bow, with no gate needed. | Still |
| Audio | Output | The sound, one channel for each voice | |
| Bow | Output | How much of the bow is used, from 0 to 1. Not on a section. | |
| Turn | Output | A trigger each time the bow turns. Not on a section. | |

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
11. **The bodies of the erhu and the viola da gamba are our own numbers,** and the help page says so plainly.

### Face

The string, with the bow across it at Position. The bow moves as it is used, so the player sees the turn coming. Its thickness is Weight. A section shows one bow for each player.

## Recipe

Two travelling waves and stick-slip friction (M. E. McIntyre, R. T. Schumacher, and J. Woodhouse, 1983), K. Guettler's friction curve and clean start (2002), J. C. Schelleng's limit of the weight (1973), friction that lags (E. Rabinowicz, 1958, and A. Ruina, 1983), and a tone filter for the body.

## Acceptance criteria

- [ ] Each instrument meets the [limits](physical-instruments.md#limits), and each semitone of its normal range is within 5 cents. A section meets the limits of cost and memory for each player.
- [ ] A keyboard alone plays it, and so does an LFO on Arm alone.
- [ ] An LFO on any control makes no click.
- [ ] Bow runs from 0 to 1, and Turn fires once for each turn.
- [ ] A change of Technique during a note is not heard in that note.
- [ ] Output is the same for every block size and every run.

## Out of scope

Bowed chords on one voice, strings that ring in sympathy, and the erhu's own strokes and finger slides.
