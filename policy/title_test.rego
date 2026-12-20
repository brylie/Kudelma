# Tests for policy/title.rego: each rule with a passing and a failing case.
package title_test

import data.title

limits := {
	"types": ["feat", "fix", "docs", "perf", "ci"],
	"labels": {"feat": "feat", "fix": "fix", "docs": "docs", "perf": "perf"},
	"breaking_label": "breaking",
}

pr(t, body) := {"pr": {"title": t, "body": body, "base": "main", "labels": []}}

deny(t) := r if {
	r := title.deny with input as pr(t, "") with data.limits.title as limits
}

labels(t, body) := r if {
	r := title.labels with input as pr(t, body) with data.limits.title as limits
}

test_a_plain_title_passes if {
	count(deny("fix: keep focus on the knob")) == 0
}

test_a_scope_and_a_break_pass if {
	count(deny("feat(app)!: new patch format")) == 0
}

test_no_type_is_denied_with_an_example if {
	some msg in deny("Keep focus on the knob")
	contains(msg, `"feat: Keep focus on the knob"`)
}

test_a_capital_type_suggests_the_lower_case if {
	some msg in deny("Fix: keep focus")
	contains(msg, `"fix: keep focus"`)
}

test_an_unknown_type_is_denied if {
	some msg in deny("wip: half done")
	contains(msg, "`wip` is not one of ours")
}

test_no_space_after_the_colon_is_denied if {
	count(deny("fix:keep focus")) == 1
}

test_the_type_gives_its_label if {
	labels("perf(dsp): faster filter", "") == {"perf"}
}

test_a_type_with_no_label_gives_none if {
	labels("ci: cache the build", "") == set()
}

test_a_bang_or_a_footer_marks_a_break if {
	labels("feat!: drop v0 patches", "") == {"feat", "breaking"}
	labels("fix: rename a port", "Text.\n\nBREAKING CHANGE: the port is now `in`.") == {"fix", "breaking"}
}

test_no_pull_request_means_no_finding if {
	r := title.deny with input as {} with data.limits.title as limits
	count(r) == 0
}
