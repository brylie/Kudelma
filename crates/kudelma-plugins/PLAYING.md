# Kudelma Pianos

## Install on Linux or Windows

Get the `Kudelma-Pianos` archive for a 64-bit Intel or AMD computer from [GitHub Releases](https://github.com/brylie/Kudelma/releases). Linux uses `-linux-x86_64.tar.gz`. Windows uses `-windows-x86_64.zip` and is experimental and unsigned. If your system blocks a plug-in, leave your protections on and [report the problem](https://github.com/brylie/Kudelma/issues).

1. Quit your recording software. Extract the archive.
2. Copy the file **Kudelma Pianos.clap**, the entire folder **Kudelma Pianos.vst3** or both. Use the folders below, creating them if needed. On Windows, paste the path into the address bar in File Explorer. On Linux, show hidden files in your home folder.
3. Reopen your recording software. Rescan plug-ins and add **Kudelma Pianos** to a stereo instrument track. If the instrument is missing, check that the host scans your account's folders.

| System | CLAP file | VST3 folder |
| --- | --- | --- |
| Linux | `~/.clap/` | `~/.vst3/` |
| Windows | `%LOCALAPPDATA%\Programs\Common\CLAP` | `%LOCALAPPDATA%\Programs\Common\VST3` |

Some Windows hosts scan only the system VST3 folder. With administrator permission, move the whole **Kudelma Pianos.vst3** folder to `%COMMONPROGRAMFILES%\VST3` and rescan.

Linux needs `libxcb`. The editor uses X11 or XWayland and the host's UI timer. You can also use your host's parameter controls. To uninstall, quit your host, remove the file or folder you copied and rescan.

## Install on an Apple Silicon Mac

On macOS 13 or later, download `Kudelma-Pianos-...-macos-arm64.dmg` from [GitHub Releases](https://github.com/brylie/Kudelma/releases). The release notes say whether the image is signed and notarised. Your host may block unsigned copies.

1. Quit your recording software. Open the piano disk image.
2. In Finder, choose **Go > Go to Folder**, enter `~/Library/` and press Return.
3. Open `Audio`, then `Plug-Ins`, then `CLAP` or `VST3`. At each step, if the folder is missing, choose **File > New Folder**, give it that name and open it.
4. Copy **Kudelma Pianos.clap** into `CLAP` or **Kudelma Pianos.vst3** into `VST3`. Both formats contain both pianos. You can install either or both.
5. Eject the image. Reopen your recording software, rescan plug-ins if needed and choose **Kudelma Pianos** on a stereo instrument track.

To uninstall a format, quit the host and remove the copy you made. Saved sessions that use it need that format to play.

## Local builds

Open **Pianos.html** in a browser to play without installing anything. Press Play to hear *First Light*. Choose **Middle register** to hear how the same notes settle on the other piano. **Pedal study** repeats a chord at three damper positions. Leave your foot off the pedal for that one. The browser only requests MIDI when you press MIDI.

If you [build the instruments locally](README.md#build-from-the-workspace-root), you can open a bundle directly in a host that accepts a local file. Local Mac builds have ad hoc signatures. The build leaves your plug-in folders, host preferences and system security settings alone.

## First session

For a first session, try **256 frames at 48 kHz**. A lower buffer gives a quicker response. Leave more time for large chords, many instances or high sample rates. Striking many keys at once costs more than holding them.

## Start with the sound

- **Grand · Warm** is the starting point. Play softly near middle C, then repeat with a faster strike. Listen to the second partial as the first fades.
- **Deep** uses softer felt, stronger bass and more resonance. Try a low open fifth and release it into half pedal.
- **Upright** has shorter strings, a different board and a more pronounced action. Changing piano stops the previous strings and room. You can move between Warm and Deep while playing.
- **Lid** changes brightness. **Hammer** changes the next blow. **Resonance** brings out answering strings. **Room** adds stereo reflections. **Action** sets key and hammer noise. **Level** sets the output. The first five dials in the native editor start at 50%, the centre of the chosen voicing. Level starts at 60%.

## Play and shape a note

On Linux and Windows the editor follows a host scale of 100% or 200%. Other requests leave the current size in place. On Mac the system scales the editor.

The native keyboard runs from A0 through C8. Press near the front of a white or black key for more force. Drag across the keys to play a run. Drag a dial up or right to increase it. Hold Shift to make smaller changes. Double-click to return one control to its starting point. Focus a control and use the arrow keys to adjust it.

Click a pedal name to switch it fully on or off. A slight movement during the click leaves that setting in place. Start a drag on the line to set partial travel. The gold marker is your saved setting. A white dot shows a physical pedal pressed further. Raising your foot returns to the saved setting. For full physical control leave both sliders at zero.

| MIDI input | Result |
| --- | --- |
| Notes 21 to 108 | One set of strings per key. A repeat strike takes over that key. |
| CC64, sustain | All 128 positions. Half travel lets the felt brush the wires. |
| CC66, sostenuto | At 64 or above, catch just the keys already down. Lift below 64 to release. |
| CC67, soft | Shift the grand action sideways or shorten upright hammer travel. |
| Pitch wheel | Up or down two semitones across the instrument. |
| CC120, 121, 123 | Silence, reset the controllers, or release the host keys. |

The highest 22 keys have no dampers. The middle pedal works on either piano. Pedal and pitch messages apply to the instrument across channels. A switch pedal still gives fully up and fully down. Some hosts filter MIDI controllers. The named Sustain and Soft pedal parameters can also be automated.

**Reset** returns the dials and pedal sliders to their starting points. **Silence** stops the strings and room. **Bypass** also keeps the piano silent until switched off. The host can save the piano, voicing, dials, sliders and bypass. Held keys, physical pedals, the pitch wheel and reverberation are temporary.

The offline player uses its own controls. Space holds sustain, Escape silences the instrument, and its keyboard guide lists the typing keys. The native plug-in leaves those shortcuts to the host.
