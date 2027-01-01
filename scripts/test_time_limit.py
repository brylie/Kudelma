#!/usr/bin/env python3
"""Sets CI's time limits for a test by the speed of the machine.

    test_time_limit.py [--counted]

Times a small program with a loop like an audio filter, and writes the period in
.config/nextest.toml. A test is marked SLOW after one period and stopped after two: five
and ten seconds on an ordinary runner, and more on one that is measured to be slower, up
to MOST for each period. `--counted` builds the program with line counts, for
the jobs that measure coverage.

Why: GitHub gives a job one of several processors. Without line counts the slowest takes
about 1.6 times as long as an ordinary one. With them it takes 3 to 4 times as long, since
some processors take much longer to add to a count in a loop. With one fixed limit, the
same test would pass in one run and fail in the next.

It changes a tracked file, so it runs in CI only.
"""

import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

CONFIG = Path(__file__).resolve().parent.parent / ".config" / "nextest.toml"

# How many times as long this machine takes as an ordinary one, for test_time_total.py.
SPEED = CONFIG.parent.parent / "target" / "machine-speed"

# The period on an ordinary runner, and the longest one, in seconds. A test may take two.
PERIOD = 5
MOST = 18

# How long the program takes on an ordinary runner (AMD EPYC 7763), without and with line
# counts, in seconds. Measured on 31 December 2026.
ORDINARY = {False: 0.39, True: 0.43}

PROGRAM = """
#[inline(never)]
fn filter(x: &mut [f32], a: f32) -> f32 {
    let (mut s, mut t) = (0.0f32, 0.0f32);
    for v in x.iter_mut() {
        let high = if s > 2.0 { *v - 2.0 } else { *v - s };
        t += a * high;
        s += a * t;
        if s.abs() < 1e-20 { s = 0.0; }
        *v = if *v > 0.0 { s } else { t };
    }
    s
}
fn main() {
    let mut x: Vec<f32> = (0..4096).map(|i| (i as f32 * 0.37).sin()).collect();
    let mut sum = 0.0;
    for k in 0..15_000 {
        sum += filter(&mut x, 0.01 + (k % 7) as f32 * 0.01);
        for (i, v) in x.iter_mut().enumerate() { *v = *v * 0.5 + (i & 7) as f32 * 0.1 - 0.3; }
    }
    println!("{sum}");
}
"""


def measured(counted):
    """How long the program takes here: the shortest of three runs, in seconds."""
    with tempfile.TemporaryDirectory() as folder:
        source, program = Path(folder, "probe.rs"), Path(folder, "probe")
        source.write_text(PROGRAM)
        counts = ["-Cinstrument-coverage"] if counted else []
        subprocess.run(["rustc", "-O", *counts, source, "-o", program], check=True)
        env = {**os.environ, "LLVM_PROFILE_FILE": str(Path(folder, "probe.profraw"))}
        times = []
        for _ in range(3):
            start = time.perf_counter()
            subprocess.run([program], check=True, env=env, stdout=subprocess.DEVNULL)
            times.append(time.perf_counter() - start)
        return min(times)


def period(seconds, counted):
    """The period for a machine that takes `seconds` for the program, in whole seconds."""
    return min(max(round(PERIOD * seconds / ORDINARY[counted]), PERIOD), MOST)


def with_period(config, seconds):
    """`config` with its one period set to `seconds`."""
    text, changed = re.subn(r'(?m)^(slow-timeout = \{ period = )"\d+s"', rf'\g<1>"{seconds}s"', config)
    if changed != 1:
        raise SystemExit(f"{CONFIG}: found {changed} time limits, not 1")
    return text


def main():
    """Measures, writes the limit, and says both."""
    if os.environ.get("GITHUB_ACTIONS") != "true":
        raise SystemExit("This changes .config/nextest.toml, so it runs in CI only.")
    counted = "--counted" in sys.argv[1:]
    seconds = measured(counted)
    now = period(seconds, counted)
    CONFIG.write_text(with_period(CONFIG.read_text(), now))
    SPEED.parent.mkdir(exist_ok=True)
    SPEED.write_text(f"{seconds / ORDINARY[counted]:.2f}\n")
    print(f"This machine took {seconds:.2f} s where an ordinary one takes {ORDINARY[counted]} s.")
    print(f"Here a test is slow after {now} s, and may take {2 * now} s.")


if __name__ == "__main__":
    main()
