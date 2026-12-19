"""Audition a fixed grid of measured sounds. Never optimise or change the fit."""

import json
from hashlib import sha256

import numpy as np

from .fit import PITCHES
from .report import HERE, listen, playback_gains, save, write_player
from .signals import (
    RATE,
    bounds,
    compare_features,
    digest,
    frame,
    read_audio,
    rms,
    shares,
)


def point(x, family, hz, left=None):
    """Use one timing and band boundary for both microphones of one take."""
    bar = family == "marimba"
    if len(x) < RATE * 0.6 or not np.isfinite(x).all():
        raise ValueError("short or non-finite map input")
    if left is None:
        onset = bounds(x)[0]
        pitch = compare_features(x, hz, family)["pitch_hz"]
    else:
        onset, pitch = left["onset"], left["pitch"]
    y = x[onset:]
    attack = frame(y, 0, 0.04 if bar else 0.08)
    body = frame(y, 0.04, 0.2) if bar else frame(y, 0.18, 0.55)
    if len(y) < RATE * 0.6 or min(rms(attack), rms(body)) < -80:
        raise ValueError("too short or too quiet for the map windows")
    a, b = [shares(w, pitch)[-1] for w in (attack, body)]
    if bar:
        # The model's high band often hits the floor. Use the audible decay.
        tail = rms(frame(y, 0.45, 0.60))
        if tail < -100:
            raise ValueError("no measurable marimba tail")
        u, v = rms(attack) - rms(body), tail - rms(body)
    else:
        u, v = a, b - a
    return dict(
        x=u,
        y=v,
        onset=onset,
        pitch=pitch,
        attack=a,
        body=b,
        limited=not bar and min(a, b) <= -45,
    )


def previews(media, tracks, match):
    """Match both microphones and all candidates for a pitch at once."""
    signals = [x for x, _ in tracks]
    starts = [p["onset"] for _, p in tracks]
    gains = playback_gains(signals, signals, starts, match)
    align = max(round(0.16 * RATE), max(starts))
    for (x, p), start, gain in zip(tracks, starts, gains, strict=True):
        p.update(clip=len(media), pad=align - start, gain_db=float(20 * np.log10(gain)))
        media.append(listen(np.pad(x * gain, (align - start, 0))))


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def model(folder, family, note, i, controls, record):
    """Never use a path from imported metadata to open a file."""
    stem = f"{family}-{note}-{i}"
    scene = folder / (stem + ".scene")
    audio = folder / (stem + ".wav")
    keys = {"weight", "place"} if family == "violin" else {"hardness", "ring"}
    if set(controls) != keys or not all(np.isfinite(v) for v in controls.values()):
        raise ValueError(f"invalid controls for {stem}")
    settings = controls.copy()
    if family == "violin":
        settings["bow"] = "Turns at its end"
    if (
        record["index"] != i
        or record["settings"] != settings
        or record["filename"] != audio.name
        or record["scene"] != scene.name
        or digest(scene) != record["scene_hash"]
    ):
        raise ValueError(f"mismatched controls or scene for {stem}")
    lines = scene.read_text(encoding="utf-8").splitlines()
    if not all(f"{k} = {v}" in lines for k, v in settings.items()):
        raise ValueError(f"unexpected scene settings for {stem}")
    x, meta = read_audio(audio)
    if (
        meta["sha256"] != record["sha256"]
        or meta["sample_rate"] != RATE
        or meta["channels"] != 1
    ):
        raise ValueError(f"unexpected render for {stem}")
    return x, meta["sha256"]


def study(report, folder, originals, run=None):
    """Map all candidates including reserve notes without ranking the holdout again."""
    try:
        if run is None:
            run = load(folder / "report.json")["run"]
        if run["command"] != "fit" or run["rate"] != RATE:
            raise ValueError("expected a 48 kHz fit study")
        manifest = HERE / "iowa.json"
        if digest(manifest) != run["tools"]["iowa.json"]:
            raise ValueError("study used a different input manifest")
        inputs = {r["id"]: r for r in load(manifest)}
        media, notes = [], []
        for family in ("violin", "marimba"):
            lock = load(folder / f"{family}-lock.json")
            rows = load(folder / f"{family}.json")
            controls = lock["controls"]
            if (
                lock["revision"] != run["revision"]
                or lock["binary"] != run["loom-lab"]
                or len(controls) != 13
                or not isinstance(lock["frozen"], int)
                or lock["frozen"] not in range(13)
                or len(lock["means"]) != 13
                or int(np.argmin(lock["means"])) != lock["frozen"]
                or set(rows) != set(PITCHES[family])
            ):
                raise ValueError(f"study and lock disagree for {family}")
            for name, key in PITCHES[family].items():
                item = inputs[family + name]
                hz = 440 * 2 ** ((key - 69) / 12)
                x, meta = read_audio(originals / item["file"], iowa=True, stereo=True)
                if meta["sha256"] != item["sha256"] or (
                    item["split"] == "development"
                    and lock["development"][name] != meta["sha256"]
                ):
                    raise ValueError(f"unexpected recording for {name}")
                left, right = x.T
                first = point(left, family, hz)
                second = point(right, family, hz, first)
                tracks = [(left, first), (right, second)]
                models = []
                for i, (control, record) in enumerate(
                    zip(controls, rows[name], strict=True)
                ):
                    y, identity = model(folder, family, name, i, control, record)
                    data = point(y, family, hz)
                    data.update(settings=control, sha256=identity)
                    models.append(data)
                    tracks.append((y, data))
                a, b = bounds(left)
                match = 0.6 if family == "marimba" else (b - a) / RATE
                previews(media, tracks, match)
                notes.append(
                    dict(
                        family=family,
                        name=name,
                        split=item["split"],
                        source=item,
                        match=match,
                        refs=[first, second],
                        models=models,
                        frozen=lock["frozen"],
                    )
                )
        publish(report, media, notes, run)
    except (TypeError, IndexError, KeyError, AttributeError) as error:
        raise ValueError(f"incomplete study metadata ({error})") from error


def publish(report, media, notes, run):
    obj = dict(
        run=report.info, study=run["revision"], lab=run.get("loom-lab"), notes=notes
    )
    save(report.out / "map.json", obj)
    write_player(report.out, "map", obj, media)
    print(report.out / "map.html")


def demo(report):
    """A synthetic upper partial with independent attack and settle levels."""
    media, notes = [], []
    t = np.arange(RATE) / RATE
    move = np.clip((t - 0.08) / 0.1, 0, 1)
    for name, hz in [("E5", 659.255), ("G5", 783.991)]:

        def make(a, b):
            high = (a + (b - a) * move) / 100
            x = np.sin(2 * np.pi * hz * t) + high * np.sin(12 * np.pi * hz * t)
            x *= 0.2 * np.minimum(1, 100 * t) * np.minimum(1, 12 * (1 - t))
            p = point(x, "demo", hz)
            p.update(sha256=sha256(x.astype("<f8").tobytes()).hexdigest())
            return x, p

        tracks = [make(48, 18)]
        for a in (8, 25, 60):
            for b in (6, 20, 45):
                x, p = make(a, b)
                p.update(settings=dict(start=a, end=b))
                tracks.append((x, p))
        previews(media, tracks, 0.6)
        notes.append(
            dict(
                family="demo",
                name=name,
                split="synthetic",
                match=0.6,
                source=dict(credit="Synthetic tones · No recordings"),
                refs=[tracks[0][1]],
                models=[p for _, p in tracks[1:]],
                frozen=None,
            )
        )
    publish(report, media, notes, report.info)
