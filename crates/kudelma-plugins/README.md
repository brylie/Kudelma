# Kudelma Pianos

Play a concert grand or an upright as a stereo instrument in a CLAP or VST3 host. Both formats and the offline player use the [lab's piano models](../kudelma-lab/src/piano.rs). Each of the 88 keys has its own hammer and strings. There are no recorded sounds to download.

[Playing guide](PLAYING.md) · [Controls and behaviour](../../docs/design/piano-plugin.md) · [How the strings work](../../docs/learn/piano-strings.md) · [Host architecture](../../docs/dev/architecture.md#the-piano-in-a-host)

## Download

Choose the `Kudelma-Pianos` download for your system from [GitHub Releases](https://github.com/brylie/Kudelma/releases). See the installation steps for [Linux and Windows](PLAYING.md#install-on-linux-or-windows) or [Apple Silicon Macs](PLAYING.md#install-on-an-apple-silicon-mac). Each format works without the desktop app. The Windows builds are experimental and unsigned.

## Build from the workspace root

Use [Kudelma's development tools](../../CONTRIBUTING.md#build-and-test). The normal Cargo build uses only Rust. The player needs the `wasm32-unknown-unknown` target that mise installs. For a native build, use the system you are targeting.

- Apple Silicon with macOS 13 or later needs the Xcode command line tools.
- x86_64 Linux needs Clang, XCB and the X11 keysym headers. On Ubuntu install `clang libxcb1-dev x11proto-dev`. Use an X11 or XWayland session, or install `xvfb xauth` and run the test under `xvfb-run -a`.
- x64 Windows needs the MSVC Rust toolchain and the Visual Studio Build Tools workload **Desktop development with C++**, including the Windows SDK. The build looks up the x64 compiler with `vswhere` or uses your x64 Native Tools prompt.

Cargo uses the workspace's `png` and `swash` crates at build time to prepare the Linux and Windows editor and its Rust tests. Run `cargo fetch --locked` once if your Cargo cache is empty.

```sh
cargo test --locked -p kudelma-plugins
mise run piano-player
```

Open `crates/kudelma-plugins/target/dist/Pianos.html` in a browser. The page carries its own WebAssembly, artwork and four original studies. It works offline.

For the native instruments, run the following in the same worktree.

```sh
mise run plugins-sdk
mise run plugins
```

The first command fetches only the two pinned interface repositories. It checks the MIT notices and the SHA-256 digest of every required header. The second command rechecks the local headers, builds both formats and runs the test host. It opens both editors. On macOS, use a logged-in session. The builds use the locked workspace and Cargo's local cache.

Both `Kudelma Pianos.clap` and `Kudelma Pianos.vst3` go into `crates/kudelma-plugins/target/dist/`. Each contains both instruments. The build leaves existing installations and security settings alone. The Mac build applies and checks ad hoc signatures. The [release workflow](../../docs/dev/releasing.md#how-the-workflow-signs) signs copies for distribution when the signing credentials are present.

To rehearse the release, run these commands after `mise run plugins-sdk`. Linux and Windows unpack the archive and test both editors. Use `xvfb-run -a` before the second command on a headless Linux machine. The Mac check opens no editor. With the [signing settings](../../docs/dev/macos-signing.md) unset, the image in `dist/` is unsigned.

```sh
mise exec -- python crates/kudelma-plugins/tools/build.py --headless
mise exec -- python scripts/package_pianos.py
```

## Use local SDKs

To work without fetching headers, use these two checkouts in place of `mise run plugins-sdk`.

- [CLAP 1.2.11](https://github.com/free-audio/clap/tree/e0657772aac32bb40ab383d9bc2e342ee77aab6a), with its `include/clap` directory.
- [Steinberg VST3 SDK 3.8.1 build 84](https://github.com/steinbergmedia/vst3sdk/tree/3cdf9ca5d1f5b1b21e0a86832aa4abe55607bd96), with the [MIT pluginterfaces submodule](https://github.com/steinbergmedia/vst3_pluginterfaces/tree/4f547e8e102b47de4a8b8aaf343c73b700786372) present.

```sh
mise exec -- python crates/kudelma-plugins/tools/headers.py \
  --clap-sdk /path/to/clap --vst3-sdk /path/to/vst3sdk
mise run plugins
```

Only the headers named in [the manifest](interfaces/sources.sha256) go into the ignored include directory. Each download carries the [MIT notices](licenses/) and the [project licence](../../LICENSE). Linux and Windows also include the [Inter font licence](../kudelma-ui/fonts/inter/OFL.txt). Kudelma implements both adapters directly ([ADR-0122](../../docs/adr/0122-direct-host-interfaces-for-the-piano.md)).

## Check a change

`mise run plugins` exercises both formats in one process. It checks stereo output, event timing, pitch changes, all three pedals, preset streams, independent instances, the release tail and the editor. It writes the editor images and, on macOS, the study renders to `crates/kudelma-plugins/target/`. The host renders into memory and never opens an audio device.

The Rust tests check parameter text, incomplete streams, pitch changes and panel gestures without a display or an SDK. The native host checks the exported interfaces and the operating system's input and drawing. On Linux and Windows it tests both 100% and 200% and a host that declines a size change.

On Linux, use a private virtual screen for the focus test. It moves the pointer, changes input focus and briefly grabs the keyboard. Leave the variable unset on a shared display. This also gives the test enough space to capture the 200% editor.

```sh
KUDELMA_TEST_X11_FOCUS=1 xvfb-run -a -s "-screen 0 1920x1080x24" mise run plugins
```

On macOS, compare the WebAssembly and native performances with Node.js after both builds. The other commands below are independent checks. The sanitizer build on macOS or Linux stays in its own directory.

```sh
node crates/kudelma-plugins/tests/player.cjs
mise run plugins -- --sanitize
mise run plugins -- --timings
mise run plugins -- --module-info /path/to/moduleinfotool
```

For a format check, run the external CLAP validator and Steinberg's VST3 validator against the normal bundles. They are test tools only.

```sh
dist=crates/kudelma-plugins/target/dist
clap-validator validate "$dist/Kudelma Pianos.clap"
validator "$dist/Kudelma Pianos.vst3"
```

The host, the bundle properties and the VST3 metadata use the workspace version. Class IDs and the state header stay the same so a saved session can find the instrument after an update.
