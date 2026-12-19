"""One bounded listening experiment. Existing lab scenes in, no product settings out."""

import itertools
import json
import subprocess

import numpy as np
from scipy.io import wavfile

from . import drive
from .build import build
from .report import HERE, csv_rows, save
from .signals import RATE, bounds, compare_features, digest, gaps, read_audio

PITCHES = {
    "marimba": {"C4": 60, "E4": 64, "G4": 67, "C5": 72},
    "violin": {"E5": 76, "G5": 79, "A5": 81, "C6": 84, "E5A": 76},
}


def grid(family, best=None):
    """Nine coarse pairs and four intermediate neighbours, including interactions."""
    if family == "marimba":
        if best is None:
            rows = itertools.product([50, 25, 75], [1, 0.7, 1.4])
        else:
            rows = (
                (best["hardness"] + a * 12.5, best["ring"] * 2 ** (0.18 * b))
                for a, b in itertools.product([-1, 1], repeat=2)
            )
        return [dict(hardness=h, ring=round(r, 4)) for h, r in rows]
    if best is None:
        rows = itertools.product([40, 25, 55], [10, 6, 14])
    else:
        rows = (
            (best["weight"] + a * 7.5, best["place"] + 2 * b)
            for a, b in itertools.product([-1, 1], repeat=2)
        )
    return [dict(weight=w, place=p) for w, p in rows]


def describe(settings):
    if "hardness" in settings:
        return f"hardness {settings['hardness']}%, ring ×{settings['ring']}"
    return f"weight {settings['weight']}%, place {settings['place']}%"


def render(out, lab, family, note, index, settings, gate):
    """Write the scene next to its lossless output in this run's new directory."""
    hz = 440 * 2 ** ((PITCHES[family][note] - 69) / 12)
    settings = settings.copy()
    seconds = 2.3
    if family == "violin":
        settings["bow"] = "Turns at its end"
        seconds = round(gate + 1.5, 3)
    scene = out / f"{family}-{note}-{index}.scene"
    lines = [f"instrument = {family}", f"seconds = {seconds}"]
    lines.extend(f"{k} = {v}" for k, v in settings.items())
    lines.append(f"note = 0.1 {gate} {hz:.6f} 1")
    scene.write_text("\n".join(lines) + "\n", encoding="utf-8")
    result = subprocess.run(
        [lab, "render", scene, "--step", "0.025", "-o", out],
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    )
    if "at the limit" in result.stdout:
        raise ValueError(f"lab reported a fault in {scene.name}")
    x, meta = read_audio(scene.with_suffix(".wav"))
    if meta["sample_rate"] != RATE or meta["channels"] != 1:
        raise ValueError("unexpected lab output format")
    meta.update(
        scene=scene.name,
        scene_hash=digest(scene),
        settings=settings,
        index=index,
        gate=gate,
    )
    return x, meta


def choose(scores):
    """Use only the two development rows. Stable first index breaks ties."""
    if len(scores) != 2 or not np.isfinite(scores).all():
        raise ValueError("expected two complete development rows")
    means = np.mean(scores, axis=0)
    return int(np.argmin(means)), means.tolist()


def study(report, lab, family, inputs, gesture):
    """Lock a single setting before measuring the held-out and alternate takes."""
    out = report.out
    candidates = grid(family)
    sets = {}

    def evaluate(note):
        hz = 440 * 2 ** ((PITCHES[family][note] - 69) / 12)
        ref, origin = inputs[family + note]
        a, b = bounds(ref)
        gate = 0.5 if family == "marimba" else round((b - a) / RATE, 3)
        if note not in sets:
            sets[note] = []
            origin["features"] = compare_features(ref, hz, family)
        rows = sets[note]
        for j in range(len(rows), len(candidates)):
            x, m = render(out, lab, family, note, j, candidates[j], gate)
            m["features"] = compare_features(x, hz, family)
            m["gap"] = gaps(m["features"], origin["features"])
            rows.append((x, m))
        return [m["gap"]["mean"] for _, m in rows]

    development = [
        n for n in PITCHES[family] if inputs[family + n][1]["split"] == "development"
    ]
    winner, _ = choose([evaluate(n) for n in development])
    candidates.extend(grid(family, candidates[winner]))
    frozen, means = choose([evaluate(n) for n in development])
    lock = dict(
        revision=report.info["revision"],
        binary=digest(lab),
        controls=candidates,
        development={n: inputs[family + n][1]["sha256"] for n in development},
        means=means,
        frozen=frozen,
    )
    save(out / (family + "-lock.json"), lock)
    table = [
        [
            "note",
            "split",
            "index",
            "frozen",
            "winner",
            "attack_db",
            "body_db",
            "envelope_db",
            "mean_db",
            "sha256",
        ]
    ]
    all_rows = {}
    for n, key in PITCHES[family].items():
        optimum = int(np.argmin(evaluate(n)))
        rows = sets[n]
        ref, meta = inputs[family + n]
        split = meta["split"]
        all_rows[n] = [m for _, m in rows]
        for j, (_, m) in enumerate(rows):
            gap = m["gap"]
            table.append(
                [
                    n,
                    split,
                    j,
                    j == frozen,
                    j == optimum,
                    *[gap[k] for k in ("attack", "body", "envelope", "mean")],
                    m["sha256"],
                ]
            )
        tracks = [("Iowa", ref, meta), ("Stock", *rows[0]), ("Frozen", *rows[frozen])]
        if gesture and n == "E5":
            tracks.append(drive.add(report, rows[0][0], shaped=True))
        tracks.append(("Per-note best", *rows[optimum]))
        a, b = bounds(ref)
        report.case(
            f"{n} · {split}",
            family.title(),
            tracks,
            hz=440 * 2 ** ((key - 69) / 12) if family == "violin" else None,
            match=0.6 if family == "marimba" else (b - a) / RATE,
            family=family,
            note=f"Stock uses the review controls. Frozen {describe(candidates[frozen])}. Best on this note {describe(candidates[optimum])}. Lower gap means closer on three features only.",
        )
    csv_rows(out / (family + ".csv"), table)
    save(out / (family + ".json"), all_rows)


def run(report, args):
    if args.lab:
        lab = args.lab.resolve(strict=True)
        report.info["loom-lab"] = digest(lab)
        report.info["supplied_binary"] = True
    else:
        lab, _ = build(report, "loom-lab")
    if args.command == "drive":
        stock, _ = render(report.out, lab, "violin", "E5", 0, grid("violin")[0], 1.125)
        drive.add(report, stock)
        if digest(lab) != report.info["loom-lab"]:
            raise ValueError("lab binary changed during the run")
        return
    inputs = {}
    for item in json.loads((HERE / "iowa.json").read_text(encoding="utf-8")):
        path = args.folder / item["file"]
        if digest(path) != item["sha256"]:
            raise ValueError(
                f"unexpected file hash for {path.name}. Check the release."
            )
        x, meta = read_audio(path, iowa=True)
        inputs[item["id"]] = (x, {**item, **meta})
        copy = report.out / (item["id"] + ".wav")
        wavfile.write(copy, RATE, x.astype("<f4"))
    for family in PITCHES:
        study(report, lab, family, inputs, args.gesture)
    if digest(lab) != report.info["loom-lab"]:
        raise ValueError("lab binary changed during the run. Discard these results.")
