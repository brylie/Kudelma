# The note editor with 1,024 notes

What a frame of the [note editor](../design/note-editor.md) costs with the longest phrase, while it plays, scrolls and zooms ([#1469](https://github.com/brylie/Kudelma/issues/1469)).

**The app keeps its frame rate.** With 1,024 notes it draws 111 to 114 frames a second, against 116 to 118 with 8 notes. A frame takes at most 1.1 ms more processor time, of the 8.3 ms that a 120 Hz screen gives.

## Method

- **Machine:** an Apple M1 Pro with macOS 27.0.1, and the release build of commit `6a130c0ae`. Other builds ran on it at the same time (load average 32 to 44), so the frame rates are lower than on a quiet machine.
- **Patch:** a Note Cycle of 16 bars that plays the built-in Synth voice. The full phrase is a chord of four notes at every sixteenth. The short one has 8 notes in all.
- **Run:** `--fake-audio --measure --bench-seconds 8`, which draws every frame, with a control script that opens the dock. Each number is the median of three runs.
- **Views:** *Still* is the view that the dock opens with, with half of the loop. *Whole* is zoomed out as far as it goes, with every note in view in time. *Moving* sends a wheel step with each command, through time and then in and out, over the notes.
- **Processor time in a frame** is `cpu` over `fps`. It is of the whole process, so the audio engine is in it too, and the full phrase gives that more notes to play.

## Results

| View | Notes | Frames a second | Processor time in a frame |
| --- | ---: | ---: | ---: |
| Still | 8 | 116.8 | 2.8 ms |
| Still | 1,024 | 113.8 | 3.2 ms |
| Whole | 8 | 117.5 | 2.7 ms |
| Whole | 1,024 | 111.0 | 3.4 ms |
| Moving | 8 | 115.7 | 2.8 ms |
| Moving | 1,024 | 113.1 | 3.9 ms |

The longest gap between two frames was 24 to 32 ms with 1,024 notes, and 22 to 82 ms with 8, so it comes from the load of the machine and not from the notes.

With `--measure-tree`, which builds the accessibility tree as for a screen reader:

| View | Notes | Frames a second | Processor time in a frame |
| --- | ---: | ---: | ---: |
| Still | 8 | 113.9 | 2.8 ms |
| Still | 1,024 | 109.2 | 3.8 ms |
| Whole | 8 | 112.9 | 3.1 ms |
| Whole | 1,024 | 104.6 | 4.0 ms |
| Moving | 8 | 109.0 | 3.3 ms |
| Moving | 1,024 | 112.0 | 4.8 ms |

Each note is an item of the list that a screen reader reads, and a scroll moves all of them, so the moving view costs the most here.

The tests in `crates/kudelma-app/src/dock/notes/tests/many.rs` check that the picture stays right in the same case. They measure no time.
