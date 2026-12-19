"""Private acoustic review commands. Nothing is written to a source checkout."""

import argparse
import json
import subprocess
from pathlib import Path

import numpy as np
from scipy.io import wavfile

from . import fit, sound_map, tour
from .report import Report
from .signals import RATE, read_audio


def local(report, title, files, hz):
    if hz is not None and (not isinstance(hz, (int, float)) or not 1 <= hz <= 20000):
        raise ValueError("use a finite nominal frequency in Hz")
    if not isinstance(files, dict) or not 2 <= len(files) <= 6:
        raise ValueError("supply two to six named tracks per case")
    tracks = [(label, *read_audio(path, stereo=True)) for label, path in files.items()]
    if min(len(x) for _, x, _ in tracks) < RATE // 100:
        raise ValueError("need at least 10 ms of audio")
    report.case(
        title,
        "Local comparison",
        tracks,
        hz=hz,
        match=0.6,
        note="Each preview uses the same gain on both channels. Levels and motion use the left channel.",
    )


def demo(report):
    """Two known synthetic gestures exercise the graphs without building LoomDSP."""
    files = {}
    for title, hz in [("E5", 659.255), ("G5", 783.991)]:
        t = np.arange(RATE) / RATE
        for label, depth in [("Steady", 0), ("Moving", 1)]:
            x = sum(
                (1 + 0.65 * depth * np.sin(2 * np.pi * t * k))
                * np.sin(2 * np.pi * hz * k * t)
                / k
                for k in range(1, 7)
            )
            x *= 0.12 * np.minimum(1, 100 * t) * np.minimum(1, 12 * (1 - t))
            path = report.out / f"{title}-{label}.wav"
            wavfile.write(path, RATE, x.astype("<f4"))
            files[label] = path
        local(report, title, files, hz)


def run(args):
    out = args.out.resolve()
    if any((p / ".git").exists() for p in (out, *out.parents)):
        raise ValueError("choose a private output directory outside a Git checkout")
    out.mkdir(mode=0o700, parents=True, exist_ok=False)
    report = Report(out, args.command)
    if args.command == "demo":
        demo(report)
        sound_map.demo(report)
    elif args.command == "map":
        sound_map.study(report, args.study, args.folder)
        return
    elif args.command == "tour":
        tour.run(report, args)
    elif args.command == "compare":
        if args.set:
            if args.files or args.hz is not None:
                raise ValueError("use --set alone or WAV files with optional --hz")
            cases = json.loads(args.set.read_text(encoding="utf-8"))
            if not isinstance(cases, list):
                raise ValueError("the set must be a list of cases")
            for case in cases:
                if (
                    not isinstance(case, dict)
                    or not isinstance(case.get("tracks"), dict)
                    or not all(isinstance(p, str) for p in case["tracks"].values())
                ):
                    raise ValueError("use a tracks object with labels and WAV paths")
                files = {
                    label: args.set.parent / path
                    for label, path in case["tracks"].items()
                }
                local(report, case["title"], files, case.get("hz"))
        else:
            local(
                report,
                "Local WAVs",
                {f"{j + 1} · {p.stem}": p for j, p in enumerate(args.files)},
                args.hz,
            )
    else:
        fit.run(report, args)
        if args.command == "fit":
            sound_map.study(report, out, args.folder, report.info)
    report.finish()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    for name, purpose in [
        ("demo", "synthetic listening and harmonic motion"),
        ("tour", "fresh MIDI, performance and library renders"),
        ("compare", "local WAV pairs or a JSON set"),
        ("map", "explore an existing study without running the lab"),
        ("fit", "bounded study of nine audited Iowa files"),
        ("drive", "E5 gesture and protected body comparison"),
    ]:
        cmd = sub.add_parser(name, help=purpose)
        cmd.add_argument(
            "-o",
            "--out",
            required=True,
            type=Path,
            help="new private directory outside Git",
        )
        if name == "tour":
            cmd.add_argument(
                "--against",
                type=Path,
                help="prior tour directory for same-gain comparison",
            )
        if name == "compare":
            cmd.add_argument("files", type=Path, nargs="*")
            cmd.add_argument(
                "--set",
                type=Path,
                help="JSON cases with title, optional hz and named tracks",
            )
            cmd.add_argument(
                "--hz", type=float, help="nominal fundamental of a single pitched note"
            )
        if name in ("fit", "drive"):
            cmd.add_argument(
                "--lab",
                type=Path,
                help="trusted local loom-lab binary instead of a fresh Cargo build",
            )
        if name == "map":
            cmd.add_argument("study", type=Path, help="directory of a completed fit")
        if name in ("fit", "map"):
            cmd.add_argument(
                "folder", type=Path, help="local AIFF files matching iowa.json"
            )
        if name == "fit":
            cmd.add_argument(
                "--gesture",
                action="store_true",
                help="also compile and verify the E5 stroke probe",
            )
    try:
        run(parser.parse_args())
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Review failed. Use a fresh directory on retry. {error}\n")


if __name__ == "__main__":
    main()
