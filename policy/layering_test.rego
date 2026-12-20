# Tests for policy/layering.rego: each rule with a passing and a failing case.
package layering_test

import data.layering

layers := {
	"ui": ["loom-ui"],
	"engine": ["loom-core"],
	"portable": {"loom-core": ["loom-rt"]},
}

deny_for(crates) := r if {
	r := layering.deny with input as {"crates": crates} with data.layers as layers
}

deps(normal, dev) := {"normal": normal, "build": [], "dev": dev}

test_allowed_dependencies_pass if {
	count(deny_for({"loom-core": deps(["loom-rt"], ["loom-ui"])})) == 0
}

test_engine_on_ui_is_denied if {
	some msg in deny_for({"loom-core": deps(["loom-rt", "loom-ui"], [])})
	contains(msg, "loom-core depends on loom-ui")
}

test_new_portable_dependency_is_denied if {
	some msg in deny_for({"loom-core": deps(["loom-rt", "parking_lot"], [])})
	contains(msg, "now depends on parking_lot")
}

test_other_crates_may_add_dependencies if {
	count(deny_for({"loom-app": deps(["loom-ui", "anything"], [])})) == 0
}
