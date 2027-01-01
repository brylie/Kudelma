# ADR-0123: Release the fixed piano instrument alongside the app

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related decisions:** [ADR-0122](0122-direct-host-interfaces-for-the-piano.md) covers the host interfaces. [ADR-0097](0097-versions-and-what-a-release-promises.md) covers releases.
- **Specifications:** [Release downloads](../design/releases.md), [Kudelma Pianos](../design/piano-plugin.md)

## Context

A player who uses a recording host needs the instrument without a compiler or the Kudelma app. The two adapters run on Apple Silicon Macs. Each plays the same grand and upright.

## Options considered

- Putting the plug-ins in the app image mixes files that go to three different places. The app window tells the player to drag everything to Applications.
- Separate releases for each format would need separate tags and checks even though both use the same keyboard.
- One instrument download on each Kudelma release keeps both formats together. Players can choose the app, the instrument or both.

## Decision

Publish Kudelma Pianos as a separate download on the same release as the app. Build both formats from the tagged workspace. Use the same version, signing policy and checks on the origin of the download.

## Consequences

- The release needs the pinned interface headers and a native host test on the Mac runner. An ordinary workspace build still needs neither SDK.
- A failure in either format stops the release upload. A manual run lets us test the download without publishing.
- This covers a fixed instrument. [ADR-0004](0004-export-as-runtime-plus-patch-data.md) still covers exporting patches.
