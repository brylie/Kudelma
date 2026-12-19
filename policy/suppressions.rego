# Lint suppressions (docs/dev/quality-harness.md).
#
# Input: the suppressions collector (scripts/collect/suppressions.sh).
# Data: suppression_baseline (.config/harness/suppression-baseline.json).
#
# - deny: a suppression with no reason; an `#[allow]` where `#[expect]`
#   would do; more suppressed lints in a crate than its baseline.
#
# Clippy checks the first two as well (`allow_attributes`,
# `allow_attributes_without_reason`), but only after a build. This policy
# needs none, so the agent hears it at once.
package suppressions

baseline := data.suppression_baseline

# How many lints a crate's suppressions turn off.
lints_off(items) := sum([count(item.lints) | some item in items])

deny contains msg if {
	some items in input.suppressions.crates
	some item in items
	item.reason == null
	msg := sprintf("%s:%d: `#[%s(%s)]` gives no reason. Why: a reviewer cannot tell a needed suppression from one that hides a bug. How to fix: fix the code the lint points at, or write `#[expect(%s, reason = \"why the lint is wrong here\")]`.", [
		item.file, item.line, item.kind, concat(", ", item.lints), concat(", ", item.lints),
	])
}

deny contains msg if {
	some items in input.suppressions.crates
	some item in items
	item.kind == "allow"
	msg := sprintf("%s:%d: `#[allow(%s)]`. Why: an `allow` stays after the lint stops firing, so stale ones pile up and hide new problems. How to fix: use `#[expect(..., reason = \"...\")]`, which fails once it is no longer needed. A broad exception for tests goes in clippy.toml, such as `allow-unwrap-in-tests`.", [
		item.file, item.line, concat(", ", item.lints),
	])
}

# The count needs every file of the crate. A collection of single files
# (`scope: files`, after one edit) leaves it to the stop hook and CI.
counts_crates if object.get(input.suppressions, "scope", "crates") == "crates"

deny contains msg if {
	counts_crates
	some crate, items in input.suppressions.crates
	now := lints_off(items)
	allowed := object.get(baseline, crate, 0)
	now > allowed
	msg := sprintf("%s: %d suppressed lints, more than its baseline of %d. Why: each suppression turns a lint off, so the code it covers is checked less. How to fix: fix the code the lint points at instead. Never edit the baseline to pass. If the suppression is right, stop and say why in the pull request: only a person raises a baseline.", [
		crate, now, allowed,
	])
}

# Today's counts, for `harness.sh init`.
init_baseline := {crate: n |
	some crate, items in input.suppressions.crates
	n := lints_off(items)
	n > 0
}

# The baseline tightened, for `harness.sh tighten`: never raised, and a
# crate at 0 is dropped.
next_baseline := {crate: n |
	some crate, old in baseline
	n := min([old, object.get(init_baseline, crate, 0)])
	n > 0
}
