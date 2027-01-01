# Kudelma Pianos

- **Status** Implemented for Apple Silicon Macs and 64-bit Intel or AMD Linux and Windows.
- **Scope** One stereo instrument in CLAP and VST3 on the three [desktop release targets](releases.md#downloads). An offline browser player uses the same keyboard.
- **Decisions** [Host interfaces](../adr/0122-direct-host-interfaces-for-the-piano.md), [distribution](../adr/0123-release-the-fixed-piano-instrument.md)
- **Related** [Instrument lab](instrument-lab.md), [physical instruments](physical-instruments.md) and [dependency policy](../adr/0006-dependency-and-licence-policy.md).

A player can use the lab's concert grand or upright in a recording session. Both formats use the same physical models and the same controls. The instrument needs no recordings. This work covers a fixed instrument. Patch export stays on the [later roadmap](../product/roadmap.md).

## Playing

- The 88 keys run from A0 to C8. The velocity of the blow changes the sound of the hammer. Pressing closer to the front of a key in the editor makes the blow stronger. Dragging plays successive keys.
- Each key has one set of wires. Striking it again changes which note owns the key. An older note ID cannot release the new strike. A pitch wheel moves both the current blow and its fading predecessor, up to two semitones each way.
- The sustain pedal (CC64) and the soft pedal (CC67) accept all 128 values. The further of the physical pedal and the saved control sets the travel. The editor shows both. The grand shifts the action and the upright shortens hammer travel.
- A press on a pedal label toggles its saved position fully on or off. Only a press on the track starts a continuous pedal adjustment. Moving the pointer after a label press leaves the toggle intact.
- Sostenuto (CC66) catches the keys down when the value reaches 64. Later strikes on other keys release as usual. A value below 64 releases the catch. All channels play one instrument.
- All Sound Off (CC120) stops the instrument and its room. Reset All Controllers (CC121) clears live pedal and wheel positions. All Notes Off (CC123) lifts host keys. The pedals can still hold those notes.
- The host and the editor can set the controls below. The dials between Voicing and Sustain trim the chosen sound around its centre. Double-click restores a starting value. Shift makes a drag finer. Keyboard arrows adjust the controls. The Mac editor also supports accessibility actions.
- Changing piano clears the strings and room. Changing voicing keeps the sounding notes. Reset restores the controls. Silence stops the strings and room. Bypass clears the sound and keeps the output silent until switched off. Turning down Level or Room leaves the acoustic decay running.
- There is one stereo output and no audio input. The instrument renders single precision. A double precision host receives the same samples widened.

## Saved controls

The host stores one versioned set of values per instance. The version 1 header starts with the four bytes `KDPI`, followed by the version and the number of controls as little-endian 16-bit integers. Each value takes eight bytes in little-endian IEEE 754 binary64, in ID order. CLAP and VST3 use identical bytes. Values run from 0 to 1. The three switches take only the endpoints. Physical pedals, the wheel, ringing notes and room reflections are temporary.

| ID | Control | Initial value |
| ---: | --- | ---: |
| 0 | Piano, concert grand or upright | 0 |
| 1 | Voicing, Warm or Deep | 0 |
| 2 | Lid | 0.5 |
| 3 | Hammer | 0.5 |
| 4 | Resonance | 0.5 |
| 5 | Room | 0.5 |
| 6 | Action | 0.5 |
| 7 | Sustain | 0 |
| 8 | Soft pedal | 0 |
| 9 | Level | 0.6 |
| 10 | Bypass | 0 |

## Distribution

Each [release](releases.md#downloads) offers both native formats together in one piano download per system. Each format works on its own. A player copies the format their host supports to its plug-in folder. Each download includes instructions. The browser player stays a separate local build.

- On macOS 13 or later, the Apple Silicon disk image contains two bundles. The editor uses the host's Cocoa view.
- On 64-bit Intel or AMD Linux, the tar archive contains a CLAP shared object and a VST3 bundle. The editor needs X11 or XWayland and a host event loop. CLAP uses a host timer and VST3 uses the run loop from the frame or the host context. A host without editor support can still play the instrument and set its controls.
- On 64-bit Intel or AMD Windows, the experimental unsigned zip contains a CLAP library and a VST3 bundle. The editor uses a child window inside the host.

Both formats use the same keyboard, controls and saved data on every system. The Linux and Windows editors draw the piano artwork, text and moving controls on the host's UI thread. The audio thread only shares control values, keys and pedal positions with the editor.

On Linux and Windows, the editor measures 832 by 462 pixels at 100% and 1664 by 924 at 200%. The host chooses the scale. Other scale requests leave the current size in place. The Mac uses points and the screen's backing scale. Shift allows fine edits and backward tabbing. The editor leaves shortcuts with other modifiers to the host.

Closing the editor or losing focus releases local keys and ends drags. A temporary X11 keyboard grab or a focus notification caused only by the pointer leaves the gesture intact.

The host, the bundle properties and the VST3 class description report the numeric workspace version. The download name also includes any pre-release label. Updating the version leaves the instrument IDs, control IDs and saved state format alone.

## Acceptance

- [x] Both bundles pass their format validators. The test host loads them together, opens and closes each editor during playback and plays independent instances.
- [x] Identical timed notes, wheel moves, pedals and automation give the same stereo samples across formats and host block sizes. The offline player agrees within single precision rounding.
- [x] A half-pedal release rings longer than a dry one and less than a full one. Sostenuto holds only the keys it catches.
- [x] A preset survives short stream transfers in either direction. A damaged preset leaves all controls unchanged.
- [x] The processing path uses fixed storage. All 88 keys play at once with finite output and a release reaches silence within the reported tail.
- [x] The headless release test loads both bundles, checks their versions and compares their output and saved controls without opening a window or an audio device.
- [x] On Linux and Windows the release job loads the two formats from the unpacked download and exercises both editors, including closing one with a key down.
- [x] A VST3 host can move focus with Tab and adjust a dial with its arrow keys. One press gives one change. Both formats leave host shortcuts alone.
- [x] A zero or one pixel move after a pedal label press preserves its value. A track drag still sets partial travel.
- [x] The Linux and Windows editors paint and accept input at both host scales. On Linux, moving focus within the host and grabbing the keyboard leave a held gesture intact until a real focus loss or release.
- [ ] Manual, in a Linux and a Windows DAW, rescan, play, automate a dial, save the project and reopen it in each format.

## Outside this instrument

The build leaves installations, host preferences, audio devices and system security settings alone. Other targets and plug-in hosting are outside this design.
