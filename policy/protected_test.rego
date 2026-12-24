# Tests for policy/protected.rego: each rule with a passing and a failing case.
package protected_test

import data.protected

patterns := ["clippy.toml", "policy/**", ".config/harness/**"]

warn_for(diff, extra) := r if {
	r := protected.warn with input as object.union({"diff": {"files": diff}, "protected": {"lint_changes": [], "baselines": {}}}, extra)
		with data.limits.protected as patterns
}

change(path) := {"path": path, "added": 1, "deleted": 0, "binary": false}

test_ordinary_change_passes if {
	count(warn_for([change("crates/a/src/lib.rs")], {})) == 0
}

test_protected_file_warns if {
	some msg in warn_for([change("policy/sizes.rego")], {})
	contains(msg, "policy/sizes.rego is a protected file")
}

test_lint_section_change_warns if {
	some msg in warn_for([], {"protected": {"lint_changes": ["Cargo.toml"], "baselines": {}}})
	contains(msg, "changes lint levels")
}

test_falling_baseline_is_quiet if {
	baselines := {"suppression_baseline": {"old": {"a": 3}, "new": {"a": 2}}}
	count(warn_for([change(".config/harness/suppression-baseline.json")], {"protected": {"lint_changes": [], "baselines": baselines}})) == 0
}

test_rising_baseline_warns if {
	baselines := {"size_baseline": {"old": {"file_lines": {"x.rs": 10}}, "new": {"file_lines": {"x.rs": 11}}}}
	some msg in warn_for([], {"protected": {"lint_changes": [], "baselines": baselines}})
	contains(msg, "RAISED")
}

test_new_baseline_entry_warns if {
	baselines := {"suppression_baseline": {"old": {"a": 3}, "new": {"a": 3, "b": 1}}}
	some msg in warn_for([], {"protected": {"lint_changes": [], "baselines": baselines}})
	contains(msg, "RAISED")
}

test_new_baseline_file_warns_once if {
	baselines := {"size_baseline": {"old": {}, "new": {"file_lines": {"x.rs": 10, "y.rs": 20}}}}
	count(warn_for([], {"protected": {"lint_changes": [], "baselines": baselines}})) == 1
}
