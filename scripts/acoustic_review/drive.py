"""Instrument one temporary copy. Guard the tap location and verify sample identity."""

import shutil
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np
from scipy.io import wavfile
from scipy.signal import butter, sosfilt

from .build import executable
from .report import HERE, ROOT, csv_rows
from .signals import RATE, db, digest, peak, rms, spectrum

TAP = """
std::thread_local! {
    static TAP: std::cell::Cell<[f32; 3]> = const { std::cell::Cell::new([0.0; 3]) };
}
/// Only for the offline test driver in this temporary build.
pub fn listen_tap() -> [f32; 3] { TAP.get() }
"""
STAGES = ("Drive · protected", "Body 0%", "Stock 80%", "Body 100%")
ONSET = 5040


def instrument(text):
    """Stop rather than guessing if the point before the filters moves."""
    needle = "let sound = self.wood.mixed(at_bridge * self.level, settings.body);"
    if text.count(needle) != 1:
        raise ValueError("review the pre-body tap against the new signal path")
    return (
        text.replace(
            needle,
            "TAP.set([at_bridge, self.level, at_bridge * self.level]);\n        "
            + needle,
        )
        + TAP
    )


def probe(stock):
    """Read three identical input streams and a separate hand-shaped performance."""
    with TemporaryDirectory() as work:
        crate = Path(work) / "dsp"
        shutil.copytree(ROOT / "crates/loom-dsp/src", crate / "src")
        shutil.copyfile(ROOT / "crates/loom-dsp/README.md", crate / "README.md")
        file = crate / "src/bowed.rs"
        file.write_text(instrument(file.read_text(encoding="utf-8")), encoding="utf-8")
        lib = crate / "libloom_dsp.rlib"
        driver = executable(crate, "stroke")
        rust = ["rustc", "--edition=2024", "-O"]
        subprocess.run(
            [
                *rust,
                "--crate-name",
                "loom_dsp",
                "--crate-type",
                "rlib",
                crate / "src/lib.rs",
                "-o",
                lib,
            ],
            check=True,
        )
        subprocess.run(
            [*rust, "--extern", f"loom_dsp={lib}", HERE / "stroke.rs", "-o", driver],
            check=True,
        )
        data = (
            np.frombuffer(subprocess.check_output([driver]), "<f4")
            .reshape(4, 126000, 4)
            .astype(float)
        )
    if not np.isfinite(data).all() or not np.array_equal(data[0, :, 3], stock):
        raise ValueError(
            "E5 stock mismatch against the lab. Check the build, defaults and gesture."
        )
    if not np.all(data[:3, :, :3] == data[0, :, :3]):
        raise ValueError(
            "the body setting changed the input. This comparison is invalid."
        )
    return [data[0, :, 2], data[1, :, 3], stock, data[2, :, 3]], data[3, :, 3]


def measure(x):
    """At fixed offsets from stock onset, before adding any audition filters."""
    rows = []
    for label, a, b in [
        ("attack", 0, 80),
        ("body", 180, 550),
        ("early", 120, 185),
        ("late", 870, 935),
        ("tail", 1185, 1285),
    ]:
        w = x[ONSET + 48 * a : ONSET + 48 * b]
        f, p = spectrum(w)

        def band(low):
            return float(db(p[(f >= low) & (f < 12000)].sum()))

        def partial(k):
            return float(db(peak(f, p, k * 659.255114, 25)[1]))

        rows.append(
            dict(
                window=label,
                start_ms=a,
                end_ms=b,
                mean=float(w.mean()),
                ac_db=rms(w - w.mean()),
                upper_db=band(3600) - band(80),
                **{f"h{k}_db": partial(k) - partial(1) for k in (2, 3, 6)},
            )
        )
    return rows


def add(report, stock, shaped=False):
    """Publish only DC-protected stage audio. Keep waveform and gain checks separate."""
    stages, lean = probe(stock)
    report.info["e5"] = dict(
        stock_exact=True,
        identical_drive=True,
        source=digest(ROOT / "crates/loom-dsp/src/bowed.rs"),
        seed="0x76696f6c",
        gate_frames=[4800, 58800],
        origin_frame=ONSET,
    )
    path = report.out / "shaped.wav"
    wavfile.write(path, RATE, lean.astype("<f4"))
    gesture = (
        "Shaped",
        lean,
        dict(
            sha256=digest(path),
            file=path.name,
            stroke="800 ms smoothstep",
            speed=[0.105, 0.305],
            weight=[32, 45],
            place=[11.5, 8.5],
        ),
    )
    if shaped:
        return gesture
    tracks = []
    table = []
    for name, x in zip(STAGES, stages):
        rows = measure(x)
        if not table:
            table.append(["stage", *rows[0]])
        table.extend([name, *r.values()] for r in rows)
        protected = sosfilt(butter(2, 65, btype="highpass", fs=RATE, output="sos"), x)
        tracks.append(
            (name, protected, {"unfiltered_windows": rows, "sha256": digest_bytes(x)})
        )
    csv_rows(report.out / "drive.csv", table)
    report.case(
        "E5 · before and after the body",
        "Signal path",
        tracks,
        hz=659.255114,
        match=1.125,
        origin=ONSET,
        note="All previews and plots use a 65 Hz high-pass. Body 0% retains a low cut. Drive is a diagnostic. See drive.csv for unfiltered measurements.",
    )
    report.case(
        "E5 · lean into the stroke",
        "Gesture",
        [("Stock", stock, {"sha256": digest_bytes(stock)}), gesture],
        hz=659.255114,
        match=1.125,
        note="Same gate and seed. Speed and weight rise as the bow moves closer to the bridge.",
    )


def digest_bytes(x):
    """Hash raw float32 signal bytes, without storing the pre-body waveform."""
    import hashlib

    return hashlib.sha256(x.astype("<f4").tobytes()).hexdigest()
