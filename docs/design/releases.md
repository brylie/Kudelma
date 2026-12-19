# Release Downloads Specification

How a tagged version of LoomDSP becomes downloads for macOS and Linux, for people who do not build from source.

- **Kind:** living specification.
- **Status:** Agreed
- **Decisions behind it:** [ADR-0027](../adr/0027-prebuilt-release-downloads.md), [ADR-0097](../adr/0097-versions-and-what-a-release-promises.md) (versions, platforms, drafts)
- **Use case and requirements:** NFR-PORT-01 (the app builds on all three systems), NFR-OSS-03.
- **Code:** `.github/workflows/release.yml`, `.github/release.yml`, `scripts/release_version.py`, `scripts/bundle-macos.sh`, `scripts/package-release.sh`.
- **Maintainer steps:** [Releasing](../dev/releasing.md).

<!-- Spec first: agree on this before building. Keep it true as the code is
     built. See README.md in this folder. -->

## Goal

A musician opens the GitHub releases page, downloads one file for their computer, unpacks it, and opens LoomDSP. They never install Rust.

A maintainer pushes one tag, and a draft release appears with the downloads and checksums. The maintainer checks it and publishes it.

## Behaviour

### Tags and releases

| Tag | Release kind |
|---|---|
| `v0.1.0-rc.1` (a tag with a `-alpha.N`, `-beta.N`, or `-rc.N` label) | Pre-release |
| `v0.1.0` (no label) | Full release |

Any other tag that starts with `v` stops the workflow, including `v0.1.0-rc1`. *Why:* SemVer compares a dotted number as a number, so `rc.10` comes after `rc.9`, but `rc10` comes before `rc2` (ADR-0097).

The tag, without the `v` and without its label, must equal the `version` in the workspace `Cargo.toml`. The workflow stops if they differ. So `v0.1.0-rc.1` needs version `0.1.0`. *Why:* the version shown in the app must not disagree with the tag. The label marks a release and does not change the code version.

The file names use the whole tag without the `v` (`0.1.0-rc.1`), so the downloads say which release they are from.

### Downloads

Each release carries these files, with `VERSION` as the tag without the `v`.

| File | Contents |
|---|---|
| `LoomDSP-VERSION-macos-arm64.zip` | `LoomDSP.app` for Apple Silicon, `patch-library/patches/`, `LICENSE`, `README.txt` |
| `LoomDSP-VERSION-linux-x86_64.tar.gz` | `loom-app`, `loom`, `patch-library/patches/`, `LICENSE`, `README.txt` |
| `SHA256SUMS.txt` | One SHA-256 line per file above |

Intel Macs and Windows get no download: the project has no Windows certificate, and no Windows computer or Intel Mac to check a release on (ADR-0097). `scripts/package-release.sh` still packs a Windows build, so each can come back with one line in the workflow.

`README.txt` is short and plain. It says how to open the app on that system (see "First launch") and links to the [getting-started guide](../guide/getting-started.md).
The packaged `patch-library/patches` folder holds the [library patches](patch-library.md) until the app's patch library browser can download them. It has a `.loomdsp-bundled-library` marker. It lets the app recognize a library patch opened from the download folder when macOS runs a translocated copy of the app.

The release notes are the changelog. They start with a short header: whether the macOS app is signed, what it promises about patches (a pre-release, a 0.x beta release, or from 1.0.0 the full promise), and a **Breaking changes** heading for the maintainer to fill. Then comes the list GitHub generates from the titles of the pull requests merged since the start tag, with dependency bumps last (`.github/release.yml`):

- A pre-release starts after the newest earlier release tag of any kind, so rc.2 lists what changed since rc.1.
- A full release starts after the newest earlier full release, so 0.2.0 lists everything since 0.1.0.
- With no such tag (the first rc, and 0.1.0), the header says so and there is no list. *Why:* a list from the start of the project would hold over a thousand pull requests.

### Workflow

1. **Trigger.** A push of a tag matching `v*`, or a manual run (`workflow_dispatch`).
2. **Check.** `scripts/release_version.py` checks the tag's form and that it matches the `Cargo.toml` version (see above), and works out the notes' start tag. A manual run uses the `Cargo.toml` version.
3. **Build.** One job per target builds `loom-app` and `loom` in release mode.
4. **Smoke test.** Each job runs the binary it just built, with no audio device and no window:
   - `loom-app patch-library/patches/subtractive.ron --dump-ui --frames 4800` exits with code 0 and prints JSON.
   - `loom render patch-library/patches/subtractive.ron -o smoke.wav --note 60` writes a non-empty file.
5. **Sign** (macOS). With the six signing secrets set, fill a temporary keychain and name it for the packaging script (see Signing). With none set, note that the build is unsigned and go on. With only some set, fail.
6. **Package.** Pack the files in the table, using `scripts/package-release.sh`.
7. **Check signature** (macOS, when signed). Unpack the zip and check the signature, the stapled ticket, and Gatekeeper's verdict. Fail if any check fails.
8. **Upload.** Upload each archive as a workflow artifact.
9. **Draft** (tag runs only, not manual runs). One final job downloads the artifacts, writes `SHA256SUMS.txt`, and creates a **draft** GitHub release with all files, marked as a pre-release for a labelled tag.

A manual run stops after step 8. It uploads artifacts so a maintainer can download and test them, and it makes no release. A manual run from `main` signs and notarises; from another branch it cannot reach the signing secrets, so it builds unsigned.

### Release checklist

Before pushing a tag, a maintainer runs the workflow by hand from `main` and checks that it passes.

Before publishing the draft, the maintainer downloads and opens each file, and fills the **Breaking changes** heading from the descriptions of the pull requests in the list (AGENTS.md requires each one to list its breaks). *Why:* the generated notes list pull request titles only, so the breaks would be lost without this step, and a downloaded pre-release can stop opening old patches.

The steps, and how to pull a bad release, are in [Releasing](../dev/releasing.md).

### Signing

The macOS app is signed with a Developer ID certificate and notarised by Apple when the six signing secrets are set in the `release` environment. The workflow imports the certificate into a keychain that lives only for the job, stores the notarisation API key there as a `notarytool` profile, and names both for the packaging script, which signs, notarises, and staples the app before it zips it. **Check signature** then checks the app in the zip. The secrets, and the commands that set them, are in [Releasing](../dev/releasing.md#signing-secrets).

With no secrets set, the build is unsigned, and the workflow and the release notes say so. *Why:* the path without a certificate must keep working, for a dry run from a branch and before the secrets exist.

| System | Needs | Where it goes |
|---|---|---|
| macOS | Developer ID certificate and a notarisation API key, as GitHub secrets | The workflow fills a temporary keychain. `scripts/package-release.sh` signs, notarises, and staples `LoomDSP.app` before it is zipped. |
| Windows | A signing certificate, or a signing service account | Not yet: Windows has no download (ADR-0097). |

### First launch

Unsigned builds make the operating system warn. `README.txt`, the project README, and the getting-started guide give these steps.

| System | What happens | What to do |
|---|---|---|
| macOS | "LoomDSP cannot be opened" because the developer is not verified | Right-click `LoomDSP.app`, choose **Open**, then **Open** again. Or allow it under System Settings, Privacy & Security. |
| Windows | SmartScreen shows "Windows protected your PC" | Choose **More info**, then **Run anyway**. |
| Linux | No warning | Run `chmod +x loom-app` if the file is not executable, then `./loom-app`. |

Each page says why the warning appears (the build is not signed yet) and how to check the download: compare its SHA-256 with `SHA256SUMS.txt`.

## Rules

1. **One tag, one release.** The files come only from the tagged commit. *Why:* anyone can rebuild the same release from source.
2. **Checksums are published.** *Why:* people can check that a download is the file we built.
3. **A manual run never publishes.** *Why:* a dry run must be safe to start at any time.
4. **Permissions are minimal.** Build jobs have read access. Only the final job can write releases, and it holds no signing secrets. The signing secrets live in a `release` environment that only `main` and `v*` tags can use, and reach only the step that fills the keychain. *Why:* a compromised build step must not be able to change releases, and a workflow on another branch must not be able to read the certificate.
5. **A tag makes only a draft.** A person publishes it after checking the downloads. *Why:* a release is public at once and people download it; a draft can still be deleted with nobody affected.
6. **Actions are pinned** to versions, as in `ci.yml`. *Why:* the release workflow runs with write access, so it must not change under us.
7. **The Linux build uses the oldest Ubuntu runner we support.** *Why:* a binary built against a newer C library does not start on older systems.

## Acceptance criteria

- [ ] Given a tag that matches `Cargo.toml`, when it is pushed, then a draft release appears with the three files in the table.
- [x] Given a tag that does not match `Cargo.toml`, or one written `rc1`, when it is pushed, then the workflow fails before building (`scripts/tests/test_release_version.py`).
- [ ] Given a tag with a label, when the draft is made, then it is marked as a pre-release.
- [x] Given an rc tag after another, when the notes are made, then they start after the previous tag; given a full release, they start after the previous full release (`scripts/tests/test_release_version.py`).
- [ ] Given all six signing secrets, when a tag is pushed, then the macOS app in the zip passes `codesign --verify`, `stapler validate`, and `spctl --assess`, and the notes say it is signed.
- [ ] Given no signing secrets, when the workflow runs, then it notes that the build is unsigned, and the notes say so.
- [ ] Given only some signing secrets, when the workflow runs, then the macOS build fails and names the missing ones.
- [ ] Given a manual run, when it ends, then artifacts exist and no release was created.
- [ ] Given a built binary, when the smoke test runs, then it exits with code 0 on each system.
- [ ] Given a tag that was deleted before publishing, when the release step runs, then it fails and creates no release.
- [ ] Manual, on each system: download the release, check the checksum, open the app following `README.txt`, play `subtractive.ron` with a MIDI keyboard or **Hold note**, and hear sound.
- [ ] Manual: `loom --help` runs from the unpacked Linux archive.

## Out of scope

- Windows signing, and getting a Windows certificate (see Signing above).
- Downloads for Intel Macs and Windows, until they can be checked by hand (ADR-0097).
- Installers: a macOS disk image, a Windows MSI, a Linux AppImage.
- Package managers (Homebrew, winget, Flathub).
- Linux on ARM, and Windows on ARM.
- Automatic updates inside the app.
- Plugin and standalone export of patches (ADR-0004, roadmap "Later").

## Open points

- **Which Ubuntu runner is the oldest we support?** The leaning is the oldest hosted runner that still gets the ALSA and graphics packages the build needs. Decide when the workflow is first run.
- **App icon.** The macOS bundle has no icon yet. An icon needs a design.
- **Intel macOS.** If Intel downloads come back, they build on the `macos-15-intel` runner while it exists. Once GitHub retires it, the only path is cross-compiling on Apple Silicon, with no smoke test.
