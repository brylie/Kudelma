# Kudelma Patch Player

- **Status** Agreed for a stereo instrument in CLAP and VST3.
- **Use** [FR-NATIVE-06](../product/requirements.md#14-native-export-native-deferred). A musician can record an existing patch in a DAW and reopen the project on another computer.
- **Related** [Piano adapters](piano-plugin.md), [files](files.md), [clock](clock.md), [output safety](output-safety.md).

## Play a patch

Each instance starts with a playable polyphonic patch. The editor shows the patch name, its controls and a velocity-sensitive keyboard. A player can choose a built-in patch or open a Kudelma `.ron` file. Opening makes a private copy. It never writes to the original. A failed open explains the problem and leaves the current patch and controls alone.

The player uses the desktop registry, the saved sub-patch definitions and the engine's low latency output safety. It prepares the whole graph, including wavetable levels, away from the audio callback. A new graph takes over between buffers. The DAW supplies the sample rate, note events, controllers and stereo output. No instance opens an audio or MIDI device. MIDI notes and control changes take effect at the event's sample. Keyboard strikes use the first MIDI channel. Closing the editor releases its keys and ends control gestures. The patch can keep playing with no editor.

The CLAP input accepts MIDI 1.0 on all 16 channels. VST3 supplies note events and mapped MIDI controllers. A patch can mix notes through a shared effect and keep playing long after key release. It cannot say when one voice ends or cut just that voice. The CLAP port therefore does not offer native per-note events.

## Finding a sound

The library opens on all included sounds, with the startup patch first. **Keys** lists patches with a MIDI Note or Key State module. **Auto** lists patches the author marks as self-playing. A patch can belong to both. The player remembers the last local folder while this editor is open. It lists visible folders and `.ron` files, with Up and Home for navigation. A single click opens an entry. Arrow keys move the selection, Enter opens it and Escape closes the list. A folder path never becomes part of a project.

The player uses the [production audio slots](module-data.md#built-in-tables-only). A project never reads sample files. A patch that needs an unavailable module or a separate recording cannot be played as authored. The player explains that and keeps the previous sound. A live readout shows the active clock, tempo and play state.

## Controls and recall

- **Macro 1 through Macro 8** are stable automation slots. They address the first eight top-level [Macro](../modules/core.control.macro.md) modules in ascending order of saved module ID. The editor shows the module label when present. When a patch has no Macro modules, the slots follow its exposed continuous controls in panel order. Parameters that change the graph or its channel count cannot take automation. CLAP values take effect at the event sample. VST3 follows the line between automation points. Two points one sample apart give a step. An empty slot has no effect. Further macros keep their patch settings. The whole host travel maps to the Macro's selected range, including bipolar ranges. Half travel is zero on a bipolar control.
- **Level** scales both channels from silence to the patch's own output level. It starts at full level. **Bypass** silences the instrument. Choosing another patch keeps Level and Bypass. Restoring a project restores both saved values. **Reset** restores the active dials, including Level. It leaves Bypass alone. **Silence** releases held keys and clears ringing voices. A patch that makes sound by itself can start sounding again.
- Drag a dial up to increase it. Shift makes a fine change. Double-click restores its starting value. Tab and Shift-Tab move between controls. Arrow keys adjust the selected dial. Modified shortcuts stay with the host. On macOS, VoiceOver can read the sound and clock, change a dial, press a button, play a key and choose a patch. A VoiceOver key press releases after a quarter of a second, or sooner if the editor loses focus.
- CLAP and VST3 use the same versioned state. It contains the patch and the controls. Restoring it does not resolve a path on the computer or refresh a linked library item. The original file can move or disappear. An incomplete stream, an unknown version, an excessive length or an invalid patch leaves the last good state in place. Ringing notes, held keys and the DAW clock are transient.

## Clock

When the DAW supplies transport information, its play state and tempo drive the patch. Musical position is in quarter notes. A seek or loop changes that position once at the given frame. A supplied meter takes precedence over the local meter. Missing tempo or meter uses the patch setting. Without a host transport the patch follows its own clock again. A stopped clock still lets the musician play notes. The clock source belongs to the instance and never alters the saved patch.

## Scope

This is one instrument with its own stable identity in each format. It shares the host adapters and tests with [Kudelma Pianos](piano-plugin.md). The piano keeps its own IDs, saved controls, sound, editor and downloads. Both adapters use the official pinned MIT declarations at build time. The player runs on Apple Silicon macOS and x86-64 Linux and Windows.

Editing the graph, processing an audio input, publishing a patch as its own plug-in and distributing a new public download are outside this scope.

## Acceptance

- [x] Both plug-ins load together, play over MIDI, follow automation and reopen with the editor closed. Multiple instances are independent.
- [x] A saved project restores its patch in either format without the source file. Invalid loads and short streams are tested.
- [x] At identical rates, controls and event offsets, the player agrees with the engine and across host formats, precisions and block sizes.
- [x] Both formats follow playback, tempo changes and jumps. A missing clock returns control to the patch.
- [x] Preparation, replacement, reset and rendering keep allocation and destruction off the audio thread.
- [x] The player and piano pass the native test host. The piano keeps its previous sound and state.
- [ ] Manual DAW check. Open a file, record a phrase and a Macro move, loop, save, move the file and reopen the project.
