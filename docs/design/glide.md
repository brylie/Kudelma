# Glide Specification

Slides a pitch to its new note, for a melody that bends from note to note and for a chord that moves slowly to the next one (MT-PITCH-06).

- **Kind:** living specification.
- **Status:** Agreed, M3.5.
- **Decision behind it:** none. Builds on [ADR-0038](../adr/0038-notes-travel-as-per-voice-signals.md) (notes travel as signals for each voice) and [ADR-0043](../adr/0043-unpatched-means-normalled.md) (unpatched means normalled).
- **Use case and requirements:** FR-LIB-13.
- **Related specs:** [Slew](p1-modules.md#sample-and-hold-and-slew-mt-rand-02-mt-level-04), [polyphony](polyphony.md), [scale and tuning](scale-and-tuning.md), [the slide rows](module-faces.md#the-slide-rows).
- **Code:** `crates/kudelma-dsp/src/glide.rs` (the algorithm), `crates/kudelma-modules/src/pitch/glide.rs` (the module), `face/slides.rs` in `kudelma-canvas`, and `faces/slides.rs` in `kudelma-app`.

## Goal

> I have four chords. I want each voice to slide to its next note, and all of them to arrive together after ten seconds.

The player patches Glide between the chords and the oscillator, and sets Time to 10 s.

**Why not Slew:** Slew limits the speed of any signal, and its times are for a change of 1.0. An octave is only 0.1 on a cable, so at Slew's slowest a whole tone takes 0.17 s. Slew also cannot know when a new note starts, so it cannot make a chord arrive together.

## The module

`core.pitch.glide`, in Pitch.

| Port | Kind | Unpatched | What it does |
|---|---|---|---|
| Pitch (`pitch`) | Pitch in | 0, middle C | The pitch to slide. |
| Pitch (`pitch`) | Pitch out | | The same pitch, on its way to each new note. |

| Parameter | Range | Default | Notes |
|---|---|---|---|
| Each slide (`each_slide`) | Same time, Same speed | Same time | What stays the same from one slide to the next. |
| Time (`time`) | 0.01 to 120 s, logarithmic | 0.3 s | How long each slide takes. Shown in Same time. |
| One octave (`one_octave`) | 0.01 to 120 s, logarithmic | 1 s | How long a slide of one octave takes. Shown in Same speed. |

- **The two numbers stand in one place,** and Each slide picks the one that shows. Each keeps its own saved value. *Why:* a press of Each slide must never change what a number means.
- **One time for up and down.** *Why:* a player who wants two uses Slew.

## How a voice moves

These rules do not depend on what sets the pace of a move.

1. **A slide is a straight line in pitch.** The output leaves from where it is, so it never jumps.
2. **An arrived voice is exact.** The output is then the input, bit for bit. The distance and the progress are kept in 64 bits. *Why:* a slide of two minutes moves less in one sample than a 32-bit pitch can show, so it would stall, or arrive beside the note.
3. **Voices** follow [polyphony](polyphony.md). A voice that a larger number of voices adds starts at its own pitch with no slide (rule 14 there), and the other voices go on. A voice that a new note takes again slides from the pitch it held (rule 24 there).
4. **A value that is not a number** counts as the last good pitch. A running slide goes on. A slide is at most 20 octaves long, so a huge value from a feedback loop cannot leave a voice on its way for hours.
5. **Same at every block size,** also one frame at a time in a feedback loop: the module looks only at the sample before.
6. **A live edit keeps every slide.** The running state goes to the new copy ([ADR-0022](../adr/0022-copies-take-state-from-the-running-instance.md)).
7. **The first pitch is taken with no slide:** after the module is added, after a reset, and when a cable is plugged in. *Why:* there is no note to come from. A new cable fades in over 5 ms ([live patching](live-patching.md), rule 9), and that fade passes straight through too. A cable moved from one source to another is the same input to the module, so the pitch follows its 5 ms fade; only a very wide move counts as new notes and slides, of more than about two octaves at 48 kHz.
8. **With no cable, the output is the input's default,** middle C, and nothing slides to or from it. *Why:* a player never played that note, and a slide from it would surprise them on stage.

## When a slide starts, and its pace

9. **A new note is a move of more than 10 cents from one sample to the next.** It starts a slide. *Why 10 cents:* a vibrato or a bend by hand moves far less in one sample, and every step of an equal tuning of the octave that Kudelma can hold is larger: 53 equal divisions have steps of 22.6 cents, and 64, the most, of 18.75 cents. A step from a sequencer or a keyboard is one sample long, so it is a new note at every sample rate. A very fast bend is spread over samples, so it may count as new notes at one rate and not at a higher one.
10. **A smaller move passes straight through,** also during a slide. The module keeps the distance from its output to its input, and only a new note adds to that distance. So a vibrato keeps its depth and its timing, and a slide ends on the bent note. *Why:* a glide is between notes. Smoothing everything is what Slew does.
11. **Same time: the slide arrives after Time,** however far it goes. Each voice does this by itself, so voices that change on the same sample arrive on the same sample.
12. **Same speed: the distance closes at one speed,** one octave in One octave. A longer way takes longer.
13. **A new note during a slide** starts from where the voice is. In Same time it takes the full Time again. In Same speed the voice goes on at the same speed toward the new note. *Why the full Time:* the time then always counts from the last note, so a chord still arrives together when it changes during a slide.
14. **A bend in jumps.** Some controllers send a fast bend as steps of more than 10 cents, most of all with a bend range of an octave or more. Each such step is a new note by rule 9. So in Same time the voice trails behind the bend, with no jump, and arrives Time after the last step. In Same speed it follows at its speed. A player who wants the bend at once adds it after Glide. *Why no guess at what is a bend:* the cable carries only a pitch, and a guess would be wrong on some real melody.
15. **A change of Time or One octave during a slide** changes the pace of the rest of it, with no jump. In Same time, a voice that is halfway needs half of the new Time.
16. **A change of Each slide during a slide** goes on from where the voice is. From Same speed to Same time, the rest of the way takes the full Time.

**A step that does not slide.** An imported tuning can have uneven steps, and one of 10 cents or less passes at once by rule 10. The help page says so.

**Another signal than a pitch** can go in. 0.1 then counts as an octave. An audio signal moves more than 10 cents in many samples, so it is smoothed. Slew is the module for that.

## The tile

It is a little wider than Slew. *Why:* "Same speed" and "1 min 12 s" must fit side by side. The [slide rows](module-faces.md#the-slide-rows) stand across the top. Under them stand Each slide, a two-way box, and the number.

The [icon](visual-system.md#module-icons) is two note heads with a line between them.

**Search.** "Glide" finds this module first. It has the search words "portamento" and "slide" too. Slew keeps its own.

## Acceptance criteria

- [x] Slides of 1, 2, 5, and 12 semitones all arrive on the frame that Time says, and never jump.
- [x] In Same speed an octave takes One octave, and a whole tone a sixth of it.
- [x] A new note during a slide makes no jump, and in Same time arrives a full Time later.
- [x] A vibrato of 0.3 semitones keeps its depth during and after a slide, in both choices.
- [x] Every step of 53 equal divisions slides, and a step of 9 cents passes at once.
- [x] A bend in jumps never makes the output jump, and the voice arrives Time after the last one.
- [x] A change of a time, or of Each slide, during a slide makes no jump.
- [x] A slide of 120 s at 192 kHz, eight octaves up, keeps moving and arrives on its frame, on exactly the input.
- [x] A new module, a reset, and a new cable start at the pitch with no slide.
- [x] When two voices of a five-voice chord change, the other three do not move at all.
- [x] When the number of voices drops and grows again during a slide, the voices that stay go on, and one that comes back starts at its own pitch.
- [x] A live edit during a slide does not change the sound, and an added voice starts at its own pitch.
- [x] The output is the same at block sizes 1, 77, and 512.
- [x] A value that is not a number leaves a slide as it was.

## Out of scope

- Sliding only between joined notes. It needs a gate.
- Curved slides, and steps of the scale on the way.
