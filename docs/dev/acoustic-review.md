# Compare acoustic instruments offline

These are developer listening tests. They exercise the existing engine and
lab from outside the application. No settings go back into the instruments.
The original [listening review](../research/2026-12-19-acoustic-instrument-listening-review.md)
describes one historical revision. Measure each new build on its own.

[Explore the sound map](#explore-the-sound-map) to hear every tested setting.

## What to check

- A dry tour plays the same gestures across voices. Keep the controller,
  turn and ringing checks separate from the music. Compare a previous
  tour at identical gain and verify its unscaled renders before reuse.
- Compare local recordings with a model by ear and by time and frequency.
  The original timing and levels remain available. A gain change for
  listening never changes the numbers. Weak or short sounds can leave
  pitch-dependent measurements unavailable.
- A bounded search tests one setting across pitches. Choose on development
  notes before scoring reserved notes. Keep the best per-note result
  separate. Do not copy fitted values into a release.
- A disposable E5 probe compares one drive through several body settings.
  Require the same drive and an exact stock match. Keep direct drive away
  from playback until protected against DC.

Keep all inputs and outputs on the developer's machine. Start with a new
private folder outside version control for each command. A report contains
audio even when it looks like an ordinary HTML file. Never publish or
commit it. Review [recording permissions](../research/2026-12-19-acoustic-reference-plan.md#choosing-a-source)
first. No recording is downloaded by these commands.

## Start with two sounds

Run from the root of the checkout. The scripts need NumPy and SciPy, which
are for local analysis only. `mise run acoustic-review` gets them for you:
the scripts are a small Python project
([pyproject.toml](../../scripts/acoustic_review/pyproject.toml)), and
[uv](https://docs.astral.sh/uv/) makes its environment from the lock file
beside it. The first run downloads uv and the two packages, and the
environment stays in `scripts/acoustic_review/.venv`, which Git ignores.
The second line gives the command a short name for the rest of this guide.

```sh
scratch=$(mktemp -d)
acoustic_review() {
    mise run acoustic-review -- "$@"
}
acoustic_review demo -o "$scratch/demo"
acoustic_review compare "$scratch/demo/E5-Steady.wav" "$scratch/demo/E5-Moving.wav" --hz 659.255 -o "$scratch/pair"
```

Open the printed `listen.html` in a browser. Start quietly. Play the versions
in order, or choose any two and shuffle A/B. Write down what changed before
you reveal the labels. Compare E5 with G5 in the demo. Check whether the
overtones move even when the pitch stays the same. The shuffle hides the
labels and plots. Duration and the sound itself may still give clues.

Both commands work offline once that first run has fetched the packages.
Neither needs Rust. Without mise, any Python 3.13 or later that has NumPy
and SciPy runs the same scripts. Give the short name this meaning instead:

```sh
acoustic_review() {
    python3 -B -m scripts.acoustic_review "$@"
}
```

For your own files replace the two paths and give the expected pitch
in Hz for an exposed pitched note. Omit `--hz` for percussion or mixtures.
Use two to six mono or stereo WAVs per case (8 to 192 kHz, 10 ms to 60 s,
at most 128 MiB each). For several cases save a JSON list beside the WAVs
and use `acoustic_review compare --set "$scratch/demo/set.json" -o "$scratch/set"`.
The example uses files from the demo.

```json
[
  {"title":"First stroke","hz":659.255,"tracks":{"A":"E5-Steady.wav","B":"E5-Moving.wav"}},
  {"title":"Next pitch","hz":783.991,"tracks":{"A":"G5-Steady.wav","B":"G5-Moving.wav"}}
]
```

## Play a build

Follow [Build and test](../../CONTRIBUTING.md#build-and-test) first.
Use the project's native Cargo and rustc toolchain. These commands build
the required release package with the lockfile. Allow room for the build
and several hundred MB per tour. Run one build at a time.

```sh
acoustic_review tour -o "$scratch/before"
acoustic_review drive -o "$scratch/stroke"
```

Run the next command in the root of another revision containing the tools,
in the same shell. Keep the earlier directory intact.

```sh
acoustic_review tour --against "$scratch/before" -o "$scratch/after"
```

The [tour](../../scripts/acoustic_review/tour.py) renders the 37 choices in
the review and the current library patches that name acoustic modules.
Choose **Dry** or **Library** to hear Current and Previous at linked gain.
Each matching prior WAV is checked against its hash in `tour.json`.
Compare the recorded patch and events if the inputs changed. A change to
library music may obscure a model improvement. Other sets are fresh
diagnostics of the current build. On a revision without these tools, use
`compare` with separately rendered WAVs.

| Set | What to listen for | Where to check |
|---|---|---|
| First listen | Six defaults, six sections and six short pairs. Jump to Viola at 19.2 s, default then trial. Try Endless on Six bowed strings and a quieter güiro on Shaken groove. | Reels use per-voice peaks or per-version phrase RMS. Pair trials can change several controls. The two library edits run on temporary copies. Check for skipped edits in the header. |
| Dry and Second stroke | Soft, loud, repeated, up a fifth, back home. The second gate runs from 700 to 890 ms. Compare with Endless. | `second_minimum` is the quietest complete 10 ms in 760 to 890 ms. Check `turn_frames` separately. A dip can begin before a turn. |
| Performance | A long viola bow, CC1 against a flat stroke, or two overlapping keys in Legato and Retrigger modes | Loop each turn. Inspect the 200 ms around it for the minimum and largest adjacent sample step. CC1 moves speed, weight and position together. |
| Ringing | Repeat the same bar, then test jumps of 7 and 12 semitones with Let ring On. | Compare one voice with the sum of two independent strikes. Compare the first alone against the pair minus the second alone at 720 to 920 ms. Retrigger state can change the second attack too. |
| Library | Start with a whole phrase of Pocket orchestra. Listen again after the dry choices. | Separate enjoyment of the arrangement from instrument identity. Check the mix in stereo. |

The [graph driver](../../scripts/acoustic_review/engine.rs) plays timed MIDI
at 48 kHz in blocks of up to 256 frames and records the left output.
Four event fields are time in ms, key, velocity and length in ms. Three
fields are time in ms, controller and value. Drums and shakers omit pitch.
Dry tests use normal output safety except for turn telemetry and the bar
subtraction tests. Safety Off still has the engine's final clip. The
library uses the CLI's stereo render. Inspect the unscaled `audio/` files
and `tour.json` for the event history. Browser cue boundaries are approximate.

## Inspect one bow stroke

`drive` builds a disposable copy of our DSP with a tap before the body
filters. The signal is the bridge value multiplied by the model's level.
It is an internal signal with possible DC. Body 0% still has a cut filter.
The [probe](../../scripts/acoustic_review/drive.py) stops if its source
anchor changes, the stock render differs from the lab or the three body
settings get different drives. Review the tap and assumptions if it stops.

Compare drive, 0%, stock 80% and 100%. Only the audition and its plots use
a second-order 65 Hz high-pass on all four. The raw drive stays in memory.
`drive.csv` gives unfiltered level after mean removal, mean, the 3.6 to
12 kHz share of 80 Hz to 12 kHz and H2, H3 and H6 relative to H1. Peaks use
±25 Hz around nominal multiples. Check weak tails by ear. Attack and body
use 0 to 80 and 180 to 550 ms from frame 5040, 5 ms after key-down.
Compare the stock stroke separately with an [800 ms lean](../../scripts/acoustic_review/stroke.rs)
on speed, weight and place. Neither the tap nor this gesture needs recordings.

## Test one setting across pitches

This optional study needs the nine original AIFF files listed in the
[Iowa manifest](../../scripts/acoustic_review/iowa.json). Check the
[collection terms](https://theremin.music.uiowa.edu/mis.html), credits and
instrument pages before obtaining the files yourself. Save each `source`
under its exact `file` name in a private folder such as `$scratch/originals`.
It has to match the listed SHA-256 and 44.1 kHz stereo 24-bit format.
Investigate any mismatch. Do not silently substitute another take.

```sh
acoustic_review fit "$scratch/originals" --gesture -o "$scratch/study"
```

Omit `--gesture` to skip the E5 probe. Both `fit` and `drive` accept
`--lab PATH` for a trusted local loom-lab binary. Check its revision yourself.
Read the [search](../../scripts/acoustic_review/fit.py) and the saved
`.scene` files for the exact candidates. This is a fixed experiment outside
the [instrument lab](../design/instrument-lab.md).

| Voice | Development | Reserve | Stock in this test |
|---|---|---|---|
| Rubber marimba | C4, E4 | G4, C5 | Hardness 50%, ring ×1 |
| Violin on E | E5, G5 | A5, C6 | Weight 40%, place 10%, finite travel |

The separate E5 on A tests string choice. Stock specifies the review
controls even if later defaults change. Lab notes start at 100 ms with full
strike, using A440. The marimba gate is 500 ms. Violin gate length follows
the reference's estimated active duration. A labelled loud take can grow
throughout a stroke. Room, microphone, string and touch can all change the
result.

1. Test nine pairs of controls and four neighbours of the best development
   pair. Average the two development notes equally. Write the choice and
   candidate list to each `*-lock.json` before scoring the reserve.
2. Compare stock, the same frozen choice on every note, and the per-note
   minimum among these 13 candidates. Per-note results measure how far
   those controls can reach. Keep the reserve out of selection.
3. Inspect the separate attack, body and level errors in each family CSV.
   Compare pitch in cents and the relative tail level in the family JSON
   separately. Listen for changes to the attack you want to keep. A lower
   mean can hide a regression.
4. Repeat with the same inputs on another build. A fresh search can choose
   different controls. Compare identical settings by matching the saved
   scenes first. Use `compare` for selected WAVs. If a candidate helps only
   one register, collect new notes before suggesting a mapping.

Each gap is a mean absolute difference in dB. The overall gap averages
three terms equally. Attack and body use Hann power shares from 80 Hz
to 12 kHz in four bands divided at 1.5, 3.5 and 5.5 times each sound's
detected pitch. Shares have a −45 dB floor. Marimba uses 0 to 40 and
40 to 200 ms, violin 0 to 80 and 180 to 550 ms. The third term uses 40 ms
RMS windows relative to body RMS at 0, 80, 200, 400 and 600 ms (550 ms
last for violin). None of these terms scores acoustic realism.

## Explore the sound map

Both `demo` and `fit` write a separate `map.html` beside `listen.html`.
Open it directly or follow the link in the player. The demo gives two
pitches and nine ways to change a sixth harmonic. The study lets you hear
every tested pair, including settings that did poorly in the search.
Each page works on its own offline. Both contain private audio.

If you already have a complete `fit` folder, make a map in a new directory
without Cargo or another search. Keep the original AIFF files available
for both microphones. Use the shell setup from [Start with two sounds](#start-with-two-sounds).

```sh
acoustic_review map "$scratch/study" "$scratch/originals" -o "$scratch/map"
```

1. **Start in Sound.** The opening violin view shows four E-string
   recordings as diamonds and 52 model strokes as circles. Choose E5,
   try a numbered setting, then compare the recording. Select a point to
   play it or use the keyboard to reach its button. Hover is silent.
   Use Shuffle A/B to listen before revealing which is which.
2. **Switch to Controls.** One point is one actual render at the current
   pitch. Try the same bow weight at several contact points. The numbers
   match the buttons, even if measured sounds overlap. No parameter values
   are inferred for the recording. Select another pitch to keep the same
   controls. Use the collection menu for E5 on the A string or marimba.
3. **Check the microphone.** The right channel changes both the recording
   you hear and its coordinates. It uses the left channel's onset, active
   duration and fundamental for the same windows and band boundary.
   Neither model coordinates nor the fit change. Both channels and all
   settings share a headroom adjustment per note after RMS matching.
4. **Listen beyond the distance.** The nearest buttons use ordinary
   straight-line distance from this recording on the two sound axes in dB.
   Axis scales may differ on screen. The study chose Frozen on three other
   error terms using only development notes. Exploring the reserve does
   not update that choice. Once it informs another design decision, choose
   new reserve material.

For violin, read across for the upper-band share in the attack (0 to 80 ms)
and up for body share (180 to 550 ms) minus attack share. A value above
zero means the upper band gains relative power. The band starts at 5.5
times the detected body fundamental and ends at 12 kHz. The denominator
covers 80 Hz to 12 kHz. Both use the study's Hann power calculation.
A hollow point marks the −45 dB floor. Its change is uncertain and it
does not enter the nearest list.

For marimba, high-band shares often hit that floor. The table keeps them
visible. The map uses RMS level in the attack (0 to 40 ms) and tail
(450 to 600 ms), each in dB relative to the body (40 to 200 ms).

[Map generation](../../scripts/acoustic_review/sound_map.py) reads the
study metadata, saved locks, scenes and WAVs. It checks hashes and control
identities. Supply a complete local run you trust. Missing, mismatched,
silent or too-short material can stop the run. `map.json` identifies the
analysis and audio revisions, settings, channels in left then right order,
clip indices, gains, onset and padding in 48 kHz frames. The numbered
buttons start at 1, the study's array indices at 0. Only single notes
play here. The [proposal for performing a path](../research/2026-12-19-playing-a-path-through-timbres.md)
discusses a future creative interface.

## Read the plots and check a run

- The analysis channel is left or mono, resampled to 48 kHz. Local WAV
  and library playback retains stereo. The fit uses left only. The map also measures right.
  Check channel balance and background sound before trusting the plots.
- Onset is the first 5 ms block within 28 dB of peak block RMS. The last
  block within 12 dB estimates the end. For matched comparisons the player
  pads to align attacks and aims for −21 dBFS RMS over the first 600 ms
  available, or the stated stroke duration. It leaves very quiet signals
  alone. Common attenuation caps previews at 0.78 peak before 16-bit
  encoding. The 10 ms RMS plot and spectral plots precede playback gain.
  Each spectrum has its own peak. Compare levels separately.
- For a stable pitch the [motion test](../../scripts/acoustic_review/signals.py)
  uses eleven 80 ms windows starting 120 through 520 ms after onset, 40 ms
  apart. It shows the 10th to 90th percentile span of unwindowed RMS in dB
  and each harmonic level relative to H1. A Hann FFT finds the fundamental
  near the expected pitch. Harmonic number n uses a peak within 3 × n Hz
  of that multiple. A short note, drift, noise or a missing fundamental
  can invalidate the comparison. Dashes mean unavailable. Do not interpret
  the test on chords, inharmonic bars or a change of note.
- Keep `report.json`, `tracks.csv`, the run directory and original inputs
  together. They identify the revision, local changes flag, analysis
  versions, hashes, levels and settings. A dirty flag cannot identify
  local edits. Use clean commits for comparisons. Every command requires
  a new directory outside Git, including retries.

Run the synthetic tests without recordings or Cargo.

```sh
mise run acoustic-review-test
```

For a browser check, disconnect the network, open the demo and change
pitch. Switch rapidly between A and B. Only one should play. Reveal the
pair and check the spans. In the tour, loop a turn and seek to the viola
cue. Confirm the music and the playhead advance at the same rate.
