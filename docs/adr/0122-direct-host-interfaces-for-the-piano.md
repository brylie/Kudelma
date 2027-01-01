# ADR-0122: The local piano uses the host interfaces directly

- **Status:** Accepted
- **Date:** 2027-01-01
- **Refines:** [ADR-0006](0006-dependency-and-licence-policy.md) for a fixed instrument built locally.
- **Related decisions:** [ADR-0004](0004-export-as-runtime-plus-patch-data.md) covers exporting a patch.
- **Specification:** [Kudelma Pianos](../design/piano-plugin.md)

## Context

A player wants to record the lab's grand and upright in a session. The two formats must sound alike and recall the same settings. The piano already runs in Rust. A host needs a small set of extra calls to discover the instrument, send events, show the editor and save the controls.

## Options considered

- A plug-in framework would bring its own event, state and editor conventions. Its licence and contribution rules would also apply to our work with it.
- Language bindings would add another layer to keep in step with the two sets of interface declarations.
- Our own adapters can implement the two public interfaces directly. We take responsibility for the binary interface, object lifetimes and tests in a host.

## Decision

For this fixed piano, Kudelma owns both adapters. They use the official MIT CLAP headers and the MIT interface headers from Steinberg's VST3 SDK. We use no wrapper framework or third-party language bindings. Both adapters call a private C interface to a single Rust implementation in `kudelma-plugins`. The lab owns the piano models.

The native build accepts only the pinned declarations and licence notices. The normal Cargo build needs no SDK. The browser player uses the Rust keyboard directly.

## Consequences

- A change to a host interface needs a review of the affected headers and licences, a native build, and a run of the host tests and validators.
- The lab, engine and app never link the adapters. Native work on this instrument can proceed without making a platform a requirement for the workspace.
- This decision applies to the local instrument. ADR-0004 still covers patch export. Distribution of this instrument is a separate decision.
