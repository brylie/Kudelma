"""Tests of scripts/test_time_limit.py."""

import subprocess
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import test_time_limit as limits  # noqa: E402


class TestTimeLimit(unittest.TestCase):
    """The limit follows the machine, between its two ends."""

    def test_an_ordinary_or_faster_machine_has_ten_seconds(self):
        for counted in (False, True):
            self.assertEqual(limits.limit(limits.ORDINARY[counted], counted), 10)
            self.assertEqual(limits.limit(0.1, counted), 10)

    def test_a_slower_machine_has_more_up_to_the_most(self):
        self.assertEqual(limits.limit(2 * limits.ORDINARY[True], True), 20)
        self.assertEqual(limits.limit(60.0, True), limits.MOST)

    def test_the_real_config_has_one_limit_of_ten_seconds(self):
        config = limits.CONFIG.read_text()
        self.assertIn('slow-timeout = { period = "10s"', config)
        changed = limits.with_limit(config, 23)
        self.assertEqual(changed, config.replace('period = "10s"', 'period = "23s"'))

    def test_a_config_without_a_limit_is_refused(self):
        with self.assertRaises(SystemExit):
            limits.with_limit("[profile.ci]\n", 10)

    def test_it_refuses_to_run_outside_ci(self):
        run = subprocess.run([sys.executable, limits.__file__], env={"PATH": ""}, capture_output=True, text=True)
        self.assertNotEqual(run.returncode, 0)
        self.assertIn("in CI only", run.stderr)


if __name__ == "__main__":
    unittest.main()
