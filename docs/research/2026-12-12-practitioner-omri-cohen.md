# Practitioner Snapshot: Omri Cohen, Generative Ambient Patching

- **Kind:** Research snapshot. Non-normative.
- **Date:** 2026-12-12, on `main` after #1136 merged. Sources were read on this date.
- **Used by:** [Lens card: generative, voice by voice](2026-12-12-lens-generative-voice-by-voice.md), the first practitioner review.
- **Persona and use cases:** Ilmari, UC8 and UC12 in [personas and use cases](../product/personas-and-use-cases.md).

This is the pilot of a practitioner review. Our module reviews ask whether each module is right. A practitioner review asks whether the module collection lets someone with a real practice make what they make, quickly and live, and teach it. This snapshot records one practice from public sources, in our own words. The [lens card](2026-12-12-lens-generative-voice-by-voice.md) turns it into questions a reviewer can answer. Do not update this snapshot later; write a new one.

Omri Cohen is an ambient musician and a teacher of modular synthesis, mostly in a software modular environment. We chose this practice because self-playing, generative systems are a main LoomDSP user story, and because the teaching is public and large.

## How to use this document

- It names a person, products, and third-party modules as facts. Only research snapshots may do that (ADR-0018). The lens card and anything built from it use LoomDSP's own vocabulary.
- It records **techniques and habits**, never a patch recipe. Challenge patches built later start from a technique in the card, not from any one video. We do not recreate signature patches.
- Every claim carries one of three marks:
  - **[S] Stated:** a source says it in words. For a video, it is said in the video's transcript.
  - **[O] Observed:** read from the order and titles of a video's chapters only. Checkable, but it is our reading.
  - **† Unverified:** from a search summary. Needs a check before anything rests on it.

## Method

- Read one long interview ([S1]) and the teacher's own pages ([S2], [S3]).
- Read the description and chapter list of ten generative or ambient videos, from a blog that reposts them with the uploader named ([V1] to [V10]).
- Read the spoken transcripts of six of them ([V1], [V2], [V4], [V5], [V6], [V8]). The transcripts are evidence only: they are not kept in the repository, and nothing here quotes them.
- Sorted what the sources show into: what is made, techniques, how a patch grows, how the teaching runs, and tools.

**Limits.**

- Four videos ([V3], [V7], [V9], [V10]) were read from their chapter lists only. Their claims stay [O].
- Transcripts are automatic captions: module names are often misheard. Module names below come from the video pages where they could be checked.
- The paid courses could not be read: the course page returned only its title. The course outline below is from a search summary and is marked †.
- One video page in the search results ("stereo 4 voice generative chords", December 2025) was by another maker and is left out.
- No source covers live performance beyond a page that lists live streams with no content. The card's live questions come from Ilmari and UC3, not from this practitioner.

## What they make

- Ambient and experimental music, which the teacher calls cinematic sonic explorations [S1]. Long, slow pieces built from repeating sequences and a lot of reverb [S1].
- One release of piano pieces; the rest is modular [S1].
- Composes mainly inside the software modular, used as a complete system; sometimes adds an outside synth or an acoustic instrument [S1].
- Patches that play a whole piece on their own: one start press, several sections, an ending, and a different piece on each start [S V1].

## Techniques they return to

### Harmony and pitch

1. **One shared scale for every voice** [S V1, V2, V4, V5]. Random pitch from a sample and hold goes through one quantiser, with a narrow range set first so notes do not leap across octaves. Every later voice reuses the same quantiser, or a copy set to the same notes. The quantiser often arrives just after the first voice makes notes [S V1; O V1].
2. **A chord source drives several voices** [S V1, V6, V8]. A scale-aware chord generator shares its scale with the quantiser. From the one chord signal, voices take different jobs: the held chord, an arpeggio, a bass, single random notes.
3. **The bass is the chord's lowest note** [S V4, V6, V8]. The chord is split into single notes, or a module picks the lowest one, and it is moved down one or two octaves.
4. **Shift registers make related parts** [S V2, V4, V8]. A shift register samples a pitch sequence and passes each value down its outputs, one step later on each. Its outputs become chord notes, or extra voices a few steps behind the first. Triggering it from a divided clock makes the extra voices change more slowly [S V2].
5. **Chord changes with chance** [S V6]. Sample and holds with a probability setting change the chord's degree, type, inversion, and voicing only on some cycles.
6. **Change where it cannot be heard** [S V1]. A comparator watches the slow random signal that closes a filter. The chord changes only while the filter is dark, so the change is never heard as a jump.

### Time and form

7. **Self-modulating clocks** [S V1, V5, V6]. A looping envelope or a low-frequency oscillator triggers a sample and hold at the end of each cycle, and the sample and hold changes that same envelope's rise and fall, or that oscillator's rate. Each cycle is a little different. This feedback loop is the usual "heartbeat" of a patch, in place of a steady clock. The teacher names it as a variation of a known technique (the Krell technique) [S V5].
8. **Randomness at two time scales** [S V1]. Some sample and holds fire on every note (rate, pitch, envelope, timbre). Others fire only on the start press (root note, mode, length, step count, tempo), so each run of the piece differs.
9. **Sections from counting and fading** [S V1]. A counter counts a voice's clock; when it ends, its end-of-cycle trigger fades this voice out and the next voice in. A mixer joins two triggers where a logic module would also work. Counters reset themselves, so the patch is ready for the next start. Counts in the video are short for the demonstration; the teacher says to set them longer.
10. **Gates that rest a whole voice** [S V6]. A chance gate in latch mode decides, cycle by cycle, whether a voice plays or rests. Latch mode gives long rests and long phrases instead of short flickers.
11. **Rarer events by division and comparison** [S V4, V5]. A clock divider by 16 or 32 makes a voice enter and leave slowly. A comparator between two looping envelopes gives an irregular gate.
12. **Start on open** [S V6]. A trigger on patch load starts the looping envelope, so a shared patch plays as soon as it opens. One function generator does not save its running state, and the teacher warns that the downloaded patch needs a manual trigger [S V5].

### Control from sound

13. **The sound drives the control** [S V4]. An envelope follower turns a field recording's loudness into a slow control signal. It sets one voice's level and timbre through a wavefolder, and slows an oscillator's rate as the sound gets louder. A slope detector gives a gate while the sound rises and another while it falls; these trigger new notes and chord changes. The recording itself becomes a voice only at the end.
14. **Mix modulation sources to avoid repetition** [S V4, V5]. A control from one source repeats, so it is mixed with an oscillator and a slow random signal before it sets the pitch or the filter.
15. **Smooth random everywhere** [S V1, V2, V4, V5, V6]. Slow, smooth random signals (or a sample and hold with glide) move filters, wavetable position, pan, grain settings, and delay times. Two voices take the same signal with opposite amounts, so one opens as the other closes [S V2].

### Sound and space

16. **Reverb on everything** [S S1, V1, V2, V4, V5, V6]. The mixer with a send reverb is in place before the first module of every build. Almost every voice gets reverb as soon as it exists.
17. **Wet-only copies on their own channels** [S V1, V4, V5]. A copy of a voice goes to a delay or grain processor set fully wet, on its own mixer channel, so the dry and wet parts can be balanced and panned apart. Delays use long feedback so a voice fades slowly after it stops.
18. **Only the highs to the effects** [S V5]. A low-pass filter, then a high-pass filter, then delay and reverb: only the top of the sound gets the space. The teacher says they do this all the time.
19. **A filter inside the delay's feedback** [S V5]. A delay in mono mode with a low-pass filter in its feedback loop, used fully wet, gives a voice that fades in and out with the filter.
20. **Stereo movement** [S V4, V6]. Each note of a chord is spread across the stereo field, and modulation runs per voice of a polyphonic cable so each note moves on its own. Many voices have their pan moved by a slow signal.
21. **A drone as the floor** [S V2, V5, V10]. A bass drone from three oscillators an octave apart and slightly detuned [S V2], or a sub oscillator held always on under moving upper parts [S V5]. One ambient piece starts from a drone and textures, with voices added slowly [S V10].
22. **Noise as its own voice** [S V1, V5, V6]. Noise through filters, or a filter bank with its bands moved by chaotic random signals, placed across the stereo field. A little dark noise into an oscillator's frequency input adds a slow wobble [S V6].
23. **Recording a voice and playing it back changed** [S V1, V5]. A sampler records a voice and plays it reversed, an octave down, or at random speeds. Recording starts and stops at silence, behind a fade, so there is no click [S V1].
24. **Bursts as accents** [S V1, V5; O V3]. A burst generator gives a run of notes, with random count, rate, and pitch, over the slow parts.
25. **Fading out and letting it play** [S V1, V5, V6]. A build ends by fading voices out, then letting the patch play while the teacher listens.
26. **Fixed setups** [S S1]. The teacher likes fixed systems, including ones shaped by hardware limits, and maps chosen controls of a fixed chain to one control surface.

## How a patch grows over a session

- **A prepared start** [S V1, V2, V4, V5, V6]. Each build starts with only a mixer and send reverb (an output, in the beginner build) and a module that sets cable colours.
- **The heartbeat first, or the first voice first** [S V1, V5, V6]. The patch starts from a start button, or from a self-modulating clock, or from a chord source. The first voice plays within the first few minutes.
- **One voice at a time** [S V1, V2, V4, V5, V6; O V3, V9]. Each new voice is a musical role: chords, arpeggio, bass, random notes, texture, drone. It is heard, given reverb and modulation, and named on the mixer before the next one starts [S V4, V5].
- **Variation added after the voice works** [S V1, V2, V6]. A voice first plays plainly; then sample and holds, smooth random signals, and chance are added to it.
- **Harmony before ornament** [S V2, V6]. A random sequence, then harmony, then the drone [V2]; chords, then arpeggio, bass, random notes, noise [V6].
- **The patch is heard all the time** [S S1, V1]. Patching and listening are the same activity.

## How they teach

- **Teaching to learn** [S S1]. The teacher started making videos to learn the material, and says teaching is the best way to learn.
- **Less, so it can be digested** [S S1]. They cut from three to five videos a week, because viewers had no time to take everything in.
- **A glossary of building blocks** [S S2]. "New to Modular?" is 47 short videos, about three hours, described as a glossary in video form: envelopes, oscillators, quantisers, then ring modulation, FM, and shift registers. Reference to dip into, not a sequence. The generative videos point back to it whenever a building block comes up [S V1, V6, V8].
- **Basics, then practice** [S S1]. One course teaches synthesis basics; a second builds patches and shows several approaches to each.
- **A course outline**†. A search summary describes a 40-video course in four groups of ten, from a simple subtractive voice through sequencing and sound design to generative patching with looping functions, randomness, and probability. Not checked against the page.
- **Free modules, so everyone can follow** [S V1]. One build limits itself to modules every viewer has.
- **Colour means signal kind** [S V1, V2, V4, V5, V6]. Every build colours cables the same way: audio, modulation, pitch, and gates or clocks each have one colour, said aloud at the start.
- **See the signal before using it** [S V2, V4, V5]. A new control source goes to a scope first, so the learner sees its shape before it is patched.
- **Explain the surprise when it happens** [S V2, V6]. When a VCA opens only halfway, the teacher stops to explain bipolar and unipolar signals and switches the oscillator to unipolar. When an input is already wired inside a module, they explain normalled inputs on the spot [S V2, V5].
- **A question to the viewer** [S V1]. Before a harder step (changing chords only while the filter is closed), the teacher asks the viewer to pause and think how they would do it.
- **Homework** [S V2]. The beginner build ends with tasks for the viewer: make the drone more interesting, add a voice of their own, rebuild the patch with other modules, try other scale notes. This is what the learner is left to discover.
- **Levels by how much theory you need** [S V8]. Four ways to make chord progressions run from a randomised note grid that needs no theory, through choosing chord types, to entering each note, to a shift register fed by a plain sequence.
- **Share your results** [S V1, V4, V6]. Finished patches are published for download, and viewers are asked to share what they make.

## Tools

- A software modular environment, used since 2017, as the main instrument [S S1]. Chosen partly because it is free, so every learner has the same setup [S S1].
- A DAW for multitrack recording and mixing of hardware [S S1]. Hardware modules bought after using them in software [S S1]. Rack and hardware are now kept apart, because the hybrid setup became too much [S S1].
- Co-designed several third-party modules, including a granular sampler, an audio slicer, a delay and looper, and a control-mapping module for fixed setups [S S1].

## What this means for LoomDSP

These are pointers for the lens card, not findings. Findings come from the challenge patches.

- The practice rests on catalogue families we already have: quantise, chord, arpeggiator, shift register, counter, compare, chance, sample and hold, envelope follower, random, noise, filter bank, reverb, delay, mixer. The review is whether they combine quickly, not whether they exist.
- "A prepared start" asks for a starting patch with a mixer and send reverb. "Colour means signal kind" asks whether our cable colours already carry the signal kind.
- "Self-modulating clocks" and "randomness at two time scales" test feedback between modules (ADR-0002 runs loops one sample at a time) and how seeds behave per run. The [generative UX review](2026-11-generative-ux-review.md) found that every restart plays the same piece.
- "The sound drives the control" and the teacher's on-the-spot explanation of normalled inputs test our normals (ADR-0043) and how a module shows what an unpatched input does.
- "Start on open" and "fade out and let it play" test long-form behaviour: UC8 and UC12.
- "Homework", "see the signal first", and "explain the surprise" test our help pages, scopes, and example patches as teaching material.

## Sources

Read on 2026-12-12. Video pages are reposts on a blog that embeds the uploader's video and its description; the uploader was confirmed on each. Transcripts of six videos were supplied by Brylie and read as evidence only.

- [S1] Peter Kirn, "Featured Artist: Omri Cohen", VCV News. <https://vcvrack.com/news/Featured-Artist-Omri-Cohen>
- [S2] Omri Cohen, "New to Modular?". <https://omricohen-music.com/index.php/2019/09/05/new-to-modular/>
- [S3] Omri Cohen, author page and post list. <https://omricohen-music.com/index.php/author/omricohen/>
- [V1] "Let's build a self-playing generative ambient patch", 2023-02. <https://www.youtube.com/watch?v=P3WgQ4Ez-_o>, repost <https://www.matrixsynth.com/2023/02/lets-build-self-playing-generative.html>. Transcript read.
- [V2] "Beginner-friendly generative ambient patch from scratch", 2025-01. <https://www.youtube.com/watch?v=KrVtkC8usmI>, repost <https://www.matrixsynth.com/2025/01/beginner-friendly-generative-ambient.html>. Transcript read.
- [V3] "Generative ambient from scratch", 2024-07. <https://www.matrixsynth.com/2024/07/generative-ambient-from-scratch.html>
- [V4] "Let nature take control over your patch", 2024-02. <https://www.youtube.com/watch?v=JfQsdJPGEnM>, repost <https://www.matrixsynth.com/2024/02/let-nature-take-control-over-your-patch.html>. Transcript read.
- [V5] "Generative patch from scratch with the Befaco Rampage", 2021-08. <https://www.youtube.com/watch?v=tEb52xSZzwQ>, repost <https://www.matrixsynth.com/2021/08/generative-patch-from-scratch-with.html>. Transcript read.
- [V6] "Generative chord progressions made easy", 2022-03. <https://www.youtube.com/watch?v=SBNzXkMEnGM>, repost <https://www.matrixsynth.com/2022/03/generative-chord-progressions-made-easy.html>. Transcript read.
- [V7] "Generative ambient patch from scratch" with a polyphonic sequence, 2025-09. <https://www.matrixsynth.com/2025/09/generative-ambient-patch-from-scratch.html>
- [V8] "4 levels of chord progressions", 2021-10. <https://www.youtube.com/watch?v=jYe8rrIQloE>, repost <https://www.matrixsynth.com/2021/10/4-levels-of-chord-progressions.html>. Transcript read.
- [V9] "Generative patch from scratch" with an FM voice, 2021-11. <https://www.matrixsynth.com/2021/11/generative-patch-from-scratch-with.html>
- [V10] "Ambient with VCV Rack", 2024-03. <https://www.matrixsynth.com/2024/03/ambient-with-vcv-rack.html>
- † Course outline from a search summary of <https://omricohen.gumroad.com/l/practicalmodular>; the page itself returned only its title.
