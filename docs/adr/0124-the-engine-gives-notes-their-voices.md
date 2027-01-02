# ADR-0124: The engine gives notes their voices, and the player sets no count

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related requirements:** FR-VOICE-01, FR-VOICE-02, FR-VOICE-03, NFR-RT, NFR-PERF-01
- **Related decisions:** [ADR-0038](0038-notes-travel-as-per-voice-signals.md) (notes travel as per-voice signals) stands. [ADR-0030](0030-panels-hide-controls-a-mode-does-not-use.md) and [ADR-0115](0115-a-number-may-hide-a-control.md) stand, and the note sources no longer use their filter by a count. [ADR-0112](0112-a-patch-counts-its-upgrades.md) carries old patches over.
- **Specification:** [Polyphony, rules 12 to 20](../design/polyphony.md#room-for-the-notes)

## Context

Each module that gives notes their voices had a setting, Voices, from 1 to 16. Four of them started at 1. So a chord on a new MIDI Note played one note. An arpeggio cut each note when the next one started, unless the player found the setting and knew what it did. The setting also offered choices of Mode that depended on it.

How many notes can sound at once follows from the music and the patch. A player who sets it does work that the engine can do. They also have to know what a voice is before a chord sounds right.

The audio thread may not ask for memory (hard rule 1). So the engine has to make room for voices before a note starts.

## Options considered

1. **Keep the count, and start it at 8.** A chord works at once. The setting stays on ten modules, and a player still meets a number with no musical meaning.
2. **A gate carries its note's whole life, and every module makes voices inside itself as gates arrive.** There is then no bundle, and a voice exists only while its note rings. But a filter or an effect after the instrument no longer gets each note apart, so an envelope for each note is possible only inside one module. Every module needs its own allocator, and two modules fed by one keyboard may give a note to different voices. This undoes ADR-0038, and with it the patches that build an instrument from parts.
3. **The engine grows a cable while it plays:** one voice at first, and more as notes overlap. Nothing is made before it is needed. But a wider cable is a new schedule, made on the control thread. The second note of a chord would wait for it, by a time that depends on the computer, which breaks determinism (hard rule 3).
4. **A fixed room for each source, made when the patch compiles, and no setting.** Mode says whether notes sound together or one at a time, which is a musical choice. The room is never shown.

## Decision

Option 4.

- **No module that gives notes their voices has a voice count.** Mode has Poly, Legato, and Retrigger, and Poly is the default. MIDI Note and Voice Assigner also have Quietest, which is Poly with another rule for which note gives way.
- **Poly has room for eight notes from each source.** *Why eight:* it holds a chord in two hands and the tails of the chord before it. Sixteen would take the large reference patch over the engine's limit of 1,024 modules.
- **Legato and Retrigger have one voice.** So Mode shapes the graph, and it cannot be modulated, mapped to a MIDI control, or set by a Scene.
- **A voice with no note is nothing.** No face, count, or hover text shows an empty voice, or how many there could be. A cable says "Polyphonic" and not a number.
- **Unison keeps its number.** *Why:* how many copies of one note play is the sound itself.

## Consequences

- A chord, and the tails of an arpeggio, sound from a new patch with nothing set.
- Loudness must not follow the room. Rules 31 to 33 of the polyphony specification see to it: a one-voice sound beside an instrument plays once, and a chain that no gate ends follows the newest note.
- Eight voices cost more than one, also while seven of them are silent. One instrument on a keyboard takes about 1 to 3% of a core on the reference machine where it took under 1%.
- Voice Merge's Average is the mean of the notes that are held. With a fixed room, a mean over every voice would grow quieter for no reason the player can see.
- Nobody can ask for more than eight ringing notes from one source, or for three.
- Old patches are upgraded. One with one voice plays as before. One with fewer than eight lets notes ring longer, and one with more gives way sooner.
- A later engine may change the room, or stop the work for a voice that is silent, with no change to a patch.
