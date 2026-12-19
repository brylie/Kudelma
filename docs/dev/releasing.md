# Releasing

The steps to cut a release candidate, check it, promote it to a final release, and pull a bad one. Only the maintainer tags and publishes. Agents never create a tag or a release.

What a release promises, and how versions are written, is in [ADR-0097](../adr/0097-versions-and-what-a-release-promises.md). What the workflow builds is in the [release downloads spec](../design/releases.md).

## Versions and tags

- The workspace `Cargo.toml` holds the version without a label: `0.1.0`.
- A tag is that version with a `v`, and an optional dotted label: `v0.1.0-rc.1`, `v0.1.0-rc.2`, then `v0.1.0`.
- Write `rc.1`, never `rc1`. The workflow refuses `rc1`, because `rc10` would sort before `rc2`.
- A tag whose version differs from `Cargo.toml` stops the workflow before it builds.

`python3 scripts/release_version.py v0.1.0-rc.1` shows what the workflow will read from a tag, and refuses a bad one.

## Cut a release candidate

1. Make sure `main` is green, and the release workflow passes a dry run from `main`:

   ```bash
   gh workflow run release.yml --ref main
   ```

   ```bash
   gh run watch "$(gh run list --workflow release.yml --limit 1 --json databaseId -q '.[0].databaseId')"
   ```

   The dry run builds, signs when the secrets are set, and uploads artifacts. It makes no release.
2. Check `Cargo.toml` has the version you want. If not, change it in a pull request and merge that first.
3. Tag the commit on `main` and push the tag:

   ```bash
   git fetch origin && git tag -a v0.1.0-rc.1 origin/main -m "LoomDSP 0.1.0-rc.1"
   ```

   ```bash
   git push origin v0.1.0-rc.1
   ```

4. The workflow makes a **draft** pre-release with the downloads, `SHA256SUMS.txt`, and notes. Nobody else can see a draft.

## Check the draft

1. Open the draft on the releases page.
2. Download each file and check it against `SHA256SUMS.txt`:

   ```bash
   shasum -a 256 -c SHA256SUMS.txt --ignore-missing
   ```

3. On a Mac, unzip and open `LoomDSP.app` with a double-click. A signed build opens after one question. An unsigned one needs the steps in its `README.txt`.
4. Open `patch-library/patches/subtractive.ron`, play it with a MIDI keyboard or **Hold note**, and hear sound.
5. On Linux, run `./loom-app` and `./loom --help` from the unpacked folder.
6. Edit the notes:
   - Read the description of each pull request in the list. Copy every break they list under **Breaking changes**, or remove that heading.
   - Add a short **Highlights** paragraph at the top if there is something new to try.
7. Publish the draft.

If a check fails, delete the draft and the tag (see "Pull a bad release"), fix it on `main`, and cut the next rc. Never move a tag to another commit.

## Promote to a final release

A final release is a new tag and a new build, never a renamed rc. During 0.x, LoomDSP is a beta: we try to keep patches opening, and every break goes in the notes with how to move a patch by hand. The full promises in ADR-0097 start at 1.0.0.

1. Tag the same commit as the last good rc. If you tag a later commit, the pull requests merged after that rc appear in no notes for 0.1.0, so add them to the notes by hand:

   ```bash
   git tag -a v0.1.0 'v0.1.0-rc.2^{}' -m "LoomDSP 0.1.0"
   ```

   ```bash
   git push origin v0.1.0
   ```

2. Check the draft as above. Its notes list every pull request since the last final release, so they include the rc changes. For 0.1.0, the first final release, they say so instead of listing every pull request since the project began.
3. Publish it. It is not a pre-release, so it becomes the latest release.
4. Bump `Cargo.toml` to the next version in a pull request.

## Pull a bad release

GitHub has no "yank". To pull a release that is broken or unsafe:

1. Mark it as a pre-release, so it stops being the latest one. Put a line at the top of its notes that says why, and which release to use instead:

   ```bash
   gh release view v0.1.0 --json body -q .body > notes.md
   ```

   Add the line to `notes.md`, then:

   ```bash
   gh release edit v0.1.0 --prerelease --notes-file notes.md
   ```

2. If the downloads are harmful, delete the files too, and keep the release page with its explanation:

   ```bash
   gh release delete-asset v0.1.0 LoomDSP-0.1.0-macos-arm64.zip
   ```

3. Cut a fixed release with a new version (0.1.1), never the same tag again. People and tools may already have the old files under that name.

Delete a release and its tag only while it is still a draft, or if nobody can have downloaded it:

```bash
gh release delete v0.1.0-rc.1 --cleanup-tag
```

## Release notes

The release notes are the changelog. There is no `CHANGELOG.md` during the alpha.

- GitHub writes the list from the titles of the pull requests merged since the last tag. `main` is squash-only, so each pull request is one commit with its title. A good title says what changed for a player.
- `.github/release.yml` puts dependency bumps under their own heading, after the changes. Dependabot sets the `dependencies` label on its pull requests, so this needs no labels by hand.
- A tool that writes more descriptive notes from the same pull requests may come later (ADR-0097).
- The workflow adds a short header: whether the macOS app is signed, and whether it is a pre-release.
- The maintainer adds **Breaking changes** by hand, from the pull request descriptions. During 0.x, each break says how to move a patch by hand, or which release still opens it.

## Signing secrets

The macOS app is signed and notarised in CI when six secrets are set in the `release` environment. With none set, the build is unsigned and the notes say so. With only some set, the build fails. The signing step itself, and how to make the certificate and the key, are in [macOS signing](macos-signing.md).

| Secret | What it holds |
|---|---|
| `MACOS_CERTIFICATE_P12_BASE64` | The Developer ID Application certificate and its private key, exported as a `.p12` file, in base64 |
| `MACOS_CERTIFICATE_PASSWORD` | The password chosen when the `.p12` was exported |
| `APPLE_TEAM_ID` | The ten-character team ID from the Apple Developer account |
| `APPLE_NOTARY_KEY_ID` | The App Store Connect API key ID, for notarisation |
| `APPLE_NOTARY_ISSUER_ID` | The issuer ID shown above the list of API keys |
| `APPLE_NOTARY_KEY_P8_BASE64` | The API key's `.p8` file, in base64 |

### Make the environment once

The `release` environment keeps the secrets away from workflows on other branches. Make it, and let only `main` and `v*` tags use it:

```bash
gh api -X PUT repos/brylie/LoomDSP/environments/release -F 'deployment_branch_policy[protected_branches]=false' -F 'deployment_branch_policy[custom_branch_policies]=true'
```

```bash
gh api -X POST repos/brylie/LoomDSP/environments/release/deployment-branch-policies -f name=main -f type=branch
```

```bash
gh api -X POST repos/brylie/LoomDSP/environments/release/deployment-branch-policies -f name='v*' -f type=tag
```

### Set the secrets

Run these on your own Mac. Each `gh secret set` reads the value from standard input, so it never appears in your shell history. Delete the exported files afterwards.

```bash
base64 -i DeveloperID.p12 | gh secret set MACOS_CERTIFICATE_P12_BASE64 --env release
```

```bash
gh secret set MACOS_CERTIFICATE_PASSWORD --env release
```

```bash
gh secret set APPLE_TEAM_ID --env release
```

```bash
gh secret set APPLE_NOTARY_KEY_ID --env release
```

```bash
gh secret set APPLE_NOTARY_ISSUER_ID --env release
```

```bash
base64 -i AuthKey_XXXXXXXXXX.p8 | gh secret set APPLE_NOTARY_KEY_P8_BASE64 --env release
```

`gh secret set` with no value asks for it at a hidden prompt. Then check that all six are listed:

```bash
gh secret list --env release
```

Then run the dry run from `main`. The macOS job's **Check signature** step must pass.

### How the workflow uses them

1. The macOS build job imports the certificate into a keychain that lives only for that job, with a random password.
2. It stores the API key as a `notarytool` profile in that keychain.
3. It sets `LOOM_SIGN_IDENTITY`, `LOOM_NOTARY_PROFILE`, and `LOOM_NOTARY_KEYCHAIN`. `scripts/package-release.sh` then signs, notarises, and staples the app, as it does on a Mac.
4. **Check signature** unpacks the zip and checks the signature, the stapled ticket, and Gatekeeper's verdict.
5. The keychain and the key files are deleted, even when a step fails.

The job that writes the release holds no secrets. The build jobs cannot write releases.

## Check a workflow change

```bash
mise run workflows
```

This runs `actionlint`. If `shellcheck` is installed, actionlint also checks each step's script with it. shellcheck is GPL, so it is not in `mise.toml`; install it yourself if you want that check. The workflow cannot be run on a laptop: its macOS job needs a GitHub runner. A change to it is tested by a dry run from its branch (unsigned there), then from `main`.
