#!/bin/sh
# Collector: the workspace's crates and what each depends on, as JSON for the
# layering policy (policy/layering.rego, docs/dev/quality-harness.md).
# `cargo metadata --no-deps` reads the manifests only: no build, no network.
#
# Usage: scripts/collect/crates.sh
#
# Output:
#   {"crates": {"loom-core": {"normal": ["loom-rt", "rtrb"], "build": [], "dev": ["loom-test"]}}}
# A dependency is named by its package name. A target-specific one counts
# too.
set -eu

# LOOM_HARNESS_ROOT runs it on another folder (scripts/test-collectors.sh).
root=${LOOM_HARNESS_ROOT:-$(cd "$(dirname "$0")/../.." && pwd)}
cd "$root"

cargo metadata --no-deps --format-version 1 | jq '
  {crates: (.packages | map({
      key: .name,
      value: (.dependencies as $deps | {
          normal: ([$deps[] | select(.kind == null) | .name] | unique),
          build: ([$deps[] | select(.kind == "build") | .name] | unique),
          dev: ([$deps[] | select(.kind == "dev") | .name] | unique)
      })
  }) | from_entries)}
'
