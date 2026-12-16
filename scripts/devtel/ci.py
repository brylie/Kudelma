"""GitHub Actions runs as OpenTelemetry spans, for devtel (docs/dev/devtel.md).

`devtel.py ci-import` calls `import_runs`. It reads the CI workflow's runs
through `gh`, turns each finished attempt into one trace (run, jobs, steps,
test builds, test runs, and slow tests), and appends it to the spool. Only
that command reaches the network: no hook and no reader does.

Every ID is derived from GitHub's own IDs, so importing a run twice gives
the same spans, and the archive keeps one of each.

Standard library only, and Python 3.9 compatible, like devtel.py.
"""

import concurrent.futures
import datetime
import hashlib
import itertools
import json
import re
import subprocess

WORKFLOW = "ci.yml"
# Tests shorter than this get no span of their own: a run has over ten
# thousand tests, and the short ones do not decide its time.
SLOW_TEST_SECONDS = 10.0
# Runs read at the same time.
WORKERS = 8
BATCH = 40
# The import stops when fewer requests than this are left in the hour.
RESERVE = 1500

ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
CONTROL = re.compile(r"[\x00-\x1f\x7f-\x9f]")
SHARD = re.compile(r" \((?:\w+ )?\d+/\d+\)$")
# The jobs whose logs hold nextest's output. "Coverage" ran the tests itself
# before they were split into shards; today it only merges reports.
TEST_JOB = re.compile(r"^(Coverage tests|Module sweeps|Test \(|Test$|Tests)")
STAMP = re.compile(r"^\ufeff?(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)\.(\d+)Z (.*)$")
# Two or more spaces after the colon: the log also echoes the command that
# greps for this line.
CPU = re.compile(r"^Model name:\s{2,}(.+?)\s*$")
BUILT = re.compile(r"^\s*Finished `[^`]*` profile .* in (?:(\d+)h )?(?:(\d+)m )?([\d.]+)s")
STARTING = re.compile(r"^\s*Starting (\d+) tests? across (\d+) (?:binary|binaries)\b")
SUMMARY = re.compile(r"^\s*Summary \[\s*([\d.]+)s\] (\d+)(?:/\d+)? tests? run:(.*)$")
FAILED = re.compile(r"(\d+) (?:failed|timed out)")
RESULT = re.compile(r"^\s*(PASS|FAIL|TIMEOUT|FLAKY \d+/\d+)\s+\[\s*([\d.]+)s\](?: \(\s*\d+/\d+\))? (\S+) (\S+)")
# GitHub's conclusions, as the semantic conventions name a pipeline result.
RESULTS = {"cancelled": "cancellation", "skipped": "skip", "timed_out": "timeout", "startup_failure": "error"}


class Gone(Exception):
    """GitHub no longer has this log (it keeps them for 90 days)."""


class RateLimited(Exception):
    """The hourly limit of GitHub's API is used up."""


def gh_api(path):
    """The body of one GitHub API call, through `gh`."""
    # gh 2.98 and later refuse to print escape sequences unless told to;
    # older versions have no such flag.
    error = ""
    for extra in (["--allow-escape-sequences"], []):
        result = subprocess.run(["gh", "api"] + extra + [path], capture_output=True)
        if result.returncode == 0:
            return result.stdout.decode("utf-8", "replace")
        error = result.stderr.decode("utf-8", "replace").strip()
        if "unknown flag" not in error:
            break
    if "rate limit" in error.lower():
        raise RateLimited(error)
    if re.search(r"HTTP (404|410)", error):
        raise Gone(error)
    raise RuntimeError(error or "gh api failed")


def clean(text):
    """A name from GitHub without control characters, which could change the terminal."""
    return CONTROL.sub("", text or "")


def nanos(text):
    """A GitHub timestamp in nanoseconds, or None."""
    if not text or text.startswith("0001"):
        return None
    moment = datetime.datetime.strptime(text[:19], "%Y-%m-%dT%H:%M:%S")
    return int(moment.replace(tzinfo=datetime.timezone.utc).timestamp()) * 10**9


def result_name(conclusion):
    """A GitHub conclusion as a semantic convention result."""
    return RESULTS.get(conclusion or "", conclusion or "")


def make_id(text, chars=16):
    """A stable ID from a name."""
    return hashlib.md5(text.encode("utf-8")).hexdigest()[:chars]


def run_key(repo, run_id, attempt):
    """The name every ID of one attempt of a run is derived from."""
    return "ci:%s:%s:%s" % (repo, run_id, attempt)


def parse_log(text):
    """What a job's log says about its tests: (processor, list of test runs).

    Each test run has its build (end and seconds), its start, its end, its
    counts, and its slow tests. A run the log does not finish (a cancelled
    job) is left out.
    """
    cpu, runs, build, current = "", [], None, None
    for raw in text.splitlines():
        stamp = STAMP.match(raw)
        if not stamp:
            continue
        line = ANSI.sub("", stamp.group(3))
        now = nanos(stamp.group(1)) + int(stamp.group(2)[:9].ljust(9, "0"))
        if not cpu and (found := CPU.match(line)):
            cpu = clean(found.group(1))
        elif found := BUILT.match(line):
            hours, minutes, seconds = found.groups()
            build = (now, int(hours or 0) * 3600 + int(minutes or 0) * 60 + float(seconds))
        elif found := STARTING.match(line):
            current = {"build": build, "start": now, "binaries": int(found.group(2)), "slow": []}
            build = None
        elif current is None:
            continue
        elif found := SUMMARY.match(line):
            failed = sum(int(count) for count in FAILED.findall(found.group(3)))
            current.update(end=now, seconds=float(found.group(1)), tests=int(found.group(2)), failed=failed)
            runs.append(current)
            # nextest prints each failure again after the summary.
            current = None
        elif (found := RESULT.match(line)) and float(found.group(2)) >= SLOW_TEST_SECONDS:
            status, seconds, binary, name = found.groups()
            current["slow"].append({
                "end": now, "seconds": float(seconds), "status": status.split()[0],
                "binary": clean(binary), "test": clean(name),
            })
    return cpu, runs


def test_jobs(jobs):
    """The jobs whose logs hold test times."""
    found = [job for job in jobs if TEST_JOB.match(job["name"])]
    if not any(job["name"].startswith("Coverage tests") for job in jobs):
        found += [job for job in jobs if job["name"] == "Coverage"]
    return [job for job in found if job.get("conclusion") not in ("skipped", "cancelled")]


def spans_of(make_span, repo, run, jobs, logs):
    """The spans of one finished attempt: run, jobs, steps, and tests.

    `make_span` is devtel.span. `logs` maps a job ID to its log text.
    """
    key = run_key(repo, run["id"], run["run_attempt"])
    trace, root = make_id(key, 32), make_id(key + ":run")
    again = run["run_attempt"] > 1
    created = nanos(run["run_started_at"] if again else run["created_at"])
    spans, ends, partial = [], [], False
    for job in jobs:
        start, end = nanos(job.get("started_at")), nanos(job.get("completed_at"))
        # A skipped job never ran: GitHub gives it an end before its start.
        if job.get("conclusion") == "skipped" or start is None or end is None or end < start:
            continue
        # "Re-run failed jobs" lists the jobs it kept, with their old times.
        if again and start < created:
            partial = True
            continue
        ends.append(end)
        name = clean(job["name"])
        job_key = "%s:job:%s" % (key, job["id"])
        job_span = make_id(job_key)
        cpu, runs = parse_log(logs.get(job["id"], ""))
        queued = nanos(job.get("created_at"))
        spans.append(make_span(trace, job_span, root, name, start, end, {
            "loom.ci.kind": "job",
            "loom.ci.job": SHARD.sub("", name),
            "cicd.pipeline.task.name": name,
            "cicd.pipeline.task.run.id": str(job["id"]),
            "cicd.pipeline.task.run.result": result_name(job.get("conclusion")),
            "loom.ci.queue_ms": max(0, start - queued) // 10**6 if queued else None,
            "loom.ci.runner": ",".join(clean(label) for label in job.get("labels") or []),
            "loom.ci.cpu": cpu,
        }, job.get("conclusion") in ("failure", "timed_out")))
        for step in job.get("steps") or []:
            step_start, step_end = nanos(step.get("started_at")), nanos(step.get("completed_at"))
            # GitHub times steps in whole seconds. One of 0 s says nothing.
            if step_start is None or step_end is None or step_end <= step_start:
                continue
            spans.append(make_span(
                trace, make_id("%s:step:%s" % (job_key, step["number"])), job_span, clean(step["name"]),
                step_start, step_end,
                {"loom.ci.kind": "step", "cicd.pipeline.task.run.result": result_name(step.get("conclusion"))},
                step.get("conclusion") == "failure",
            ))
        for number, tests in enumerate(runs):
            tests_key = "%s:tests:%d" % (job_key, number)
            if tests["build"]:
                built, seconds = tests["build"]
                spans.append(make_span(trace, make_id(tests_key + ":build"), job_span, "test build",
                                       built - int(seconds * 1e9), built, {"loom.ci.kind": "test build"}))
            spans.append(make_span(
                trace, make_id(tests_key), job_span, "test run", tests["end"] - int(tests["seconds"] * 1e9), tests["end"],
                {"loom.ci.kind": "test run", "loom.ci.tests": tests["tests"], "loom.ci.tests_failed": tests["failed"],
                 "loom.ci.binaries": tests["binaries"]},
                tests["failed"] > 0,
            ))
            for slow in tests["slow"]:
                spans.append(make_span(
                    trace, make_id("%s:%s:%s:%d" % (tests_key, slow["binary"], slow["test"], slow["end"])),
                    make_id(tests_key), slow["test"], slow["end"] - int(slow["seconds"] * 1e9), slow["end"],
                    {"loom.ci.kind": "test", "loom.ci.test_binary": slow["binary"],
                     "test.case.name": slow["test"],
                     "test.case.result.status": "fail" if slow["status"] in ("FAIL", "TIMEOUT") else "pass"},
                    slow["status"] in ("FAIL", "TIMEOUT"),
                ))
    numbers = [str(pull["number"]) for pull in run.get("pull_requests") or []]
    # A run cancelled while it waited has no job that ran.
    end = max(ends) if ends else max(created, nanos(run["updated_at"]) or created)
    spans.insert(0, make_span(trace, root, None, "CI run", created, end, {
        "loom.ci.kind": "run",
        "cicd.pipeline.name": clean(run.get("name") or "CI"),
        "cicd.pipeline.run.id": str(run["id"]),
        "cicd.pipeline.run.url.full": clean(run.get("html_url")),
        "cicd.pipeline.result": result_name(run.get("conclusion")),
        "loom.ci.attempt": run["run_attempt"],
        # Only some jobs ran again, so this attempt's time is not a whole run's.
        "loom.ci.partial": partial,
        "loom.ci.event": clean(run.get("event")),
        "vcs.ref.head.name": clean(run.get("head_branch")),
        "vcs.ref.head.revision": clean(run.get("head_sha")),
        "vcs.change.id": numbers[0] if len(numbers) == 1 else None,
    }, run.get("conclusion") == "failure"))
    return spans


def list_runs(repo, days, api):
    """Every finished run of the CI workflow created in the last `days` days, newest first.

    One query per day: GitHub returns at most 1000 runs for a query.
    """
    today = datetime.datetime.now(datetime.timezone.utc).date()
    for back in range(days):
        day, page = today - datetime.timedelta(days=back), 1
        while True:
            runs = json.loads(api("repos/%s/actions/workflows/%s/runs?per_page=100&page=%d&created=%s"
                                  % (repo, WORKFLOW, page, day.isoformat())))["workflow_runs"]
            for run in runs:
                if run["status"] == "completed":
                    yield run
            if len(runs) < 100:
                break
            page += 1


def read_attempt(make_span, repo, run, attempt, api):
    """Fetch one attempt of a run, its jobs, and its test logs, as spans.

    A log GitHub has deleted leaves the test times out. Any other failure
    raises, so the attempt is not stored half read: the next import, which
    skips what is stored, reads it again.
    """
    base = "repos/%s/actions/runs/%s/attempts/%d" % (repo, run["id"], attempt)
    if attempt != run["run_attempt"]:
        run = json.loads(api(base))
    jobs, page = [], 1
    while True:
        found = json.loads(api("%s/jobs?per_page=100&page=%d" % (base, page)))["jobs"]
        jobs += found
        if len(found) < 100:
            break
        page += 1
    logs = {}
    for job in test_jobs(jobs):
        try:
            logs[job["id"]] = api("repos/%s/actions/jobs/%s/logs" % (repo, job["id"]))
        except Gone:
            pass
    return spans_of(make_span, repo, run, jobs, logs)


def requests_left(api):
    """How many requests GitHub allows before the hour ends. Asking costs none."""
    return json.loads(api("rate_limit"))["resources"]["core"]["remaining"]


def import_runs(make_span, repo, days, known, write, api=gh_api):
    """Read every attempt the archive does not have, and `write` its spans.

    `known` holds (run ID, attempt) pairs. Returns (attempts written,
    attempts that failed to read, whether the request limit stopped it). It
    works in batches, and stops before it uses up the limit: every agent and
    person signed in to the same account shares it.
    """
    written, failed = 0, 0
    attempts = (
        (run, attempt)
        for run in list_runs(repo, days, api)
        for attempt in range(1, run["run_attempt"] + 1)
        if (str(run["id"]), attempt) not in known
    )
    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        try:
            while True:
                if requests_left(api) < RESERVE:
                    return written, failed, True
                try:
                    batch = list(itertools.islice(attempts, BATCH))
                except (RuntimeError, Gone, ValueError, KeyError):
                    # The list of runs could not be read. What is written
                    # stays, and the next import lists the rest.
                    return written, failed + 1, False
                if not batch:
                    return written, failed, False
                waiting = [pool.submit(read_attempt, make_span, repo, run, attempt, api) for run, attempt in batch]
                limited = False
                for task in concurrent.futures.as_completed(waiting):
                    try:
                        write(task.result())
                        written += 1
                    except RateLimited:
                        limited = True
                    except (RuntimeError, Gone, ValueError, KeyError):
                        failed += 1
                if limited:
                    return written, failed, True
        except RateLimited:
            return written, failed, True
