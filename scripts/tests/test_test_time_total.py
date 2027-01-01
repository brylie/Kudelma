"""Tests of scripts/test_time_total.py."""

import contextlib
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import test_time_total as total  # noqa: E402

# Twenty known tests of a job, from 1 to 20 seconds.
KNOWN = {f"crate::bin test_{n}": float(n) for n in range(1, 21)}


def on(machine, tests=None):
    """`tests` as a machine that takes `machine` times as long reports them."""
    return {name: seconds * machine for name, seconds in (tests or KNOWN).items()}


class TestRatio(unittest.TestCase):
    """A job's machine is measured by the tests that did not change."""

    def test_it_is_the_machines_speed(self):
        for machine in (0.7, 1.0, 4.1):
            self.assertAlmostEqual(total.ratio(on(machine), KNOWN), machine)

    def test_new_and_slower_tests_do_not_move_it(self):
        tests = on(2.0) | {"crate::bin new": 100.0, "crate::bin test_20": 400.0, "crate::bin test_19": 400.0}
        self.assertAlmostEqual(total.ratio(tests, KNOWN), 2.0)

    def test_too_few_known_tests_give_none(self):
        self.assertIsNone(total.ratio({}, KNOWN))
        self.assertIsNone(total.ratio({"crate::bin test_1": 1.0, "crate::bin new": 99.0}, KNOWN))


class TestScale(unittest.TestCase):
    """Jobs on different machines add up to the same total."""

    def test_two_shards_on_two_machines_add_up(self):
        half = {name: seconds for name, seconds in KNOWN.items() if seconds % 2}
        rest = {name: seconds for name, seconds in KNOWN.items() if not seconds % 2}
        jobs = [("app", on(4.0, half), 4.0), ("app", on(0.7, rest), 0.7)]
        scaled, unknown, remarks = total.on_one_scale(jobs, {"app": KNOWN})
        self.assertAlmostEqual(sum(scaled["app"].values()), sum(KNOWN.values()))
        self.assertEqual((unknown, remarks), (set(), []))

    def test_a_change_that_slows_every_test_is_remarked(self):
        _, _, remarks = total.on_one_scale([("heavy", on(3.0), 1.0)], {"heavy": KNOWN})
        self.assertEqual(len(remarks), 1)

    def test_a_group_with_no_reference_is_unknown(self):
        scaled, unknown, _ = total.on_one_scale([("new", KNOWN, None)], {"app": KNOWN})
        self.assertEqual((scaled, unknown), ({}, {"coverage"}))


class TestLimits(unittest.TestCase):
    """The limits come from limits.yaml, and a total over one is named."""

    def test_it_reads_both_or_none(self):
        self.assertEqual(total.limits_in("limits:\n  test_time: {heavy: 1600, coverage: 1900}\n"), {"heavy": 1600, "coverage": 1900})
        self.assertEqual(total.limits_in("limits:\n"), {})
        with self.assertRaises(SystemExit):
            total.limits_in("  test_time: {heavy: 1600}\n")

    def test_the_real_file_reads(self):
        total.limits_in(total.LIMITS.read_text())

    def test_only_a_known_total_over_its_limit_fails(self):
        scaled = {"heavy": {"a": 11.0}, "app": {"b": 6.0}, "rest": {"c": 6.0}}
        limits = {"heavy": 11, "coverage": 11}
        self.assertEqual(total.report(scaled, set(), [], limits, None)[1], ["coverage"])
        self.assertEqual(total.report(scaled, {"coverage"}, [], limits, None)[1], [])
        self.assertEqual(total.report(scaled, set(), [], {}, None)[1], [])

    def test_a_test_that_moved_to_another_job_is_not_new(self):
        new = total.added({"heavy": {"old": 1.0, "new": 2.0}}, {"app": {"old": 1.0}})
        self.assertEqual(new, [(2.0, "new")])


class TestRun(unittest.TestCase):
    """The script on a folder like the one CI downloads."""

    def run_on(self, folder, limit, parts=1, *options):
        """Writes the jobs into `folder` and runs the script: its exit code and report."""
        cases = "".join(f'<testcase classname="crate::bin" name="test_{n}" time="{2 * n}"/>' for n in range(1, 21))
        for name in ("coverage-shard-app-1", "module-sweeps"):
            report = folder / "shards" / name / "nextest" / "ci" / "junit.xml"
            report.parent.mkdir(parents=True, exist_ok=True)
            report.write_text(f"<testsuites><testsuite>{cases}</testsuite></testsuites>")
            (folder / "shards" / name / "machine-speed").write_text("2.00\n")
        (folder / "shards" / "coverage-shard-app-1" / "coverage-shards").write_text(f"{parts}\n")
        (folder / "limits.yaml").write_text(f"  test_time: {{heavy: {limit}, coverage: 999}}\n")
        (folder / "reference.json").write_text(json.dumps({"app": KNOWN, "heavy": KNOWN}))
        out = io.StringIO()
        with (
            mock.patch.object(total, "LIMITS", folder / "limits.yaml"),
            mock.patch.object(total, "REFERENCE", folder / "reference.json"),
            mock.patch.object(sys, "argv", ["x", str(folder / "shards"), *options]),
            mock.patch.dict("os.environ", {"GITHUB_STEP_SUMMARY": str(folder / "summary.md")}),
            contextlib.redirect_stdout(out),
        ):
            try:
                total.main()
            except SystemExit as stop:
                return stop.code, out.getvalue()
        return 0, out.getvalue()

    def test_a_total_over_the_limit_fails_the_run(self):
        with tempfile.TemporaryDirectory() as name:
            self.assertEqual(self.run_on(Path(name), 211)[0], 0)
            code, out = self.run_on(Path(name), 209)
            self.assertEqual(code, 1)
            self.assertIn("| Heavy audio tests | 20 | 210 s | 209 s |", out)
            self.assertIn("`heavy` tests are over their limit", (Path(name) / "summary.md").read_text())

    def test_a_missing_shard_is_not_judged(self):
        with tempfile.TemporaryDirectory() as name:
            code, out = self.run_on(Path(name), 999, 2)
            self.assertEqual(code, 0)
            self.assertIn("| Coverage tests | | not known | 999 s |", out)

    def test_a_refresh_keeps_the_unit(self):
        with tempfile.TemporaryDirectory() as name:
            self.assertEqual(self.run_on(Path(name), 999, 1, "--refresh")[0], 0)
            written = json.loads((Path(name) / "reference.json").read_text())
            self.assertEqual(written, {"app": KNOWN, "heavy": KNOWN})


if __name__ == "__main__":
    unittest.main()
