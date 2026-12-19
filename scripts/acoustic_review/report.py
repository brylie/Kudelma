"""Write a self-contained, private listening notebook with original measurements."""

import base64
import csv
import io
import json
import platform
import subprocess
from pathlib import Path

import numpy as np
import scipy
from scipy.io import wavfile

from .signals import RATE, bounds, db, digest, frame, motion, rms, spectrum

HERE = Path(__file__).parent
ROOT = HERE.parents[1]


def revision():
    """Identify the build tree. A dirty checkout cannot be described by a revision alone."""

    def git(*args):
        return subprocess.check_output(
            ["git", *args], cwd=ROOT, text=True, stderr=subprocess.DEVNULL
        ).strip()

    try:
        return {
            "commit": git("rev-parse", "HEAD"),
            "dirty": bool(git("status", "--porcelain")),
        }
    except (OSError, subprocess.CalledProcessError):
        return {"commit": "unavailable"}


def save(path, data):
    path.write_text(
        json.dumps(data, ensure_ascii=False, allow_nan=False, indent=2) + "\n",
        encoding="utf-8",
    )


def csv_rows(path, rows):
    """Quote text which could otherwise be evaluated by spreadsheet software."""

    def cell(x):
        if isinstance(x, str) and x.lstrip().startswith(("=", "+", "-", "@")):
            return "'" + x
        return x

    with path.open("w", encoding="utf-8", newline="") as file:
        writer = csv.writer(file)
        for row in rows:
            writer.writerow([cell(x) for x in row])


def thumbnail(signal):
    """Maxima in 512 frequency groups, 0 to 12 kHz relative to each panel peak."""
    if len(signal) < 64 or rms(signal) < -90:
        return []
    f, p = spectrum(signal)
    p[f < 80] = 0
    values = p[:16384].reshape(512, -1).max(axis=1)
    return (
        np.round(np.maximum(-80, db(values / values.max())), 1).tolist()
        if values.max()
        else []
    )


def listen(x):
    """Encode an attenuated preview without altering the source."""
    file = io.BytesIO()
    wavfile.write(file, RATE, np.rint(x * 32767).astype("<i2"))
    return base64.b64encode(file.getvalue()).decode("ascii")


def playback_gains(audio, channels, times, match):
    """Match on the analysis channel and allow headroom on every channel."""
    # Apply the same headroom reduction to all tracks, including stereo mixes.
    gains = [1.0] * len(audio)
    if match:
        for j, x in enumerate(channels):
            level = rms(x[times[j] : times[j] + round(match * RATE)])
            if level is not None and level > -80:
                gains[j] = 10 ** ((-21 - level) / 20)
    scale = min(
        1.0,
        0.78 / max([1e-8] + [float(abs(x).max()) * g for x, g in zip(audio, gains)]),
    )
    return [float(g * scale) for g in gains]


class Report:
    """One run in a new private directory. Media is kept out of the sidecar JSON."""

    def __init__(self, out, command):
        self.out = out
        self.cases = []
        self.media = []
        self.info = dict(
            command=command,
            revision=revision(),
            rate=RATE,
            python=platform.python_version(),
            numpy=np.__version__,
            scipy=scipy.__version__,
            tools={p.name: digest(p) for p in sorted(HERE.iterdir()) if p.is_file()},
        )
        self.rows = [
            [
                "case",
                "track",
                "sha256",
                "onset_frame_48k",
                "raw_peak",
                "raw_rms_dbfs",
                "gain_db",
                "gap_db",
                "level_span_db",
                *[f"H{k}_span_db" for k in range(2, 7)],
            ]
        ]

    def case(
        self,
        title,
        group,
        tracks,
        *,
        hz=None,
        family=None,
        match=None,
        cues=(),
        note="",
        origin=None,
    ):
        """Add (name, samples, metadata) tracks. None keeps linked gain and original timing."""
        if not 1 <= len(tracks) <= 6 or not isinstance(title, str):
            raise ValueError("use a text title and one to six tracks")
        channels = [x if x.ndim == 1 else x[:, 0] for _, x, _ in tracks]
        times = [bounds(x)[0] if origin is None else origin for x in channels]
        start = max(round(0.16 * RATE), max(times)) if match else 0
        gains = playback_gains([x for _, x, _ in tracks], channels, times, match)
        data = []
        bar = family == "marimba"
        for (label, playback, meta), at, gain, x in zip(tracks, times, gains, channels):
            if not isinstance(label, str) or not np.isfinite(x).all():
                raise ValueError("invalid track name or samples")
            y = x[at:] if match else x
            pad = start - at if match else 0
            preview = (
                np.pad(playback * gain, [(pad, 0)] + [(0, 0)] * (playback.ndim - 1))
                if pad
                else playback * gain
            )
            idx = len(self.media)
            self.media.append(listen(preview))
            blocks = y[: len(y) // 480 * 480].reshape(-1, 480)
            item = dict(
                label=label,
                media=idx,
                playback_channels=1 if playback.ndim == 1 else playback.shape[1],
                source=meta,
                onset=at,
                preview_pad=pad,
                peak=float(abs(x).max()),
                rms_dbfs=rms(x),
                gain_db=float(20 * np.log10(gain)),
                level_db=np.round(db((blocks**2).mean(axis=1)), 2).tolist(),
            )
            if match:
                item.update(
                    attack=thumbnail(frame(y, 0, 0.04 if bar else 0.08)),
                    body=thumbnail(
                        frame(y, 0.04, 0.2) if bar else frame(y, 0.18, 0.55)
                    ),
                )
            if hz:
                item["motion"] = motion(y, hz, meta.get("sample_rate", RATE))
            spans = item.get("motion", {}).get("span_db", [None] * 6)
            self.rows.append(
                [
                    title,
                    label,
                    meta.get("sha256"),
                    at,
                    item["peak"],
                    item["rms_dbfs"],
                    item["gain_db"],
                    meta.get("gap", {}).get("mean"),
                    *spans,
                ]
            )
            data.append(item)
        self.cases.append(
            dict(
                title=title,
                group=group,
                note=note,
                hz=hz,
                match=match,
                origin=start / RATE,
                cues=cues,
                tracks=data,
                bar=bar,
            )
        )

    def finish(self):
        if not self.cases:
            raise ValueError("no clips to compare")
        obj = dict(run=self.info, cases=self.cases)
        save(self.out / "report.json", obj)
        csv_rows(self.out / "tracks.csv", self.rows)
        link = (
            '<a href="map.html">Explore all settings on the sound map</a>'
            if (self.out / "map.html").is_file()
            else ""
        )
        write_player(self.out, "listen", obj, self.media, link)
        print(self.out / "listen.html")


def write_player(out, name, obj, media, link=""):
    """Keep the player, data and audio together. Only use bundled templates."""
    # No markup from filenames or user labels. Escape the raw script terminator too.
    payload = json.dumps(obj, allow_nan=False).replace("<", r"\u003c")
    with (out / f"{name}.html").open("w", encoding="utf-8") as file:
        file.write(
            (HERE / f"{name}.html")
            .read_text(encoding="utf-8")
            .replace("<!-- map link -->", link)
        )
        file.write(
            '<script type="application/json" id="data">' + payload + "</script>\n"
        )
        for i, clip in enumerate(media):
            file.write(
                f'<audio preload="none" id="clip{i}" src="data:audio/wav;base64,{clip}"></audio>\n'
            )
        file.write(
            "<script>"
            + (HERE / f"{name}.js").read_text(encoding="utf-8")
            + "</script></body></html>\n"
        )
