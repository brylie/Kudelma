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
| Speed and weight of the bow | 30% each way |
| How late the player is | up to 60 ms |
| How fast and how wide the hand rocks | 0.7 Hz and 40% each way |
| The noise of the hair | other random numbers |

A section has a **vibrato** control, which one player does not. A patch can rock the pitch of one player, but it cannot rock twelve hands that differ.

## Results

| What | Violins | Violas | Cellos | Double basses | Limit |
|---|---:|---:|---:|---:|---|
| Pitch, seven notes at 48 kHz | 2.3 cents | 2.8 | 2.6 | 1.1 | 5 cents |
| Pitch at 44.1 and 96 kHz | **5.6 cents** | 1.5 | 1.8 | 1.8 | 5 cents |
| Softest to loudest note | 5.1 dB | 5.9 dB | 3.7 dB | 4.8 dB | 6 dB, as proposed |
| Speaks, slowest note from middle C up | **255 ms** | **160 ms** | 70 ms | 60 ms | 100 ms |
| Random controls, 20 s, peak | 0.97 | 0.87 | 0.97 | 0.89 | 1 |
| One note with eight players | 1.9% | 1.9% | 1.9% | 1.9% | |
| For each player | 0.24% | 0.24% | 0.24% | 0.24% | 0.3% |
| 64 players | 15% | 15% | 15% | 15% | 16% |
| Memory for each player | 20 KB | 20 KB | 20 KB | 20 KB | 64 KB |

**Three numbers miss.** At 44.1 kHz the highest violin note is 5.6 cents off. The report's onset is when the sound reaches a share of its loudest, and a section swells by chance after it has started. At the usual setting the last player starts within 30 ms, and a player speaks within 25 ms from middle C up. So every player sounds within about 55 ms. The lab needs a measure of onset that fits a section.

**A limit for a voice is taken as a limit for a player.** The test of the 64 KB now divides a section's size by its players. This is a proposal.

## What was learned

1. **Mirrored pairs are wrong.** The first section had pairs, one player as far above the pitch as the other was below. Each pair then beat in step with the rest, and one viola note was 8.3 dB softer than another. Spread evenly with no mirror, the spread is 5.9 dB.
2. **Alike players add up.** Players who differ add up as noises do, with the square root of their number. Players who are the same add up in full. The level follows how much they differ.
3. **A rocking pitch costs more.** It made each player 50% dearer, as the string's filters were worked out anew 1,500 times a second. A small movement now gets a new loss filter at every fourth look, and new reading weights at every fourth sample.
4. **Forty players fit on this laptop,** at about 10% of one processor core.

**Numbers of our own:** all the differences between the players.

## Not done

- No comparison with a recorded section.
- A player is always as late, and as far off, as before. A real one varies from note to note.
- The players sit in one place. A section in stereo needs the patch, or a later step.

## Sources and patents

Making a section from several tone generators that are a little apart is old. US 4,205,580, 4,353,279, and 4,649,787, from the 1980s, are about it, as a search summary says, and are past their 20 years. The search found no later patent on many physical models with such differences. The patent offices' own databases were not searched. The method of the single player is the one of [the string family](2026-12-16-string-family.md).
