#!/usr/bin/env python3
"""Adds up the time of every test in a CI run, and checks it against a limit.

    test_time_total.py SHARDS [--main MAIN.json] [--save NOW.json]
    test_time_total.py SHARDS --refresh

SHARDS is the folder that CI's Coverage job downloads: one folder for each test job, with
its junit.xml. The total is in seconds of an ordinary runner, for two kinds of job: `heavy`
(Heavy audio tests) and `coverage` (all Coverage tests shards). The limits are
`test_time` in .config/harness/limits.yaml. Without one, it only reports.

`--main` is what `--save` wrote in the last run on main. With it, the report lists the tests that
main does not have. `--refresh` writes the reference again from this run, in the same unit.

How: GitHub gives a job one of several processors, and the slowest takes four times as
long as the fastest. So the reference (.config/harness/test-time-baseline.json) holds how
long the larger tests took, and each job is compared with it over the tests both have. The
middle ratio, weighted by time, is that machine's speed. Tests that were added or changed
do not move the middle one until they are half of the job. A change that slows every test
does look like a slow machine, so the ratio is also compared with the small program that
test_time_limit.py times.
"""

import argparse
import json
import os
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REFERENCE = ROOT / ".config" / "harness" / "test-time-baseline.json"
LIMITS = ROOT / ".config" / "harness" / "limits.yaml"

# The reference holds the tests that take this long or longer, in seconds. Shorter ones
# are mostly the start of a process, and say little about the machine.
SHORTEST = 0.2
# The part of a job's time that the reference must know for the ratio to count.
KNOWN = 0.3
# How far the ratio and the small program may differ, as a factor, before the report says so.
APART = 2.0


def kind(group):
    """The limit that a group of jobs counts toward."""
    return "heavy" if group == "heavy" else "coverage"


def tests_of(path):
    """Every test of a junit.xml with its time, as `{"binary test": seconds}`."""
    return {f"{case.get('classname')} {case.get('name')}": float(case.get("time", 0)) for case in ET.parse(path).iter("testcase")}


def read_jobs(shards):
    """The jobs in `shards` as `(group, tests, speed)`, and the kinds with a job missing.

    `speed` is what test_time_limit.py measured, as a multiple of an ordinary runner, or None.
    """
    jobs, counts = [], set()
    for folder in sorted(Path(shards).iterdir()):
        shard = re.fullmatch(r"coverage-shard-(.+)-\d+", folder.name)
        if not shard and folder.name != "module-sweeps":
            continue
        counts.update(path.read_text().strip() for path in folder.rglob("coverage-shards"))
        speed = next((float(path.read_text()) for path in folder.rglob("machine-speed")), None)
        for report in folder.rglob("junit.xml"):
            jobs.append((shard[1] if shard else "heavy", tests_of(report), speed))
    covered = sum(kind(group) == "coverage" for group, _, _ in jobs)
    missing = set() if any(group == "heavy" for group, _, _ in jobs) else {"heavy"}
    if counts != {str(covered)}:
        missing.add("coverage")
    return jobs, missing


def ratio(tests, reference):
    """How many times as long this job's machine takes, or None if too few tests are known."""
    pairs = sorted((tests[name] / known, known) for name, known in reference.items() if name in tests)
    weight = sum(known for _, known in pairs)
    if not pairs or sum(tests[name] for name in reference if name in tests) < KNOWN * sum(tests.values()):
        return None
    passed = 0.0
    for each, known in pairs:
        passed += known
        if passed >= weight / 2:
            return each
    return None


def limits_in(text):
    """The `test_time` limits in limits.yaml, as `{kind: seconds}`. Empty without the line."""
    line = re.search(r"(?m)^\s*test_time:\s*\{([^}]*)\}", text)
    if not line:
        return {}
    found = {name: float(value) for name, value in re.findall(r"(\w+):\s*([\d.]+)", line[1])}
    if set(found) != {"heavy", "coverage"}:
        raise SystemExit(f"{LIMITS}: test_time needs heavy and coverage, and has {sorted(found)}")
    return found


def on_one_scale(jobs, reference):
    """Each group's tests in seconds of an ordinary runner, the kinds that cannot be
    measured, and the remarks."""
    scaled, unknown, remarks = {}, set(), []
    for group, tests, speed in jobs:
        slower = ratio(tests, reference.get(group, {}))
        if not slower:
            unknown.add(kind(group))
            remarks.append(f"Too few tests of a `{group}` job are in the reference, so its total is not known. Refresh it.")
            continue
        if speed and not 1 / APART <= slower / speed <= APART:
            remarks.append(
                f"The tests of a `{group}` job took {slower:.1f} times as long as the reference, but its machine "
                f"is {speed:.1f} times as slow as an ordinary one. A change may have made every test slower or faster."
            )
        scaled.setdefault(group, {}).update({name: seconds / slower for name, seconds in tests.items()})
    return scaled, unknown, remarks


def refreshed(scaled):
    """The reference from a run that is on one scale already."""
    return {
        group: {name: round(seconds, 2) for name, seconds in sorted(tests.items()) if seconds >= SHORTEST}
        for group, tests in sorted(scaled.items())
    }


def added(scaled, main):
    """The tests that main does not have, the longest first, as `(seconds, name)`.

    A test that moved to another job is not new.
    """
    known = {name for tests in main.values() for name in tests}
    return sorted(((seconds, name) for tests in scaled.values() for name, seconds in tests.items() if name not in known), reverse=True)


def report(scaled, unknown, remarks, limits, main):
    """The report's lines, and the kinds over their limit."""
    lines, over = ["## Test time", "", "| Jobs | Tests | Total | Limit |", "|---|---|---|---|"], []
    for each, title in (("heavy", "Heavy audio tests"), ("coverage", "Coverage tests")):
        times = [seconds for group, tests in scaled.items() if kind(group) == each for seconds in tests.values()]
        limit = limits.get(each)
        shown = f"{limit:.0f} s" if limit else "none yet"
        if each in unknown:
            lines.append(f"| {title} | | not known | {shown} |")
            continue
        lines.append(f"| {title} | {len(times):,} | {sum(times):,.0f} s | {shown} |")
        if limit and sum(times) > limit:
            over.append(each)
    lines += ["", "In seconds of an ordinary runner, added up over tests that run side by side."]
    if main:
        new = added(scaled, main)
        lines += ["", f"**Tests that main does not have:** {len(new)}, {sum(seconds for seconds, _ in new):.1f} s in all."]
        lines += [f"- {seconds:.1f} s `{name}`" for seconds, name in new[:10] if seconds >= 0.1]
    else:
        lines += ["", "There are no times from main to compare with."]
    lines += [line for remark in remarks for line in ("", remark)]
    for each in over:
        lines += [
            "",
            f"**The `{each}` tests are over their limit.** Make the new or changed tests do less, or take out others that "
            "prove the same (CONTRIBUTING.md, Test speed and health). Only the maintainer raises the limit.",
        ]
    return lines, over


def main():
    """Reads the run, reports, and fails when a total is over its limit."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("shards", type=Path)
    parser.add_argument("--main", type=Path)
    parser.add_argument("--save", type=Path)
    parser.add_argument("--refresh", action="store_true")
    options = parser.parse_args()

    jobs, missing = read_jobs(options.shards)
    scaled, unknown, remarks = on_one_scale(jobs, json.loads(REFERENCE.read_text()))
    if options.refresh:
        if missing or unknown:
            raise SystemExit(f"This run has no full times for: {sorted(missing | unknown)}")
        REFERENCE.write_text(json.dumps(refreshed(scaled), indent=1) + "\n")
        return
    remarks += [f"A `{each}` job has no test report, so the total is not known." for each in sorted(missing)]
    unknown |= missing
    before = json.loads(options.main.read_text()) if options.main and options.main.exists() else None
    lines, over = report(scaled, unknown, remarks, limits_in(LIMITS.read_text()), before)
    print("\n".join(lines))
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a") as out:
            out.write("\n".join(lines) + "\n")
    if options.save and not unknown:
        options.save.parent.mkdir(parents=True, exist_ok=True)
        options.save.write_text(json.dumps(scaled))
    sys.exit(1 if over else 0)


if __name__ == "__main__":
    main()
