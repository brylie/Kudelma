# String Sections: Many Players Who Differ a Little

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-16.
- **Question:** can several calculated players make a section, and what does it cost?
- **Follows:** [The string family](2026-12-16-string-family.md).
- **Covers:** step B4 of the [instrument catalogue](../product/instrument-catalogue.md#the-order).

Do not update this snapshot later; write a new one.

## Method

The code is in `crates/loom-lab/src/sketch/section.rs`. The numbers are from `loom-lab report` with eight players. Release build, Apple M1 Pro, other work running. `string-orchestra.scene` plays four sections and a double bass section with harp and timpani.

**Nobody has listened yet.** So the question "how many players before it sounds like a section?" is still open.

## The recipe

Each player is a whole instrument. Nothing is copied, delayed, or blurred to sound like more. Two, three, four, six, eight, or twelve play. They differ in six things, and one control makes all of them smaller or larger:

| Difference | At its most |
|---|---|
| Tuning | 12 cents each way |
| Size of the instrument, which moves its body's peaks | 5% each way |
| Speed and weight of the bow | 20% each way |
| How late the player is | up to 60 ms |
| How fast and how wide the hand rocks | 0.7 Hz and 40% each way |
| The noise of the hair | other random numbers |

A section has a **vibrato** control, which one player does not. A patch can rock the pitch of one player, but it cannot rock twelve hands that differ.

## Results

| What | Violins | Violas | Cellos | Double basses | Limit |
|---|---:|---:|---:|---:|---|
| Pitch of the section, seven notes, at 44.1, 48, and 96 kHz | 2.7 cents | 1.0 | 2.2 | 1.6 | 5 cents |
| Softest to loudest note | 5.2 dB | **6.1 dB** | 4.0 dB | 4.9 dB | 6 dB, as proposed |
| 44.1 and 96 kHz, worst octave | **2.9 dB** | **2.0 dB** | 0.6 dB | 0.6 dB | 1.5 dB, as proposed |
| Random controls, 20 s, peak | 0.98 | 0.96 | 0.96 | 0.99 | 1 |
| One note with eight players | 1.97% | 1.97% | 1.91% | 1.97% | **0.3% for one voice** |
| 64 notes with eight players | 131% | 130% | 131% | 130% | **16%** |
| Memory of one copy, with room for twelve | 236 KB | 236 KB | 236 KB | 236 KB | **64 KB for one voice** |

**A section as one voice misses the limits of cost and memory,** as it is eight to twelve voices. For each player it is 0.25% and 20 KB, which is inside them. 64 players cost about 15% when 128 play (30.6%) and 16.3% when 512 play. Brylie decided that a section counts its limits by the player, and the [limits](../design/physical-instruments.md#limits) say so. The lab's test of the 64 KB counts players too.

**Each player alone** was measured too, all twelve of each section, at middle C and at a high note, at three sample rates. Each speaks within 65 ms, however late they come in, and is within 4.8 cents of their own tuning. A test holds this.

**The report's onset does not fit a section.** It reads up to 260 ms, and 1,230 ms once. It is the time until the level is within 6 dB of its highest, and a section swells by chance long after everybody plays.

## What was learned

1. **Mirrored pairs are wrong.** The first section had pairs, one player as far above the pitch as the other was below. Each pair then beat in step with the rest, and one viola note was 8.3 dB softer than another. Spread evenly with no mirror, the same spread fell to 5.9 dB.
2. **Alike players add up.** Players who differ add up as noises do, with the square root of their number. Players who are the same add up in full. The level follows how much they differ, and vibrato counts as a difference. A section at the usual settings is 4 to 7 dB softer than one player, which leaves room for twelve.
3. **A rocking pitch costs more.** It made each player 50% dearer, as the string's filters were worked out anew 1,500 times a second. A small movement now gets a new loss filter at every fourth look, and new reading weights at every fourth sample.
4. **A heavy bow moves the pitch of the highest notes.** At the violin's C7, more weight takes up to 5 cents from the pitch. So players differ by 20% in weight, and not by the 30% of the first try.

**Numbers of our own:** all the differences between the players.

## Not done

- No comparison with a recorded section.
- A player is always as late, and as far off, as before. A real one varies from note to note.
- The players sit in one place. A section in stereo needs the patch, or a later step.

## Sources and patents

Making a section from several tone generators that are a little apart is old. US 4,205,580, 4,353,279, and 4,649,787, from the 1980s, are about it, as a search summary says, and are past their 20 years. The search found no later patent on many physical models with such differences. The patent offices' own databases were not searched. The method of the single player is the one of [the string family](2026-12-16-string-family.md).
