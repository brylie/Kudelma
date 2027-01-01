# Kudelma Pianos

Play a concert grand or an upright as a stereo instrument in a CLAP or VST3 host. Both formats and the offline player use the [lab's piano models](../kudelma-lab/src/piano.rs). Each of the 88 keys has its own hammer and strings. There are no recorded sounds to download.

[Playing guide](PLAYING.md) · [Controls and behaviour](../../docs/design/piano-plugin.md) · [How the strings work](../../docs/learn/piano-strings.md) · [Host architecture](../../docs/dev/architecture.md#the-piano-in-a-host)

## Download

On an Apple Silicon Mac running macOS 13 or later, get `Kudelma-Pianos-...-macos-arm64.dmg` from [GitHub Releases](https://github.com/brylie/Kudelma/releases). See the [installation steps](PLAYING.md#install-on-an-apple-silicon-mac). Each format works without the desktop app.

## Build from the workspace root

Use [Kudelma's development tools](../../CONTRIBUTING.md#build-and-test). The normal Cargo build uses only Rust. The native adapters are a separate local build for Apple Silicon and macOS 13 or later. They require the Xcode command line tools. The player needs the `wasm32-unknown-unknown` target that mise installs.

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

The first command fetches only the two pinned interface repositories. It checks the MIT notices and the SHA-256 digest of every required header. The second command rechecks the local headers, builds the bundles, signs them for local use, checks the signatures and runs the test host. The host opens each editor, so use a logged-in Mac session. The builds use the locked workspace and Cargo's local cache.

Both `Kudelma Pianos.clap` and `Kudelma Pianos.vst3` go into `crates/kudelma-plugins/target/dist/`. Each contains both instruments. The build leaves existing installations and security settings alone. The local signatures are ad hoc. The [release workflow](../../docs/dev/releasing.md#how-the-workflow-signs) signs copies for distribution.

To rehearse the release on a Mac without opening the editors, run these commands after `mise run plugins-sdk`. With the [signing settings](../../docs/dev/macos-signing.md) unset, the image in `dist/` is unsigned.

```sh
python3 crates/kudelma-plugins/tools/build.py --headless
python3 scripts/package_pianos.py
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

Only the headers named in [the manifest](interfaces/sources.sha256) go into the ignored include directory. Each bundle carries its own [MIT notice](licenses/) and the [project licence](../../LICENSE). Kudelma implements both adapters directly ([ADR-0122](../../docs/adr/0122-direct-host-interfaces-for-the-piano.md)).

## Check a change

`mise run plugins` exercises both formats in one process. It checks stereo output, event timing, pitch changes, all three pedals, preset streams, independent instances, the release tail and the editor. It writes the renders and editor images to `crates/kudelma-plugins/target/`. The host renders into memory and never opens an audio device.

After both builds, compare the WebAssembly and native performances with Node.js. The other commands below are independent checks. The sanitizer build stays in its own directory.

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
