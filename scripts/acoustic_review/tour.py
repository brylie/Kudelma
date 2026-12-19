"""Dry MIDI fixtures and self-playing library patches through the real graph."""

import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np
from scipy.io import wavfile

from .build import engine
from .report import ROOT, save
from .shortcuts import alternative, journeys
from .signals import RATE, db, digest, frame, read_audio, rms

BARS = "bars-and-bells"
BOW = "bowed-string"
SECTION = "string-section"
STRINGS = {
    "Violin": 67,
    "Viola": 60,
    "Cello": 48,
    "Double bass": 36,
    "Viola da gamba": 50,
    "Erhu": 67,
}
FAMILIES = {
    BARS: {
        "Marimba": 60,
        "Xylophone": 72,
        "Vibraphone": 65,
        "Glockenspiel": 84,
        "Tubular bells": 60,
        "Singing bowl": 55,
        "Kalimba": 67,
        "Celesta": 72,
    },
    "plucked-string": {
        "Nylon guitar": 55,
        "Steel guitar": 55,
        "Harp": 60,
        "Lute": 60,
        "Koto": 60,
        "Kora": 62,
    },
    "drum": dict.fromkeys(
        ["Timpani", "Tom", "Bass drum", "Snare drum", "Frame drum", "Hand drum"], 60
    ),
    "shaker-and-scraper": dict.fromkeys(
        ["Maracas", "Shaker", "Tambourine", "Sleigh bells", "Güiro"], 60
    ),
    BOW: STRINGS,
    SECTION: STRINGS,
}
BAR_KEYS = [60, 72, 60, 79, 60, 55, 67, 72]


def phrase(key, bowed):
    return [
        (100, key, 45, 190),
        (700, key, 115, 190),
        (1300, key, 115, 190),
        (1900, key + 7, 85, 320),
        (2500, key, 110, 4000 if bowed else 420),
    ]


def patch(family, name, params, port="out", wheel=False, mode="Legato"):
    """A temporary one-voice patch. MIDI pitch intentionally skips percussion."""
    ports = ["gate", "velocity"]
    if family not in ("drum", "shaker-and-scraper"):
        ports.append("pitch")
    cables = [f'PatchCable(from: (1,"{p}"), to: (2,"{p}"))' for p in ports]
    controls = json.dumps({"instrument": name, **params}, ensure_ascii=False)
    modulator = (
        'PatchModule(id: 4, kind: "loom.io.midi-controller@1"),' if wheel else ""
    )
    modulation = ""
    if wheel:
        targets = [("speed", 0.12), ("weight", 0.1), ("position", -0.1)]
        links = [
            f'PatchModulation(source: (4,"out"), target: (2,"{p}"), depth: {v})'
            for p, v in targets
        ]
        modulation = "modulation: [" + ",".join(links) + "],"
    return f'''Patch(version: 1, modules:[
        PatchModule(id: 1, kind: "loom.io.midi-note@1",params: {{"mode":"{mode}"}}),
        PatchModule(id: 2, kind: "loom.acoustic.{family}@1", params: {controls}),
        PatchModule(id: 3, kind: "loom.io.audio-out@1"),{modulator}
        PatchModule(id: 5, kind: "loom.clock.transport@1")],
        cables: [{",".join(cables)},PatchCable(from: (2,"{port}"), to: (3,"in"))],{modulation})'''


def minimum(x, a, b):
    """Quietest complete 10 ms window at single-sample steps."""
    piece = frame(x, a, b)
    total = np.cumsum(np.r_[0.0, piece**2])
    powers = (total[480:] - total[:-480]) / 480
    j = int(np.argmin(powers))
    return dict(
        centre_ms=round(a * 1000 + (j + 240) / 48, 3), level_dbfs=float(db(powers[j]))
    )


class Tour:
    def __init__(self, report, binary, against):
        self.binary = binary
        self.report = report
        self.folder = report.out / "audio"
        self.folder.mkdir()
        self.index = {}
        self.against = against
        if against:
            self.previous = json.loads(
                (against / "tour.json").read_text(encoding="utf-8")
            )
            report.info["against"] = self.previous["revision"]

    def play(
        self,
        family,
        name,
        events,
        ms,
        *,
        params=None,
        port="out",
        wheel=False,
        mode="Legato",
        off=False,
    ):
        text = patch(family, name, params or {}, port, wheel, mode)
        file = self.report.out / "voice.ron"
        file.write_text(text, encoding="utf-8")
        safety = "off" if off else "default"
        args = [
            self.binary,
            file,
            str(ms),
            safety,
            *[",".join(map(str, e)) for e in events],
        ]
        raw = subprocess.check_output(args)
        x = np.frombuffer(raw, "<f4").astype(float)
        if len(x) != ms * 48 or not np.isfinite(x).all():
            raise ValueError(f"invalid output from {name}")
        return x, dict(events=events, patch=text, safety=safety)

    def store(self, key, x, meta):
        path = self.folder / (key + ".wav")
        wavfile.write(path, RATE, x.astype("<f4"))
        meta.update(file=path.name, sha256=digest(path))
        self.index[key] = meta

    def add(self, key, title, group, x, meta, **kwargs):
        self.store(key, x, meta)
        tracks = [("Current", x, meta)]
        if self.against and key in self.previous["tracks"]:
            prior = self.previous["tracks"][key]
            y, info = read_audio(self.against / "audio" / (key + ".wav"), stereo=True)
            if info["sha256"] != prior["sha256"]:
                raise ValueError(f"prior audio hash mismatch for {key}")
            tracks.append(("Previous", y, prior))
            if prior.get("patch") != meta.get("patch") or prior.get(
                "events"
            ) != json.loads(json.dumps(meta.get("events"))):
                kwargs["note"] = (
                    kwargs.get("note", "") + " Inputs changed between runs."
                )
        self.report.case(title, group, tracks, **kwargs)

    def dry(self):
        for family, voices in FAMILIES.items():
            bowed = family in (BOW, SECTION)
            for name, key in voices.items():
                events = phrase(key, bowed)
                ms = 7500 if bowed else 4800
                x, meta = self.play(family, name, events, ms)
                title = name + (" section" if family == SECTION else "")
                slug = family + "-" + name.lower().replace(" ", "-")
                cues = [
                    ("Second stroke", 0.58, 1.14),
                    ("Repeat and fifth", 1.20, 2.4),
                    ("Hold and release", 2.4, ms / 1000),
                ]
                if bowed:
                    meta["second_minimum"] = minimum(x, 0.76, 0.89)
                if family == BOW:
                    turns, _ = self.play(
                        family, name, events, ms, port="turn", off=True
                    )
                    meta["turn_frames"] = np.flatnonzero(turns > 0.5).tolist()
                    y, control = self.play(
                        family, name, events, ms, params={"bow_length": "Endless"}
                    )
                    control["second_minimum"] = minimum(y, 0.76, 0.89)
                    self.store(slug + "-endless", y, control)
                    self.report.case(
                        name,
                        "Second stroke",
                        [("Default", x, meta), ("Endless", y, control)],
                        cues=cues,
                        note="Keep the quiet first stroke. Inspect turn_frames and second_minimum below.",
                    )
                self.add(
                    slug,
                    title,
                    "Dry · " + family,
                    x,
                    meta,
                    cues=cues,
                    note=f"Home MIDI {key}. Soft, loud, repeated, fifth, home. Drums and shakers omit Pitch.",
                )

    def controls(self):
        events = [(100, 60, 110, 8000)]
        turns, _ = self.play(
            BOW,
            "Viola",
            events,
            9000,
            port="turn",
            off=True,
            params={"bow_length": "Turns"},
        )
        times = np.flatnonzero(turns > 0.5).tolist()
        tracks = []
        for setting in ["Turns", "Endless"]:
            x, meta = self.play(
                BOW, "Viola", events, 9000, params={"bow_length": setting}
            )
            meta["around_finite_turns"] = [
                dict(
                    frame=f,
                    **minimum(x, f / RATE - 0.1, f / RATE + 0.1),
                    largest_step=float(
                        np.max(abs(np.diff(frame(x, f / RATE - 0.1, f / RATE + 0.1))))
                    ),
                )
                for f in times
                if 0.1 < f / RATE < 8.1
            ]
            self.store("hold-" + setting, x, meta)
            tracks.append((setting, x, meta))
        self.report.case(
            "Viola · one gate",
            "Performance",
            tracks,
            cues=[
                (f"Turn {j + 1}", max(0, f / RATE - 0.5), min(9, f / RATE + 0.6))
                for j, f in enumerate(times)
            ],
            note="Turn times from a separate pass with safety off. Compare the same 200 ms windows.",
        )
        for family in [BOW, SECTION]:
            tracks = []
            for dynamic in [False, True]:
                notes = [(100, 60, 92, 1780)]
                if dynamic:
                    notes.extend(
                        (t, 1, round(115 * (1 - abs(1050 - t) / 800)))
                        for t in range(250, 1860, 20)
                    )
                x, m = self.play(
                    family,
                    "Viola",
                    notes,
                    2300,
                    params={"bow_length": "Endless", "speed": 0.145},
                    wheel=True,
                )
                self.store(f"{family}-wheel-{dynamic}", x, m)
                tracks.append(("Wheel" if dynamic else "Flat", x, m))
            self.report.case(
                "CC1 · " + family,
                "Performance",
                tracks,
                note="Modulate speed, weight and position together.",
            )
        for family, name in [(BARS, "Marimba"), ("plucked-string", "Nylon guitar")]:
            tracks = []
            for mode in ["Legato", "Retrigger"]:
                x, m = self.play(
                    family,
                    name,
                    [(100, 60, 80, 600), (500, 67, 118, 800)],
                    2100,
                    mode=mode,
                )
                self.store(name.replace(" ", "-") + "-" + mode, x, m)
                tracks.append((mode, x, m))
            self.report.case(
                name + " · overlapping keys",
                "Performance",
                tracks,
                note="Does the pitch change make a fresh attack?",
            )

    def bars(self):
        for name, key in zip(FAMILIES[BARS], BAR_KEYS, strict=True):

            def strike(events):
                return self.play(
                    BARS, name, events, 2500, off=True, params={"let_ring": "On"}
                )

            first = (100, key, 115, 190)
            a, ma = strike([first])
            slug = name.lower().replace(" ", "-")
            self.store(slug + "-first", a, ma)
            for step in (0, 7, 12):
                second = (700, key + step, 85, 320)
                b, mb = strike([second])
                pair, meta = strike([first, second])
                label = f"{slug}-{step}"
                self.store(label + "-second", b, mb)
                meta.update(
                    first_dbfs=rms(frame(a, 0.72, 0.92)),
                    residual_dbfs=rms(frame(pair - b, 0.72, 0.92)),
                )
                self.store(label + "-pair", pair, meta)
                self.report.case(
                    f"{name} · +{step}",
                    "Ringing",
                    [
                        ("One voice", pair, meta),
                        ("Two independent", a + b, {"sum": [ma["file"], mb["file"]]}),
                    ],
                    cues=[("Second hit", 0.55, 1.55)],
                    note=f"Let ring On. First alone {meta['first_dbfs']:.1f} dBFS. Pair minus second {meta['residual_dbfs']:.1f} dBFS at 720–920 ms. Same-bar sums are only a control.",
                )

    def library(self, cli):
        for patch_file in sorted((ROOT / "patch-library/patches").glob("*.ron")):
            if "loom.acoustic." not in patch_file.read_text(encoding="utf-8"):
                continue
            key = patch_file.stem
            seconds = (
                22
                if key.startswith(("six-", "eight-"))
                else 13
                if key == "pocket-orchestra"
                else 9
            )
            path = self.report.out / "mix.wav"
            subprocess.run(
                [
                    cli,
                    "render",
                    patch_file,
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
            x, info = read_audio(path, stereo=True)
            path.unlink()
            meta = dict(
                patch=digest(patch_file),
                render_sha256=info["sha256"],
                seconds=seconds,
                channels=info["channels"],
            )
            alternative(self.report, cli, patch_file, x, meta)
            self.add(
                "mix-" + key,
                key.replace("-", " ").capitalize(),
                "Library",
                x,
                meta,
                cues=[("Opening", 0, 4.8)],
                note="Library render. Stereo playback, left-channel measurements.",
            )


def run(report, args):
    with TemporaryDirectory() as work:
        cli, binary = engine(report, Path(work))
        tour = Tour(report, binary, args.against)
        tour.dry()
        journeys(tour, STRINGS)
        tour.controls()
        tour.bars()
        tour.library(cli)
        if digest(cli) != report.info["loom"]:
            raise ValueError("CLI binary changed during the run")
        report.cases.sort(key=lambda c: c["group"] != "First listen")
        save(
            report.out / "tour.json",
            dict(revision=report.info["revision"], tracks=tour.index),
        )
        (report.out / "voice.ron").unlink()
