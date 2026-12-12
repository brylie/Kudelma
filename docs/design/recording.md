# Recording Specification

How a module records audio into memory while the patch plays, how a take is saved with the patch, and how a Buffer Writer and the modules that read its audio share one Buffer.

- **Kind:** living specification.
- **Status:** Draft. **Proposed (draft for Brylie),** 2026-12-12. Nothing here is Agreed, and nothing is built. The questions in [Open points](#open-points) come first. One line of [module data](module-data.md#reaching-the-audio-thread) is Agreed already (rule 3: storage allocated on the control thread at the slot's maximum, written on the audio thread, its count published), and this spec builds on it.
- **Decisions behind it:** [ADR-0032](../adr/0032-module-data-in-typed-slots.md) (module data in typed slots), [ADR-0060](../adr/0060-loaded-audio-keeps-its-original.md) (loaded audio keeps its original), [ADR-0064](../adr/0064-audio-in-a-patch-has-hard-limits.md) (hard limits), [ADR-0069](../adr/0069-a-buffer-reader-owns-its-audio.md) (a reader owns its audio; a Buffer that readers name comes with recording), [ADR-0081](../adr/0081-a-module-does-its-job-once.md) (one job per module), [ADR-0002](../adr/0002-graph-execution-and-feedback.md) (loops run one sample at a time). A new ADR, "Recorded audio lives in a Buffer that writers and readers name", is drafted in the batch plan and waits for [Open points](#open-points) 3.
- **Use case and requirements:** FR-LIB-19 (module data), FR-LIB-20 (loopers record), FR-FILE-11 (sizes), OQ-15 (looper recording). Catalogue entries MT-SAMPLE-01 (Buffer) and MT-SAMPLE-03 (Buffer Writer).
- **Background:** [Real-time safety](../learn/real-time-safety.md), [Audio in a patch](../learn/audio-in-patches.md), [Playing recorded audio](../learn/playing-recorded-audio.md).
- **Prior art:** a tape loop and a hardware looper record over what they play, with an amount of the old sound kept on each pass. Audio workstations record into memory and write the take to disk afterwards. We take these conventions, not any product's design, names, or panel.
- **Issues:** [#311](https://github.com/brylie/LoomDSP/issues/311) (Buffer Writer). The Audio Cycle that records its own loop is [#53](https://github.com/brylie/LoomDSP/issues/53). Rights of each audio file are A4b.
- **Code:** none yet.

## Goal

> During a set I hold a footswitch and play a phrase into a Buffer Writer. When I let go, the phrase loops in time with the bar phase. I hold it again and play over it: the old take stays, a little quieter each pass. A Grain Engine beside it reads the same Buffer, so the phrase I just played turns into a cloud. I save. Next week the loop is there.

## Behaviour

### Three parts

| Part | What it is |
|---|---|
| **Recordable storage** | A buffer slot that a module writes on the audio thread. Its memory is made before recording starts, at the slot's maximum. Any module can declare one. The Audio Cycle ([#53](https://github.com/brylie/LoomDSP/issues/53)) records its own loop into its own slot this way. |
| **Buffer** (`loom.sample.buffer`) | Holds audio, loaded from a file or recorded. It has no ports. Its tile shows the waveform and its name. Writers and readers name it. |
| **Buffer Writer** (`loom.sample.writer`) | Records a signal into the Buffer it names, at a place given by a phase, with overdub and clear. |

A Buffer Reader keeps its own `audio` slot ([ADR-0069](../adr/0069-a-buffer-reader-owns-its-audio.md)), and gains a choice: **Own audio** or **a Buffer** by name. A Grain Engine and a Slice Map choose the same way ([sampling](sampling.md)).

### The Buffer

| Data slot | Label | Kind | What it holds |
|---|---|---|---|
| `audio` | Audio | buffer, 1 or 2 channels, up to 60 s, recordable, widens ([ADR-0070](../adr/0070-a-module-can-widen-by-its-audio.md)), Keep with patch | The audio. Empty by default. |
| `name` | Name | text, at most 32 characters | What writers and readers name. `buffer` for a new one, made unique in its patch level: `buffer 2`. |

- The inspector has **Load audio file**, **Clear audio**, **Keep with patch**, and the amount line, as the Buffer Reader has ([buffer reader](buffer-reader.md#in-the-inspector)).
- Its tile lists the modules that name it, and focusing one draws a dashed line to each, as a Send and its Receives do.
- A Buffer with a writer counts its whole maximum against memory from the moment it is added (rule 9).

### The Buffer Writer

| | Name | Signal | Channels | With no cable | What it does |
|---|---|---|---|---|---|
| Input | `in` | audio | `PerChannel` | 0 | What is recorded. |
| Input | `phase` | phase | `Downmix` | own phase | Where to write, from 0 at the Buffer's start to 1 at its end. |
| Input | `record` | gate | `Downmix` | 0 | Records while high. A rising edge restarts the own phase from 0. |
| Input | `clear` | trigger | `Downmix` | 0 | Clears the Buffer (rule 8). |

| Knob | Range | Default | Shown as | What it does |
|---|---|---|---|---|
| `feedback` | 0 to 1 | 1 | `100%` | How much of the old audio stays where the writer passes while recording. 1 keeps all of it (overdub), 0 replaces it. |
| `level` | Off, then -60 to +6 dB | 0 dB | `0 dB` | The level of `in` as it is written. |

| Setting | What it holds |
|---|---|
| Buffer | The name of the Buffer it writes, from a select list of the Buffers in its patch level. |

Its description: "Records a signal into a Buffer while its record gate is high, over what is there or in its place."

## Rules

### Storage

1. **A recordable slot gets its storage on the control thread,** at the slot's maximum: its longest length at the engine's rate, times its channels. The control thread writes every page of it once before the engine gets it. *Why:* the system hands out memory on first use, and a first write must not stall the audio thread. A loaded-only slot keeps reserving nothing (ADR-0060).
2. **The storage is atomic samples.** Each sample is an `AtomicU32` that holds the bits of an `f32`. A count of frames written and a revision number sit beside them. The audio thread stores samples with relaxed ordering, then the count and the revision with release ordering. The control thread loads the count and revision with acquire ordering, then the samples. *Why:* no lock, no `unsafe`, and it builds for WebAssembly (AGENTS.md hard rule 6). A copy made while the writer overdubs may mix old and new samples, but every sample in it is whole, and a moved revision says the copy is out of date.
3. **Samples are cleaned as they are written,** as a load cleans them: what is not finite becomes 0, the rest is limited to ±1000, and denormals become 0. *Why:* what is saved is what was played, and one bad sample must not stay in a loop.
4. **The module reaches its storage with `PortIo::take`,** lent for one call. Before the storage arrives it is `None`, and nothing is recorded. *Why:* a module never waits for memory.
5. **A module with a recordable slot always runs,** also with nothing connected. *Why:* a writer with no output cable must still record. FR-GRAPH-09 and [live patching](live-patching.md) rule 8 list it.
6. **Storage changes at a block's edge** and the old storage goes back to the control thread to be freed, as for any data ([module data](module-data.md#reaching-the-audio-thread)).

### Sharing one Buffer

7. **Writers and readers of one Buffer run one sample at a time, together.** A writer and every module that names its Buffer form one group. The compiler orders the writer first, and runs the group frame by frame, as it runs a loop ([ADR-0002](../adr/0002-graph-execution-and-feedback.md)). So a reader at frame *i* sees the writes of frames up to *i*, at every block size. A reader whose output reaches its own writer closes a loop, broken by the usual one-sample delay. A Buffer with no writer never changes while the patch plays, and its readers run block by block. *Why:* outside a loop each module runs a whole block before the next. Then a reader near the write place would hear new audio at a block of 512 and old audio at a block of 1, which breaks AGENTS.md hard rule 2.
   - **The link follows the Send and Receive rules** of the routing batch (its plan: `routing-control-send-receive-options.md`, option 2, not merged yet): a `name` text slot, a link resolved when the patch flattens, names unique in a patch level, a rename that carries to every user in one undo step, and a pasted copy renamed. Whatever that work settles, the Buffer link follows; it adds no second set of rules. The one difference: a Buffer link is an ordering edge for the group of rule 7, not a cable.
   - **The cost is not measured yet.** The worst case named for the measure is one writer and eight Grain Engines reading its Buffer, all run one sample at a time. The ADR is accepted only once that is measured.
   - **One writer for each Buffer.** A second writer that names it is refused, and its tile says `"loop 1" has a writer already`. *Why:* two writers in one group need an order the player cannot see.
   - **A link never crosses a sub-patch boundary.** *Why:* the same rule as a Send and a Receive.
   - **A deleted Buffer** leaves its users silent, and each says `No buffer named "loop 1"`. Undo brings it back. A pasted Buffer gets a unique name; a pasted user keeps the name it had.

### Writing

8. **Clear** fades the Buffer's readers to silence over 5 ms, then sets the storage to 0 and the count to 0, a bounded number of frames per block so a long Buffer takes a few blocks. Clear from the inspector is one undo step; the `clear` input is not, as recording is not. *Why:* a clear in the middle of a loop must not click, and must not do unbounded work in one block.
9. **The write** at frame *n* is $b[p] \leftarrow \mathtt{feedback} \cdot b[p] + g_n \cdot \mathtt{level} \cdot x_n$, where $p$ is the place given by the phase, rounded to a whole frame, and $g_n$ is the punch gain. While `record` is low the writer writes nothing.
10. **Punch in and out fade over 5 ms.** When `record` rises, $g$ rises from 0 to 1 over 5 ms, with the weight $\tfrac{1}{2}(1 - \cos \pi t)$; when it falls, $g$ falls the same way, and the writer goes on writing for those 5 ms. `feedback` follows $g$ too: $\mathtt{feedback}_\text{eff} = 1 - g\,(1 - \mathtt{feedback})$, so the old audio is kept whole outside the punch. *Why:* a gate edge must not write a step into the loop.
11. **The loop seam is not faded while writing.** *Why:* the reader's own seam fade ([buffer reader](buffer-reader.md) rule 9) plays the join; a fade written into the audio would stay there for ever.

### Saving and limits

12. **Recording is not an undo step,** and **recording marks the patch as unsaved** from the first sample. *Why:* recording is a performance action ([module data](module-data.md#undo)), and closing must not lose a take without a word.
13. **A save copies the written frames off the UI thread,** then encodes FLAC as a load does ([module data](module-data.md#saving)). When the revision moved during the copy, the patch stays unsaved. Autosave writes a growing take at most once a minute, and once when recording stops.
14. **Memory counts the maximum from the start.** A recordable slot counts its whole storage against [memory](module-data.md#limits) from the moment it is added, so recording never grows past a limit. With no room, the module is added without storage, says `No room to record`, and gets storage once there is room.
15. **Patch files count what is written.** When `record` rises, the longest take is worked out from the room left in the patch's files, at 3 bytes a sample ([one count](module-data.md#one-count)). At that length recording stops and keeps what it has, with no question, as OQ-15 says. The status bar says `Recording stopped: the patch has room for 10 MB of audio`. *Why:* a performer cannot answer a question mid-set, and the app never makes a patch past a limit.
16. **Stack copies record apart.** Each stack copy has its own storage and records its own input. Only the first copy's take is saved, drawn, and copied. *Why:* one shared take would make the sound depend on the block size.

## Acceptance criteria

- [ ] Recording, overdub, and clear never allocate on the audio thread (`tests/no_alloc.rs`), also when storage is swapped during a take.
- [ ] Audio written by a Buffer Writer and read back by a Buffer Reader that names the same Buffer is bit-identical at block sizes 1, 77, and 512, also with the reader near the write place.
- [ ] Two threads, one writing and one copying: the copy holds only whole samples and never a count past what is written (stress test).
- [ ] A take is saved with the patch and reloads unchanged; recording is not an undo step; a save during a take leaves the patch unsaved.
- [ ] Punch in and out write no step: the written audio's step across a punch is bounded as the reader's seam check bounds a fade.
- [ ] A second writer on one Buffer is refused with its words; a deleted Buffer silences its users with their words, and undo brings it back.
- [ ] At the patch's files limit, recording stops and keeps what it has, with the status line.

## Out of scope

- Undo of a take. A module that wants it offers it as its own control.
- Recording notes and MIDI (the Note Cycle, [#52](https://github.com/brylie/LoomDSP/issues/52)).
- Writing a take to a file while it records: that is the Recorder ([sampling](sampling.md#recorder)).
- Editing audio: cut, fade, normalise.

## Open points

These are the batch plan's questions for Brylie. Each has the driver's recommendation.

1. Milestone and rights: these modules hold audio, so they stay test modules until A4b. *Leaning:* storage and takes in M3, as the Audio Cycle needs them.
2. The rights of a take when A4b comes. *Leaning:* the patch's author and licence, title `<module> take`, editable.
3. The shared Buffer (rule 7). *Leaning:* a Buffer module and a named link, run one sample at a time while it has a writer.
4. Recording marks the patch unsaved (rule 12). *Leaning:* yes.
5. Stack copies record apart (rule 16). *Leaning:* yes.
6. Lengths and the 10 MB files limit (rules 14 and 15). A 60 s stereo take at 48 kHz is about 17 MB before FLAC. *Leaning:* 60 s per slot, memory counted at the maximum, files counted as written.
7. The writer's place with no phase cable. *Leaning:* its own phase over the Buffer's length, restarted by `record`.
8. Overdub as `feedback`, 0 to 1, default 1. *Leaning:* yes.
9. No fade at the seam, 5 ms at punch in and out (rules 10 and 11). *Leaning:* yes.
10. Clear fades over 5 ms (rule 8). *Leaning:* yes.
