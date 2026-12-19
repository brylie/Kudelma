# Tests for policy/footprint.rego: each rule with a passing and a failing case.
package footprint_test

import data.footprint

limits := {
	"warn": 500, "warn_files": 5, "fail": 1000, "fail_files": 10,
	"override": "large-ok", "exclude": ["**.md", "Cargo.lock"],
}

change(path, n) := {"path": path, "added": n, "deleted": 0, "binary": false}

run(files, rule, pr) := r if {
	r := footprint[rule] with input as {"diff": {"files": files}, "pr": pr} with data.limits.footprint as limits
}

main_pr := {"base": "main", "labels": []}

many(n) := [change(sprintf("crates/a/src/f%d.rs", [i]), 1) | some i in numbers.range(1, n)]

test_small_change_passes if {
	count(run([change("crates/a/src/lib.rs", 500)], "warn", main_pr)) == 0
	count(run([change("crates/a/src/lib.rs", 500)], "deny", main_pr)) == 0
}

test_over_warn_lines_warns if {
	some msg in run([change("crates/a/src/lib.rs", 501)], "warn", main_pr)
	contains(msg, "stands alone")
}

test_over_warn_files_warns if {
	count(run(many(6), "warn", main_pr)) == 1
}

test_docs_and_lock_files_do_not_count if {
	count(run([change("docs/a.md", 5000), change("Cargo.lock", 900), change("crates/a/src/lib.rs", 10)], "warn", main_pr)) == 0
}

test_over_fail_denies_and_does_not_also_warn if {
	count(run([change("crates/a/src/lib.rs", 1001)], "deny", main_pr)) == 1
	count(run([change("crates/a/src/lib.rs", 1001)], "warn", main_pr)) == 0
	count(run(many(11), "deny", main_pr)) == 1
}

test_the_override_label_passes if {
	count(run([change("crates/a/src/lib.rs", 5000)], "deny", {"base": "main", "labels": ["large-ok"]})) == 0
}

test_a_stack_warns if {
	some msg in run([change("crates/a/src/lib.rs", 1)], "warn", {"base": "claude/below", "labels": []})
	contains(msg, "not main")
}

test_without_a_pull_request_the_fail_level_only_warns if {
	files := [change("crates/a/src/lib.rs", 2000)]
	count(footprint.deny) == 0 with input as {"diff": {"files": files}} with data.limits.footprint as limits
	count(footprint.warn) == 1 with input as {"diff": {"files": files}} with data.limits.footprint as limits
}
