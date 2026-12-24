# Tests for policy/suppressions.rego: each rule with a passing and a failing case.
package suppressions_test

import data.suppressions

item(kind, lints, reason) := {"file": "crates/a/src/lib.rs", "line": 3, "kind": kind, "lints": lints, "reason": reason}

deny_for(items, baseline) := r if {
	r := suppressions.deny with input as {"suppressions": {"crates": {"a": items}}}
		with data.suppression_baseline as baseline
}

test_expect_with_a_reason_within_the_baseline_passes if {
	count(deny_for([item("expect", ["dead_code"], "why")], {"a": 1})) == 0
}

test_no_reason_is_denied if {
	some msg in deny_for([item("expect", ["dead_code"], null)], {"a": 1})
	contains(msg, "gives no reason")
}

test_allow_is_denied if {
	some msg in deny_for([item("allow", ["dead_code"], "why")], {"a": 1})
	contains(msg, "use `#[expect")
}

test_more_lints_than_the_baseline_is_denied if {
	some msg in deny_for([item("expect", ["a", "b"], "why")], {"a": 1})
	contains(msg, "2 suppressed lints, more than its baseline of 1")
}

test_a_crate_with_no_baseline_may_have_none if {
	count(deny_for([item("expect", ["a"], "why")], {})) == 1
}

test_next_baseline_falls_and_drops_zero if {
	next := suppressions.next_baseline with input as {"suppressions": {"crates": {"a": [item("expect", ["x"], "y")], "c": [item("expect", ["x", "y", "z"], "w")]}}}
		with data.suppression_baseline as {"a": 3, "b": 2, "c": 1}
	next == {"a": 1, "c": 1}
}

test_one_file_is_not_counted_against_the_baseline if {
	result := suppressions.deny with input as {"suppressions": {"scope": "files", "crates": {"a": [item("expect", ["x", "y"], "why")]}}}
		with data.suppression_baseline as {"a": 1}
	count(result) == 0
}

test_one_file_still_needs_a_reason if {
	result := suppressions.deny with input as {"suppressions": {"scope": "files", "crates": {"a": [item("expect", ["x"], null)]}}}
		with data.suppression_baseline as {"a": 5}
	count(result) == 1
}
