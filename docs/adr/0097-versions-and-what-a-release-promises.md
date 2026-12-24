# ADR-0097: Versions, release candidates, and what a release promises

- **Status:** Accepted
- **Date:** 2026-12-19
- **Related requirements:** FR-FILE-02, NFR-PORT-01, NFR-OSS-03
- **Specification:** [Release downloads](../design/releases.md), [Releasing](../dev/releasing.md)
- **Supersedes:** [ADR-0027](0027-prebuilt-release-downloads.md) in part: "It builds the desktop app and the `loom` command-line tool on macOS, Windows, and Linux", and "Builds are unsigned for now." Everything else in it still holds.

## Context

Nothing is released yet. The release workflow from ADR-0027 exists but has never run. The first pre-release, 0.1.0-rc.1, is near, and these questions are still open:

- How a version and a release candidate are written.
- Whether each crate has its own version.
- What a release promises to the people who save patches with it. AGENTS.md says the patch format stays at version 1, and module IDs may be renamed, until the first release. Migrations (FR-FILE-02, ADR-0008) start then.
- Which systems get a download, and whether it is signed. The project now has an Apple Developer ID, so a macOS build can be signed and notarised. It has no Windows certificate and no Windows computer.

Constraints: one maintainer cuts releases by hand. CI tests on Linux only (CONTRIBUTING.md). Each release is checked by a person on each system, because audio devices cannot be tested in CI (ADR-0027).

## Options considered

### How a version is written

1. **SemVer with dotted pre-releases: `0.1.0-rc.1`.** SemVer compares a dot-separated part made only of digits as a number, so `rc.10` comes after `rc.9`.
2. **`0.1.0-rc1`.** Shorter. `rc1` is one part with letters, which SemVer compares as text, character by character, so `rc10` comes before `rc2`.
3. **Calendar versions.** Say when, not what changed. They say nothing about breaking changes.

### One version or one per crate

1. **One workspace version** in `[workspace.package]`, as today. One number for the app, the tool, and every crate.
2. **One per crate.** Needed only when crates are published on their own. Nothing is published to crates.io yet.

### When the promises start

1. **At the first release candidate.** Every format change from then on needs a migration, while the design is still being found.
2. **At the first 0.x release.** Freezes module IDs and the patch format before players have given feedback.
3. **At 1.0.0.** The 0.x releases are a beta: players try LoomDSP and give feedback, and big refactors may still happen.

### Which systems

1. **Everything the workflow builds today:** macOS Apple Silicon, macOS Intel, Windows, Linux.
2. **macOS Apple Silicon, signed and notarised, and Linux x86_64.**
3. **A universal macOS app** (Apple Silicon and Intel in one binary). One download, but the Intel half is built on Apple Silicon and is never run before it ships.

## Decision

1. **SemVer, with dotted pre-releases.** Tags look like `v0.1.0-rc.1`, `v0.1.0-rc.2`, `v0.1.0`. *Why:* they sort correctly everywhere.
2. **One workspace version, for now.** The `Cargo.toml` version is the version without the pre-release label, as the spec already requires. So `v0.1.0-rc.1` and `v0.1.0` both build from version `0.1.0`. A final release is a new tag and a new build, never a renamed rc. Per-crate versions can come when crates are published.
3. **The promises start at 1.0.0.** The 0.x releases are a beta.
   - **During 0.x** we try to keep patches opening in later releases. When a change to the patch format, a module ID, a port, or a parameter cannot keep that, the release notes list it under "Breaking changes", and say how to move a patch by hand or which release still opens it. A migration is written where it is cheap.
   - **From 1.0.0** a patch saved by a release opens in every later release. The patch format version goes up only with a migration and a test that loads an old patch (ADR-0008). Module IDs, port names, and parameter names are never renamed or removed (AGENTS.md hard rule 5); a change adds a new module version.
   - The Rust API of the crates is not promised before 1.0.0. The crates are not published.
4. **macOS Apple Silicon, signed and notarised, and Linux x86_64.** *Why:* these are the systems the maintainer can build, sign, and check by hand. There is no Windows certificate or computer, and no Intel Mac. Windows and Intel macOS come back when they can be checked.
5. **The maintainer publishes a release in the GitHub interface, and publishing builds it.** The maintainer picks the tag, generates the notes, and ticks the pre-release box there. Publishing starts the release workflow, which checks the tag, builds, signs, and uploads the downloads to that release. A saved draft starts nothing. *Why:* the release, its tag, and its notes are one decision made in one place, and the workflow never creates a release itself. *Cost:* the release is public without downloads for the 20 to 30 minutes of the build, and stays so if the build fails; the runbook says what to do then.
6. **The release notes are the changelog,** generated by GitHub from the titles of the pull requests merged since the last tag. `main` is squash-only, so each pull request is one commit with its title. The maintainer adds "Breaking changes" from the pull request descriptions, which list every break (AGENTS.md). There is no hand-written `CHANGELOG.md`. A tool that writes more descriptive notes from the same pull requests may come later, after a licence check (ADR-0006).
7. **Only a published `v*` release is signed.** The signing secrets live in a `release` environment that only `v*` tags can use, and a tag ruleset lets only the maintainer create, move, or delete a `v*` tag. Dry runs build unsigned. *Why:* the release decision is the only thing that can reach the certificate. The ruleset cannot tell the maintainer from an agent using the maintainer's own login, so the runbook adds a required reviewer on the environment and a Claude Code rule against pushing tags.
8. **CI tests macOS from 1.0.0.** Until then CI tests on Linux, and the maintainer runs the tests on a Mac with the local check before each release.
9. **fnox names the signing secrets** in one `fnox.toml`, with no values. On the maintainer's Mac, fnox reads the two signing names from the macOS keychain and runs the packaging script with them set. In CI, the six secrets are GitHub secrets in the `release` environment, read directly by the workflow; `fnox.toml` lists them too, and a test keeps the two lists equal. No value, encrypted or not, is ever committed. *Why:* one file tells the maintainer every secret there is, and where each one lives.

## Consequences

- Making a release candidate is one release published in the GitHub interface. Promoting it is one more release, with a new tag on the same commit or a later one.
- 0.x players may have to move a patch by hand after an upgrade. The release notes must say how, every time.
- AGENTS.md (its project stage and hard rule 5) and FR-FILE-02 describe the 0.x rules above.
- Intel Mac and Windows users build from source. The README says so.
- Without the signing secrets, the macOS build is unsigned and the Downloads section of the notes says so.
- Release notes are only as good as pull request titles. Titles must say what changed for a player.
