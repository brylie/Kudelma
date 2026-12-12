# Sampling Specification

The modules that turn recorded audio into instruments: a slice map, a zone map, a grain engine, a time stretch, a file streamer, a recorder, and a sampler built from them.

- **Kind:** living specification.
- **Status:** Draft. **Proposed (draft for Brylie),** 2026-12-12. Nothing here is Agreed, and nothing is built. Each section is a module, and each waits on the questions in [Open points](#open-points). The modules that hold audio stay test modules until each audio file states its rights (A4b), as the [Buffer Reader](buffer-reader.md) rule 18 says.
- **Decisions behind it:** [ADR-0069](../adr/0069-a-buffer-reader-owns-its-audio.md), [ADR-0081](../adr/0081-a-module-does-its-job-once.md) (one job per module; one state read out on many ports is allowed), [ADR-0042](../adr/0042-unpatched-phase-inputs-are-wired-for-the-player.md) (own phase), [ADR-0043](../adr/0043-unpatched-means-normalled.md) (normals), [ADR-0035](../adr/0035-pure-dsp-algorithms-in-loom-dsp.md) (algorithms in `loom-dsp`), [ADR-0064](../adr/0064-audio-in-a-patch-has-hard-limits.md) (hard limits). Sharing a Buffer is in [recording](recording.md).
- **Use case and requirements:** FR-LIB-15 (a sampler), FR-SHARE-03 (record the output). Catalogue entries MT-SAMPLE-04 to MT-SAMPLE-10.
- **Background:** [Playing recorded audio](../learn/playing-recorded-audio.md), [Audio in a patch](../learn/audio-in-patches.md), [Real-time safety](../learn/real-time-safety.md). A granular synthesis explainer and a phase vocoder explainer are to be written with their modules.
- **Prior art:** samplers split a recording into slices played by key or by step, and map recordings to key and velocity ranges. Granular synthesis plays many short windowed grains of a recording (Roads). A phase vocoder changes length and pitch apart (Laroche and Dolson). We take these ideas from the literature, not any product's design, names, or panel.
- **Issues:** [#1001](https://github.com/brylie/LoomDSP/issues/1001) (Slice Map, Recorder), [#1007](https://github.com/brylie/LoomDSP/issues/1007) (Zone Map, Grain Engine, Time Stretch, File Streamer, Sampler).
- **Code:** none yet.

## Goal

> I load a drum break into a Buffer and mark its hits. A Slice Map turns a step sequencer's numbers into slices, and the Buffer Reader plays one hit per step, rearranged. On another track a Grain Engine reads the pad I recorded a minute ago, slowly, in a cloud of short grains. At the end I press Record and keep the set as a file.

## Slice Map

`loom.sample.slices` ("Slice Map"). A phase manipulator: it turns a phase over the whole recording into a phase over one slice, so a reader with that phase cable plays only that slice.

| | Name | Signal | With no cable | What it does |
|---|---|---|---|---|
| Input | `phase` | phase | own phase | The place within the slice, 0 to 1. |
| Input | `slice` | number | 0 | Which slice, counted from 0, rounded down, wrapped into the slices there are. |
| Output | `phase` | phase | | The place in the whole recording: $\varphi' = (s_k + \varphi\,(s_{k+1} - s_k)) / N$. |

| Knob | Range | Default | What it does |
|---|---|---|---|
| `count` | 1 to 64 | 8 | Equal slices, used when no Buffer is named or the Buffer has no slice points. |

- **The slice points** come from the named Buffer's `slices` (frame numbers, up to 64, saved in the patch: `Buffer::slices` already holds them). With slice points $s_1 < \dots < s_m$, the slices are $[0, s_1), [s_1, s_2), \dots, [s_m, N)$. With none, `count` equal slices.
- **A new slice takes effect at the next wrap of `phase`.** *Why:* a slice change in the middle of a hit cuts it; the reader's own fades handle a restart ([buffer reader](buffer-reader.md) rule 12).
- It holds no audio, so it can ship before A4b. With no Buffer named it is a plain phase divider.

## Zone Map

`loom.sample.zones` ("Zone Map"). Picks which recording plays from pitch and velocity.

| | Name | Signal | Channels | What it does |
|---|---|---|---|---|
| Input | `pitch` | pitch | `Voices` | The note. |
| Input | `velocity` | number | `Voices` | 0 to 1. |
| Input | `gate` | gate | `Voices` | The note is held while high. |
| Output | `gate1` to `gateN` | gate | `Voices` | High for the zone the note falls in, for as long as the note's gate (from `gate` in) is high. |
| Output | `shift` | pitch | `Voices` | The note relative to its zone's root, for the reader's `pitch`. |

- A `zones` data slot holds up to 16 zones: low and high note, low and high velocity, root. Where zones overlap, the first in the list wins. *Why one winner:* a layered sound is two Zone Maps.
- One state read out on many ports ([ADR-0081](../adr/0081-a-module-does-its-job-once.md)): the zone table is shared by every output.
- How many gate outputs, and whether zones are a new data kind or a pattern, is [Open points](#open-points) 11.

## Grain Engine

`loom.sample.grains` ("Grain Engine"). Plays many short, overlapping, windowed reads of one recording (Roads 2001, chapter 3).

| | Name | Signal | With no cable | What it does |
|---|---|---|---|---|
| Input | `position` | number | the knob | Where grains start, 0 to 1 of the recording. |
| Input | `pitch` | pitch | 0 | The speed of every grain, at 0.1 per octave. |
| Input | `trigger` | trigger | 0 | Starts one grain, besides those `density` starts. |
| Output | `out` | audio | | The sum of the grains, stereo. |

| Knob | Range | Default | What it does |
|---|---|---|---|
| `position` | 0 to 1 | 0 | Where grains start. |
| `size` | 1 to 500 ms | 80 ms | The length of each grain. |
| `density` | 0 to 200 per second | 20 | Grains started each second. 0: only `trigger` starts them. |
| `jitter` | 0 to 1 | 0 | Moves each grain's start at random around `position`, by up to a tenth of the recording at 1. |
| `random` | 0 to 1 | 0 | 0: grains start evenly (synchronous). 1: at random times with the same mean (a Poisson process). |
| `spread` | 0 to 1 | 0.5 | How far each grain is panned from the centre, at random. |
| `tune` | -48 to 48 semitones | 0 | As on an oscillator. |
| `level` | Off, then -60 to +6 dB | 0 dB | The output level. |

1. **A grain** reads the recording from its start place, at the speed $2^{10v}$, for `size` ms of output, weighted by a Hann window $\tfrac{1}{2}(1 - \cos 2\pi t)$. It reads between samples by the reader's 4-point cubic ([buffer reader](buffer-reader.md) rule 8), and outside the recording it reads 0. *Why Hann:* smooth at both ends, so a grain never clicks, and overlapping grains at even spacing of half a grain sum to a steady level.
2. **A fixed pool of 64 grains,** made when the module is made. A grain asked for when the pool is full is dropped and counted in [telemetry](telemetry.md). *Why:* no allocation on the audio thread, and 200 grains a second of 80 ms is 16 at once.
3. **Random choices come from the module's own seeded streams** (start time, jitter, pan), so the same patch gives the same output (AGENTS.md hard rule 3).
4. **The output is scaled by** $1 / \sqrt{\max(1,\ \mathtt{density} \cdot \mathtt{size})}$, the expected number of overlapping grains. *Why:* uncorrelated grains add as power, so a thicker cloud keeps about the same loudness.
5. **It reads its own `audio` slot, or a named Buffer** ([recording](recording.md)). Reading a Buffer that is being recorded gives live granulation: the writer and the engine run one sample at a time together (recording rule 7). `position` then counts back from the write place.

## Time Stretch

`loom.sample.stretch` ("Time Stretch"). Plays a recording at one speed and another pitch: a reader whose length and pitch are apart.

- **A phase vocoder with identity phase locking** (Laroche and Dolson 1999): short-time Fourier transform with a Hann window of 2,048 samples at 48 kHz (scaled with the rate), four frames per window; each peak's phase advances by its own frequency, and the bins around it keep their phase relation to it. It uses `loom-dsp`'s FFT.
- Inputs `phase` (own phase with no cable, as the reader), `pitch`; knobs `speed` (0.25 to 4), `tune`, `octave`, `level`.
- **Latency is one window,** reported to the compiler as a module latency. *Why:* a window must be full before it is heard.
- Transients smear by up to one window. The explainer says why, and why a smaller window trades it for a rougher tone. A choice of window is the Quality trait, later.

## File Streamer

`loom.sample.stream` ("File Streamer"). Plays a long audio file from disk, in step with the transport. It is the way to play audio too large for a patch.

- **The engine side is a bounded ring** in `loom-core`, with no thread and no file (AGENTS.md hard rule 6). The host's reader thread (`loom-host-desktop`) decodes the file into it ahead of the play place.
- **The play place is the transport's position,** read per frame ([clock](clock.md#position)). A jump, or a ring that runs dry, plays silence for the gap and counts it in telemetry. The audio thread never waits.
- **`loom render`** fills the ring before each block from the same file, so a render is the same every time.
- **Which files:** a streamed file sits in the patch's `.audio` folder or the library, named as [module data names](module-data.md#names) are, so a patch never reaches other files. A name that tries to leave the `.audio` folder or the library is refused when the patch is read, and again before each read, as `loom-patch`'s `data/name.rs` checks a name today. It does not count toward the patch's files limit, as that is its purpose; [the look](module-data.md#the-look) still lists it before a patch opens, and it states its rights as every audio file does (A4b).

## Recorder

`loom.io.recorder` ("Recorder"). Writes its input to a file while it passes through.

- **The engine side copies its input into a bounded ring** in `loom-core`. A full ring drops frames and counts them; the audio thread never waits ([telemetry](telemetry.md)).
- **The host's writer thread** encodes FLAC with `loom-codecs` and writes it to the player's recordings folder, under a new name each take.
- Input `in` (stereo), `record` (gate). It passes `in` to `out` unchanged.
- **It and the app's Record ([#503](https://github.com/brylie/LoomDSP/issues/503)) share one writer.** The module records a point in the patch; the app records the output. *Why:* one job done once ([ADR-0081](../adr/0081-a-module-does-its-job-once.md)).
- `loom render` writes nothing unless it is asked to.

## Sampler

`Sampler` is a built-in sub-patch ([ADR-0081](../adr/0081-a-module-does-its-job-once.md) rule 6): a Zone Map, a Buffer Reader for each zone, a filter, and an envelope, in an instrument's slots. The player opens it to change the count of zones. It ships after the abstractions of [#54](https://github.com/brylie/LoomDSP/issues/54) settle how a built-in sub-patch ships.

## Acceptance criteria

- [ ] Slice Map: a reader driven through it plays exactly slice *k* of a recording with slice points, at block sizes 1, 77, and 512; a slice change waits for the next wrap.
- [ ] Zone Map: notes and velocities at each zone edge open the right gate; `shift` is 0 at a zone's root.
- [ ] Grain Engine: same output at block sizes 1, 77, and 512, with the same seed; never allocates; a full pool drops and counts; a steady cloud of even grains at half-grain spacing has a level within 0.5 dB of one grain's.
- [ ] Time Stretch: a 440 Hz tone stretched to twice its length stays at 440 Hz within 1 cent; latency is reported.
- [ ] File Streamer: a render plays the file sample for sample at its own rate; a dry ring is silence and is counted; no allocation and no waiting in `process`.
- [ ] Recorder: a recorded take decodes to the input, bit for bit at 24 bits; a full ring drops and counts.
- [ ] Each module has a help page, a module sheet, and its catalogue status.

## Out of scope

- Finding slice points by onset detection. Slice points come from the file or the player.
- Grain clouds over several recordings at once.
- Writing a stretched recording back to a file.
- Streaming from the network.

## Open points

Numbered as in the batch plan's questions for Brylie.

1. Milestone: the modules that hold audio are test modules until A4b. *Leaning:* Slice Map and Recorder in M3; Grain Engine, Zone Map, Time Stretch, File Streamer, and Sampler move to M4 with A4b and the Buffer Reader's own remaining steps.
11. Zone Map's data: a new `zones` kind, or a pattern. *Leaning:* a small new kind of at most 16 zones, with a fixed set of 16 gate outputs that hide past the zones there are.
12. Time Stretch as a reader of a buffer (as here) or an effect on a cable. *Leaning:* a reader.
13. The Recorder and #503 share one writer. *Leaning:* yes.
14. The File Streamer's files stay inside the patch's folder or the library. *Leaning:* yes.
