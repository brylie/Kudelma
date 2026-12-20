# Instrument Progress

Where each acoustic instrument stands: built or not, compared with a recording or not, how far it is from that recording, and what Brylie hears.

- **Kind:** living record. The [instrument catalogue](instrument-catalogue.md) holds the plan and the order. This page holds the state.
- **Last measured:** 2026-12-20, with the tour of the [acoustic review](../dev/acoustic-review.md#play-a-build), on the revision before the marimba's low bars changed (#1308). The marimba's own tables are newer.
- **Why it exists:** so that work goes to the family that is missing or furthest from its recordings, and no family is polished while another waits.

## How to read it

**Compared with** names the open recordings a voice is measured against. The University of Iowa Musical Instrument Samples are single fortissimo notes. The Versilian Community Sample Library (VCSL, CC0) adds single takes of more instruments. No recording is kept in the repository.

**Distance** is the voice at full strength against its recording: how much brighter (+) or duller (−) it is, in octaves, in the attack and then in the body of the note. Half an octave is a difference that a listener hears at once. A recording is one player, one instrument, and one room, so one take places one point and proves little. A voice that is measured more closely has its own table in its family's specification, and that is said in the row.

**Heard** is Brylie's own words, with the date. A measure that improves is no proof that a voice sounds right: only this column says so.

**State** is one of:

| State | Meaning |
|---|---|
| Planned | In the catalogue, with no code |
| Built | Plays in the lab and as a module, and is not compared with a recording |
| Compared | Measured against at least one recording, and not yet worked on from that |
| Refined | Changed from the measurements, mode by mode or stroke by stroke |
| Accepted | Refined, and Brylie hears it as the instrument |

## How to keep it

- Change a row in the pull request that changes the voice, and name that pull request in the row.
- Run the tour after a family changes, and copy its distances here with the date above.
- Quote Brylie's words. Do not sum them up as "good".
- When a recording is added for a voice that had none, change its state to Compared.

## Struck bars and bells (MT-ACOUS-01)

Specification: [bars and bells](../design/bars-and-bells.md).

| Instrument | State | Compared with | Distance, attack and body | Heard | Open |
|---|---|---|---|---|---|
| Marimba | Accepted | Iowa, ten takes, three mallets, C2 to C6. VCSL, seven notes at three strengths. | [Its own tables](../design/bars-and-bells.md#the-marimba-against-recordings). From C4 up: −0.25 to 0.0, and 0.0. | 2026-12-20: "Wow! Much more clean and realistic! loving it". Later rounds: "They sound alright", and a yes to the low bars. | The click on C2, the fourth mode, and a second instrument that rings twice as long. #1300, #1304, #1308. |
| Xylophone | Built | None | | 2026-12-18: "all good", with the other bars | Recordings are in VCSL and Iowa |
| Vibraphone | Compared | VCSL, A4, a hard and a soft mallet | −0.06 and 0.0, +0.01 and 0.0 | 2026-12-18: "a little like a lo-fi ringtone, still a good start" | Motor and pedal are not compared |
| Glockenspiel | Compared | VCSL, one take, its octave not yet sure | −1.62, −0.17 | | The attack is far duller than the take. Check the octave first. |
| Celesta | Built | None | | | No open recording is found yet |
| Tubular bells | Built | None | | | Recordings are in VCSL |
| Singing bowl | Built | None | | | No open recording is found yet |
| Kalimba | Compared | VCSL, one take, its octave not yet sure | −0.06, −0.02 | | The recorded attack takes 45 ms to rise, ours 0.1 ms |

## Plucked strings (MT-ACOUS-02)

| Instrument | State | Compared with | Distance, attack and body | Heard | Open |
|---|---|---|---|---|---|
| Nylon guitar | Built | None | | 2026-12-18: "kind of nailed", and "a little metallic" | A CC0 nylon guitar collection is allowed and not yet fetched |
| Steel guitar | Built | None | | | |
| Harp | Compared | VCSL, D4, one take | −0.12, −0.22 | 2026-12-18: "really good" | |
| Lute | Built | None | | | |
| Koto | Built | None | | | Names and techniques are checked with sources of the tradition |
| Kora | Built | None | | | The same |

Brylie wants to hear each plucked instrument in its own register.

## Bowed strings (MT-ACOUS-03)

One row stands for the single player and for the section.

| Instrument | State | Compared with | Distance, attack and body | Heard | Open |
|---|---|---|---|---|---|
| Violin | Refined | Iowa, five takes, E5 to C6 | +0.2 to −0.75, and +0.1 to −0.3, but for A5 at −1.1 | 2026-12-18: the section's legato "too flat". Harmonics "like MIDI". Tremolo like "grating wool". 2026-12-20, after the body changed: the solo strings "still sound like electronic synthesizer or some kind of horn", the sections "a bit better". | The body's bridge hill and high cut follow the takes. A5 stays an octave duller, and the attack of the E string takes up to 0.75 duller: [why](../design/bowed-string.md#against-recordings). It reaches full level in 70 ms, where the takes need 50 to 240 ms. |
| Viola | Compared | Iowa, C4 on two strings | 0.0 and 0.0 on the C string, −0.45 and −0.71 on the G string | 2026-12-17: "good" for a first pass | One string for each note is not chosen as a player chooses it |
| Cello | Compared | Iowa, C3 and E3 | −0.25 and 0.0, +0.26 and −0.10 | 2026-12-18: legato "sounds nice" | E3 is 15 dB noisier in the attack than the take |
| Double bass | Refined | Iowa, E1 and A1 | +0.07 and +0.19, −0.02 and +0.10 | | The body's top follows the two takes. 7 to 14 dB noisier in the attack. #1292 mended its level in a phrase. |
| Erhu | Built | None | | | Names and techniques are checked with sources of the tradition |
| Viola da gamba | Built | None | | | |

Still open for the whole family: a held note that stands still where a recorded one moves ([measured](../design/bowed-string.md#against-recordings)), which Brylie hears in every solo voice, the erhu and the viola da gamba too ("artificial", 2026-12-20), the change of bow, the swell of legato, glassy harmonics, and sections that are up to 5.9 dB louder inside a phrase.

## Drums (MT-ACOUS-07)

| Instrument | State | Compared with | Distance, attack and body | Heard | Open |
|---|---|---|---|---|---|
| Snare drum | Compared | VCSL, one take, snares on | +1.47, −1.73 | | The furthest voice. The blow is far too bright, and then the snares' hiss is missing: the body is 27 dB less noisy than the take. |
| Tom | Compared | VCSL, a high tom, stick | −0.77, +0.13 | | |
| Frame drum | Compared | VCSL, muted | +0.72, +0.05 | | |
| Bass drum | Compared | VCSL, one take | +0.48, +0.22 | | The recorded attack takes 27 ms to rise, ours 2 ms |
| Timpani | Built | None | | | Recordings are in VCSL |
| Hand drum | Built | None | | | VCSL has congas, bongos, and a darbuka |

Brylie has not given a listening verdict on the drums.

## Shaken and scraped (MT-ACOUS-08)

| Instrument | State | Compared with | Distance, attack and body | Heard | Open |
|---|---|---|---|---|---|
| Maracas | Refined | None | | 2026-12-18: "sort of sound like maracas", then like "an egg shaker": wanted bigger, with more mass | #1273 |
| Shaker | Refined | VCSL, a large shaker, one stroke | +0.27, +0.49 | 2026-12-18: "sound basically like toys, like they're miniaturized in plastic" | Which instrument Shaker is, is Brylie's to say. #1273. |
| Tambourine | Refined | VCSL, a shake | +0.29, +0.32 | 2026-12-18: "closer", and still "a small child's toy" | The recorded shake takes 33 ms to rise, ours 1 ms. #1273. |
| Sleigh bells | Refined | VCSL, a shake | −0.25, −0.18 | 2026-12-18: "like a Christmas decoration" | #1273 |
| Güiro | Compared | VCSL, a medium scrape | +0.09, +0.08 | 2026-12-17: "really interesting". 2026-12-18: "still good". | The recorded scrape is longer than ours |

Brylie has not heard the shaken instruments since #1273.

## Not built

| Family | State | Recordings at hand |
|---|---|---|
| Reeds (MT-ACOUS-04) | Planned | Iowa. VCSL has a tenor saxophone. |
| Flutes (MT-ACOUS-05) | Planned | Iowa. VCSL has recorders and ocarinas. |
| Brass (MT-ACOUS-06) | Planned | Iowa |
| Struck strings (MT-ACOUS-09) | Idea | Pianos in Iowa and VCSL |
| Free reeds and organ pipes (MT-ACOUS-10) | Idea | VCSL has harmonicas and two organs |
| Buzzing and sympathetic strings (MT-ACOUS-11) | Idea | None found yet |
| Rubbed solids (MT-ACOUS-12) | Idea | VCSL has wine glasses |
| Gongs, cymbals, and steel pans (MT-ACOUS-13) | Idea | Iowa and VCSL |
| Voices (MT-ACOUS-14) | Idea | None found yet |
| Electric strings and tines (MT-ACOUS-15) | Idea | None found yet |

## What comes next

By distance among the built voices, on 2026-12-20:

1. **Drums.** All four compared drums are 0.5 to 1.7 octaves off, the snare the most, and two more have no recording yet.
2. **Violin.** One take of five, A5, is an octave duller in the body, and the attacks are up to 0.75 octaves duller. The other bodies are within a third of an octave.
3. **Glockenspiel.** One take, 1.6 octaves duller in the attack, once its octave is sure.

Ten voices are not compared at all. Comparing them is cheap, and comes before any of them is changed.
