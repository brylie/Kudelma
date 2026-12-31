#!/usr/bin/env python3
"""Cargo's RUSTC_WORKSPACE_WRAPPER for the coverage builds.

    coverage_rustc.py RUSTC ARGUMENTS...

`cargo llvm-cov` counts the lines of every workspace crate that it builds. This leaves
out the crates that KUDELMA_COVERAGE_PLAIN names (by crate name, with underscores,
between spaces), so their code runs at full speed.

Why: counting makes code that plays sound 10 to 20 times slower. The app's tests play
sound through the engine, whose lines the shards of the engine's own tests count.

It is no shell script, as the `sh` of Debian and Ubuntu drops a variable with a hyphen
in its name, and Cargo sets CARGO_BIN_EXE_kudelma-app.
"""

import os
import sys


def without_coverage(arguments):
    """`arguments` with no `-C instrument-coverage`, in either spelling."""
    kept = []
    for argument in arguments:
        if argument == "instrument-coverage" and kept and kept[-1] == "-C":
            kept.pop()
        elif argument != "-Cinstrument-coverage":
            kept.append(argument)
    return kept


def main():
    """Becomes rustc, with the arguments that it gets."""
    rustc, *arguments = sys.argv[1:]
    plain = os.environ.get("KUDELMA_COVERAGE_PLAIN", "").split()
    if any(flag == "--crate-name" and name in plain for flag, name in zip(arguments, arguments[1:])):
        arguments = without_coverage(arguments)
    os.execvp(rustc, [rustc, *arguments])


if __name__ == "__main__":
    main()
