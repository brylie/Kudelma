# Which crate may depend on which (docs/dev/architecture.md#crates,
# docs/dev/quality-harness.md).
#
# Input: the crates collector (scripts/collect/crates.sh).
# Data: layering (.config/harness/layering.yaml).
#
# - deny: an engine crate depends on a UI crate.
# - deny: a portable crate gains a dependency its list does not name.
#
# Dev-dependencies are left out: tests may use what the crate may not.
package layering

layers := data.layers

uses(deps) := {name | some kind in ["normal", "build"]; some name in deps[kind]}

deny contains msg if {
	some crate, deps in input.crates
	crate in layers.engine
	some dep in uses(deps)
	dep in layers.ui
	msg := sprintf("%s depends on %s. Why: the engine crates never depend on the UI crates, so the engine runs in a plugin, the command line, and the web page with no UI (AGENTS.md, Crates in docs/dev/architecture.md). How to fix: move what the engine needs out of %s into an engine crate, or pass it in from the app.", [
		crate, dep, dep,
	])
}

deny contains msg if {
	some crate, deps in input.crates
	allowed := layers.portable[crate]
	some dep in uses(deps)
	not dep in allowed
	msg := sprintf("%s, a portable crate, now depends on %s. Why: a portable crate must build for WebAssembly with no threads, files, or clocks (hard rule 6), and every dependency must have a permissive licence (ADR-0006). How to fix: do without it, or stop and ask: a person checks it and adds it to .config/harness/layering.yaml.", [
		crate, dep,
	])
}
