"""Offline audio I/O and windowed measurements. Times are seconds unless labelled."""

import struct
import warnings
from hashlib import sha256
from math import gcd
from pathlib import Path

import numpy as np
from scipy.io import wavfile
from scipy.signal import resample_poly

RATE = 48000
MAX_SECONDS = 60


def digest(path):
    """Hash the bytes actually used in this run."""
    return sha256(Path(path).read_bytes()).hexdigest()


def read_iowa(data):
    """Decode only the audited 44.1 kHz stereo 24-bit AIFF format."""
    if data[:4] != b"FORM" or data[8:12] != b"AIFF":
        raise ValueError("expected AIFF")
    pos = 12
    chunks = {}
    while pos + 8 <= len(data):
        name, size = struct.unpack_from(">4sI", data, pos)
        pos += 8
        chunks[name] = data[pos : pos + size]
        pos += size + (size % 2)
    channels, frames, bits, rate = struct.unpack(">hIh10s", chunks[b"COMM"])
    if (channels, bits, rate.hex()) != (2, 24, "400eac44000000000000"):
        raise ValueError("unexpected Iowa recording format")
    audio = chunks[b"SSND"]
    offset, _ = struct.unpack_from(">II", audio)
    raw = (
        np.frombuffer(audio, np.uint8, offset=8 + offset)
        .reshape(frames, 2, 3)
        .astype(np.int32)
    )
    return 44100, (raw[:, :, 0] << 24 | raw[:, :, 1] << 16 | raw[:, :, 2] << 8) / 2**31


def read_audio(path, *, iowa=False, stereo=False):
    """Keep the original file and metadata. Analyse the left channel at 48 kHz."""
    path = Path(path)
    if path.stat().st_size > 128 * 1024**2:
        raise ValueError(f"{path.name} exceeds 128 MiB")
    if iowa:
        rate, samples = read_iowa(path.read_bytes())
    else:
        with warnings.catch_warnings():
            warnings.filterwarnings(
                "ignore",
                message="Chunk .*not understood",
                category=wavfile.WavFileWarning,
            )
            rate, samples = wavfile.read(path)
        if samples.dtype.kind == "u":
            samples = (samples.astype(float) - 128) / 128
        elif samples.dtype.kind == "i":
            samples = samples / float(2 ** (8 * samples.itemsize - 1))
    channels = 1 if samples.ndim == 1 else samples.shape[1]
    if (
        not 8000 <= rate <= 192000
        or not 1 <= len(samples) <= MAX_SECONDS * rate
        or channels not in (1, 2)
    ):
        raise ValueError(
            f"{path.name} must be mono or stereo, 8–192 kHz, up to 60 seconds"
        )
    if not np.isfinite(samples).all():
        raise ValueError(f"non-finite sample in {path.name}")
    info = dict(
        filename=path.name,
        sha256=digest(path),
        sample_rate=rate,
        channels=channels,
        frames=len(samples),
        peak=float(np.max(abs(samples))),
    )
    x = np.asarray(samples if stereo or channels == 1 else samples[:, 0], dtype=float)
    divisor = gcd(RATE, rate)
    if rate != RATE:
        x = resample_poly(x, RATE // divisor, rate // divisor)
    return x, info


def db(power):
    """Power in dB with a numerical floor for silence."""
    return 10 * np.log10(np.maximum(power, 1e-14))


def rms(x):
    return float(db(np.mean(x * x))) if len(x) else None


def frame(x, start, end):
    return x[round(start * RATE) : round(end * RATE)]


def bounds(x):
    """First and last qualifying 5 ms blocks, in samples."""
    if x.ndim != 1:
        raise ValueError("select an analysis channel before finding the onset")
    size = RATE // 200
    blocks = x[: len(x) // size * size].reshape(-1, size)
    if not len(blocks):
        return 0, len(x)
    levels = db(np.mean(blocks**2, axis=1))
    return int(np.argmax(levels > levels.max() - 28)) * size, int(
        np.flatnonzero(levels > levels.max() - 12)[-1] + 1
    ) * size


def spectrum(x):
    """Hann power spectrum for a short window, zero padded for peak location."""
    n = 65536
    return np.fft.rfftfreq(n, 1 / RATE), abs(
        np.fft.rfft(x * np.hanning(len(x)), n)
    ) ** 2


def peak(f, p, hz, width):
    """Peak frequency and power near the requested frequency."""
    a, b = np.searchsorted(f, [hz - width, hz + width])
    if a >= b:
        raise ValueError("peak outside the measured band")
    index = a + int(np.argmax(p[a:b]))
    return float(f[index]), float(p[index])


def motion(y, hz, rate):
    """Quantify level and H2–H6 motion in an exposed, steady-pitch note."""

    def unavailable(reason):
        return {"reason": reason}

    if not hz or not 100 <= hz <= 1800 or 6.4 * hz >= rate / 2:
        return unavailable("Need a known pitch with six resolvable harmonics")
    if len(y) < round(0.6 * RATE):
        return unavailable("Need 600 ms after onset")
    samples = []
    for i in range(11):
        t = 0.12 + 0.04 * i
        window = frame(y, t, t + 0.08)
        level = rms(window)
        f, p = spectrum(window)
        fundamental, power = peak(f, p, hz, 0.045 * hz)
        # Reject a missing or ambiguous fundamental and unsupported noise peaks.
        if level < -80 or power < 0.001 * p.max() or abs(fundamental / hz - 1) > 0.04:
            return unavailable("Weak or off-pitch fundamental")
        harmonics = []
        for k in range(1, 7):
            center = fundamental * k
            _, value = peak(f, p, center, 3 * k)
            distance = abs(f - center)
            background = np.median(
                p[(distance > max(32, 0.22 * hz)) & (distance < 0.46 * hz)]
            )
            valid = value > 16 * background and value > 1e-7 * power
            harmonics.append(float(db(value / power)) if valid else None)
        if harmonics[0] is None:
            return unavailable("Fundamental indistinguishable from noise")
        samples.append([level, *harmonics[1:]])
    spans = [
        round(float(np.diff(np.percentile(v, [10, 90]))[0]), 3)
        if None not in v
        else None
        for v in zip(*samples)
    ]
    return dict(span_db=spans, windows_db=samples)


def shares(signal, pitch):
    """Hann power shares in four bands. Keep the floor visible to callers."""
    f, p = spectrum(signal)
    total = p[(f > 80) & (f < 12000)].sum()
    if total <= 0:
        raise ValueError("empty measurement band")
    edges = [80, 1.5 * pitch, 3.5 * pitch, 5.5 * pitch, 12000]
    return [
        float(max(-45, db(p[(f >= a) & (f < b)].sum() / total)))
        for a, b in zip(edges, edges[1:])
    ]


def compare_features(x, hz, family):
    """The pilot's three equally weighted gaps, plus independent pitch and release checks."""
    onset, end = bounds(x)
    y = x[onset:]
    bar = family == "marimba"
    attack = frame(y, 0, 0.04 if bar else 0.08)
    body = frame(y, 0.04, 0.2) if bar else frame(y, 0.18, 0.55)
    if len(y) < 0.65 * RATE or rms(body) < -80:
        raise ValueError("insufficient active material for fitting")
    f, p = spectrum(body)
    pitch, power = peak(f, p, hz, 0.12 * hz)
    if power < 0.0001 * p.max() or abs(pitch / hz - 1) > 0.06:
        raise ValueError(f"check pitch near {hz:.1f} Hz")

    tail = frame(y, 0.45, 0.6) if bar else frame(x[end:], 0.045, 0.145)
    levels = [
        rms(frame(y, t, t + 0.04)) - rms(body)
        for t in (0, 0.08, 0.2, 0.4, 0.6 if bar else 0.55)
    ]
    return dict(
        attack=shares(attack, pitch),
        body=shares(body, pitch),
        envelope=levels,
        pitch_hz=pitch,
        cents=float(1200 * np.log2(pitch / hz)),
        tail_db=rms(tail) - rms(body) if len(tail) else None,
    )


def gaps(measured, reference):
    result = {
        name: float(np.mean(abs(np.subtract(measured[name], reference[name]))))
        for name in ("attack", "body", "envelope")
    }
    return dict(**result, mean=float(np.mean(list(result.values()))))
