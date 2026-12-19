"""First-listen shortcuts. Keep the historical cue order independent of the dry tour."""

import subprocess

import numpy as np

from .signals import RATE, digest, read_audio

PAIRS = [
    ("bars-and-bells", "Marimba", 60, {"hardness": 0.9, "position": 0.65}),
    ("plucked-string", "Nylon guitar", 55, {"hardness": 0.75, "position": 0.33}),
    ("drum", "Tom", 60, {"hardness": 0.85, "position": 0.27}),
    ("drum", "Snare drum", 60, {"snares": 0.32}),
    (
        "bowed-string",
        "Viola",
        60,
        {"bow_length": "Endless", "weight": 0.51, "position": 0.14},
    ),
    ("string-section", "Viola", 60, {"vibrato": 4.0, "difference": 0.38}),
]


def reel(report, title, parts, detail):
    """Join independently scaled excerpts. Leave original analysis files untouched."""
    clips = []
    cues = []
    start = 0
    sources = []
    for label, x, meta in parts:
        end = start + len(x) / RATE
        cues.append((label, round(start, 3), round(end, 3)))
        start = end
        clips.append(x)
        sources.append(meta)
    report.case(
        title,
        "First listen",
        [("Reel", np.concatenate(clips), dict(parts=sources))],
        note=detail,
        cues=cues,
    )


def journeys(tour, strings):
    """Offer the original reel times, including the 19.2 s viola pair."""
    defaults = []
    pairs = []
    for family, name, key, params in PAIRS:
        title = "Eight violas" if family == "string-section" else name
        dry = "Maracas" if name == "Snare drum" else name
        prefix = "shaker-and-scraper" if dry == "Maracas" else family
        slug = prefix + "-" + dry.lower().replace(" ", "-")
        x, meta = read_audio(tour.folder / (slug + ".wav"))
        y = x[
            : RATE * (7 if family in ("bowed-string", "string-section") else 4)
        ].copy()
        y[-2400:] *= np.linspace(1.0, 0.0, 2400)
        defaults.append(
            (title if dry == name else dry, y / max(1e-8, meta["peak"]), meta)
        )
        slug = family + "-" + name.lower().replace(" ", "-")
        notes = [
            (100, key, 60, 220),
            (500, key, 115, 240),
            (900, key + 7, 96, 260),
            (1300, key, 110, 700),
        ]
        versions = []
        for tag, controls in [("Default", {}), ("Trial", params)]:
            x, source = tour.play(family, name, notes, 2400, params=controls)
            tour.store(slug + "-short-" + tag, x, source)
            y = x.copy()
            y[-2400:] *= np.linspace(1.0, 0.0, 2400)
            versions.append(y / max(1e-8, np.sqrt(np.mean(x * x))))
        pairs.append((title, np.concatenate(versions), params))
    reel(
        tour.report,
        "Six defaults",
        defaults,
        "Peak scaled by voice. Compare touch within each excerpt.",
    )
    reel(
        tour.report,
        "Six short pairs",
        pairs,
        "Default then trial, 2.4 s each. Each version matched by phrase RMS. Viola begins at 19.2 s. Settings below.",
    )
    sections = []
    for name, key in strings.items():
        x, m = tour.play(
            "string-section",
            name,
            [(100, key, 95, 840), (1060, key + 5, 75, 570)],
            2100,
        )
        sections.append((name, x / max(abs(x).max(), 1e-8), m))
    reel(
        tour.report,
        "Six sections",
        sections,
        "Two notes per section. Peak scaled by section.",
    )


def alternative(report, cli, source, original, meta):
    """Render a control edit in the output directory only when its target is unique."""
    changes = {
        "six-bowed-strings-one-tune": (
            '"instrument": "Violin"',
            '"instrument": "Violin", "bow_length": "Endless"',
            "Endless",
        ),
        "shaken-groove": ('"level3": 0.45', '"level3": 0.14', "Lower güiro"),
    }
    if source.stem not in changes:
        return
    old, new, title = changes[source.stem]
    text = source.read_text(encoding="utf-8")
    if text.count(old) != 1:
        report.info.setdefault("skipped", []).append(
            f"{title} · patch changed, review the control edit"
        )
        return
    trial = report.out / (source.stem + "-trial.ron")
    trial.write_text(text.replace(old, new), encoding="utf-8")
    path = trial.with_suffix(".wav")
    seconds = meta["seconds"]
    subprocess.run(
        [
            cli,
            "render",
            trial,
            "-o",
            path,
            "--seconds",
            str(seconds),
            "--sample-rate",
            str(RATE),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
    )
    y, info = read_audio(path, stereo=True)
    info.update(change=new, patch=digest(trial))
    cues = [("Bowed changes", 3, 10)] if title == "Endless" else [("Two bars", 0, 4.8)]
    report.case(
        source.stem.replace("-", " ").capitalize(),
        "First listen",
        [("Library", original, meta), (title, y, info)],
        note="One temporary patch edit. Linked stereo gain.",
        cues=cues,
    )
