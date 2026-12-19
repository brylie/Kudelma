"""Prototype: shaken instruments as loose bodies in gaps, each waking tones of its own.

python3 docs/research/2026-12-18-shaken-rethought-sketch.py tambourine|bells|gourd OUT.wav [name=value ...]

Not the engine: a sketch to listen to and to measure before any engine code is written.
Every number is our own unless the research note of 2026-12-18 names a source.
"""
import cmath, math, struct, sys, wave

RATE = 48000
DT = 1.0 / RATE

class Rand:
    """A small generator, so that every run is the same."""
    def __init__(self, seed): self.s = seed
    def next(self):                       # from 0 to 1
        self.s = (self.s * 1664525 + 1013904223) & 0xFFFFFFFF
        return self.s / 4294967296.0
    def around(self, spread): return 1.0 + spread * (2.0 * self.next() - 1.0)

# Tones of a thin round plate with a free edge, as ratios to the lowest (plate.py, Poisson's ratio 1/3).
PLATE = [1.00, 1.73, 2.33, 3.91, 4.09, 6.29, 6.71, 7.33, 8.90, 10.08, 11.40, 11.93,
         13.97, 15.37, 16.07, 16.72, 18.37, 19.22, 21.31, 22.66, 23.27, 23.48]

def frame_speed(seconds, strokes, shakes):
    """The frame's speed in m/s, sample by sample.
    strokes: (time, strength). The hand swings for 50 ms and then stops: in 2 ms on the palm
    for a full stroke, in 30 ms in the air for a light one.
    shakes: (from, to, hertz, metres). The hand goes to and fro."""
    n = int(seconds * RATE); v = [0.0] * n
    for at, strength in strokes:
        top = 2.2 * strength                      # a full stroke: 2.2 m/s
        swing = 0.05; stop = 0.030 + (0.002 - 0.030) * strength ** 3
        a = int((at - swing) * RATE); b = int(at * RATE); c = b + max(1, int(stop * RATE))
        for i in range(max(a, 0), min(b, n)):
            v[i] += top * 0.5 * (1 - math.cos(math.pi * (i - a) / (b - a)))
        for i in range(max(b, 0), min(c, n)):
            v[i] += top * 0.5 * (1 + math.cos(math.pi * (i - b) / (c - b)))
    for start, end, hertz, metres in shakes:
        a = int(start * RATE); b = int(end * RATE)
        for i in range(a, min(b, n)):
            fade = min(1.0, (i - a) / (0.05 * RATE), (b - i) / (0.05 * RATE))
            v[i] += fade * metres * 2 * math.pi * hertz * math.cos(2 * math.pi * hertz * (i - a) / RATE)
    return v

def bounce(speed_of_frame, bodies, rand):
    """Each loose body flies in its gap as the frame moves. Returns (sample, body, speed of the hit)."""
    hits = []
    place = [0.0] * len(bodies); speed = [0.0] * len(bodies)
    last = 0.0
    for i, v in enumerate(speed_of_frame):
        moved = v - last; last = v
        for b, body in enumerate(bodies):
            s = speed[b] - moved * body.get('feels', 1.0) - body['pull'] * DT
            s -= s * body['drag'] * DT
            p = place[b] + s * DT
            hit = 0.0
            if p <= 0.0 and s < 0.0:
                hit = -s; p = 0.0; s = hit * body['keeps'] * rand.around(body.get('rough', 0.0))
            elif p >= body['gap'] and s > 0.0:
                hit = s; p = body['gap']; s = -hit * body['keeps'] * rand.around(body.get('rough', 0.0))
            if hit > 0.0:
                if hit < body['least']:
                    s = 0.0                        # it rests on the wall
                else:
                    hits.append((i, b, hit))
            place[b] = p; speed[b] = s
    return hits

def ring(seconds, hits, bodies, tones, full, rand, soft_hz, damp):
    """tones[k] = (owner, hertz, seconds to fall 60 dB, level). A hit of body b wakes the tones it owns.
    A slow hit wakes less of what is high. Each hit takes `damp` of what rings in those tones."""
    n = int(seconds * RATE); out = [0.0] * n
    turn = [cmath.exp(complex(-6.9078 / (t60 * RATE), 2 * math.pi * hz / RATE)) for _, hz, t60, _ in tones]
    z = [0j] * len(tones)
    own = [[k for k, t in enumerate(tones) if t[0] == b] for b in range(len(bodies))]
    by_sample = {}
    for i, b, hit in hits: by_sample.setdefault(i, []).append((b, hit))
    live = set()
    for i in range(n):
        for b, hit in by_sample.get(i, ()):
            strength = hit / full
            for k in own[b]:
                hz = tones[k][1]
                wake = 1.0 / (1.0 + (1.0 - min(strength, 1.0)) * (hz / soft_hz) ** 2)
                z[k] = z[k] * damp + strength * wake * rand.around(0.5)
                live.add(k)
        total = 0.0; dead = []
        for k in live:
            zk = z[k] * turn[k]; z[k] = zk
            total += zk.imag * tones[k][3]
            if abs(zk.real) + abs(zk.imag) < 1e-7: dead.append(k)
        for k in dead: live.discard(k); z[k] = 0j
        out[i] = total
    return out

def thumps(seconds, strokes, modes, touch=0.002):
    """A palm on the skin: a push of 2 ms on a few modes. As strong as the cube of the stroke."""
    n = int(seconds * RATE); out = [0.0] * n
    for hz, t60, level in modes:
        turn = cmath.exp(complex(-6.9078 / (t60 * RATE), 2 * math.pi * hz / RATE)); z = 0j
        pushes = {}
        for at, strength in strokes:
            a = int(at * RATE); m = int(touch * RATE)
            for j in range(m):
                pushes[a + j] = pushes.get(a + j, 0.0) + strength ** 3 * (1 - math.cos(2 * math.pi * (j + 0.5) / m)) / m
        for i in range(n):
            z = z * turn + pushes.get(i, 0.0)
            out[i] += z.imag * level
    return out

def tambourine(rand, o):
    slots = int(o.get('slots', 8)); each = int(o.get('each', 11))
    low = o.get('low', 900.0); long = o.get('long', 0.30)
    bodies = []; tones = []
    for b in range(slots):
        # The slots stand round the ring, so each pair feels its own share of its weight.
        bodies.append(dict(gap=0.006 * rand.around(0.3), keeps=o.get('keeps', 0.45) * rand.around(0.2), rough=0.3,
                           feels=0.85 + 0.15 * rand.next(), pull=o.get('pull', 9.8) * (0.3 + 0.7 * rand.next()),
                           drag=3.0, least=0.03))
        # Two discs in a slot, each with its own lowest tone. Each sounds some of a plate's tones.
        for disc in range(2):
            base = low * rand.around(0.12)
            picks = [k for k in range(2, len(PLATE)) if (k + b + 2 * disc) % 4 < 1 or (k * 7 + b * 3 + disc) % 5 == 0]
            for k in picks[: (each + 1 - disc) // 2]:
                hz = base * PLATE[k] * rand.around(0.01)
                if hz > 0.45 * RATE: continue
                t60 = long * (3000.0 / hz) ** 0.55 * rand.around(0.2)
                # A small disc sends out little of what is low: its size is a wavelength at about 2 kHz.
                level = (hz / 2200.0) ** 2 / (1.0 + (hz / 2200.0) ** 2) / (1.0 + (hz / 14000.0) ** 2)
                tones.append((b, hz, t60, level))
    return bodies, tones, dict(full=2.2, soft_hz=o.get('soft', 5000.0), damp=o.get('damp', 0.5),
                               skin=[(210.0, 0.12, 1.0), (340.0, 0.07, 0.5), (880.0, 0.02, 0.25)], skin_level=0.11)

def bells(rand, o):
    count = int(o.get('bells', 12)); each = int(o.get('each', 5))
    low = o.get('low', 3300.0); long = o.get('long', 0.5)
    ratios = [1.0, 1.47, 2.09, 2.56, 3.39, 4.1, 5.3]        # our own: no table for a ball with a cut was found
    levels = [1.0, 0.8, 0.6, 0.45, 0.35, 0.25, 0.2]
    bodies = []; tones = []
    for b in range(count):
        # The bells hang from the strap each its own way, and a pellet meets a round wall at any angle.
        bodies.append(dict(gap=0.016 * rand.around(0.2), keeps=o.get('keeps', 0.55) * rand.around(0.15), rough=0.4,
                           feels=0.7 + 0.3 * rand.next(), pull=o.get('pull', 9.8) * (0.4 + 0.6 * rand.next()),
                           drag=1.0, least=0.04))
        base = low * (0.82 + 0.4 * b / max(1, count - 1)) * rand.around(0.04)
        for k in range(min(each, len(ratios))):
            hz = base * ratios[k] * rand.around(0.015)
            if hz > 0.45 * RATE: continue
            tones.append((b, hz, long * (3300.0 / hz) ** 0.5 * rand.around(0.2), levels[k]))
    return bodies, tones, dict(full=2.2, soft_hz=o.get('soft', 7000.0), damp=o.get('damp', 0.7), skin=[], skin_level=0.0)

def gourd(rand, o):
    peas = int(o.get('peas', 40))
    bodies = []; tones = []
    for b in range(peas):
        # Each pea goes along a line of its own in the round shell, so it feels its own share of the
        # shake and of its weight. It lands on other peas as often as on the wall, so no two bounces are alike.
        bodies.append(dict(gap=0.045 * rand.around(0.35), keeps=o.get('keeps', 0.2), rough=0.9,
                           feels=0.55 + 0.45 * rand.next(), pull=o.get('pull', 9.8) * (0.3 + 0.7 * rand.next()),
                           drag=2.0 * rand.around(0.5), least=0.06))
    # One shell for all: every pea wakes the same few short tones of the gourd's wall.
    shell = [(1400.0, 0.018, 0.5), (2300.0, 0.014, 0.8), (3400.0, 0.011, 1.0), (4700.0, 0.009, 0.9), (6500.0, 0.007, 0.7), (9000.0, 0.005, 0.4)]
    # A tone that the size puts too high for the sample rate is left out.
    shell = [(hz * o.get('size', 1.0), t60, level) for hz, t60, level in shell if hz * o.get('size', 1.0) <= 0.45 * RATE]
    for b in range(peas):
        for hz, t60, level in shell:
            tones.append((b, hz, t60, level))
    return bodies, tones, dict(full=2.2, soft_hz=o.get('soft', 4000.0), damp=1.0, skin=[], skin_level=0.0, shared=len(shell))

def scene():
    """Light shakes, full strokes, and a pattern with accents."""
    strokes = [(4.0 + 0.6 * k, 1.0) for k in range(4)]
    strokes += [(7.0 + 0.6 * k, 0.45) for k in range(4)]
    accents = [1.0, 0.35, 0.55, 0.35, 0.8, 0.35, 0.55, 0.45]
    strokes += [(9.8 + 0.25 * k, accents[k % 8]) for k in range(16)]
    shakes = [(0.3, 1.6, 4.0, 0.03), (2.0, 3.4, 7.0, 0.04)]      # a light shake, and a roll
    return 14.5, strokes, shakes

def main():
    which, out, *rest = sys.argv[1:]
    o = {k: float(v) for k, v in (r.split('=') for r in rest)}
    rand = Rand(int(o.get('seed', 7)))
    bodies, tones, set_ = {'tambourine': tambourine, 'bells': bells, 'gourd': gourd}[which](rand, o)
    seconds, strokes, shakes = scene()
    v = frame_speed(seconds, strokes, shakes)
    hits = bounce(v, bodies, rand)
    if 'shared' in set_:
        # The peas share one shell: fold every pea onto body 0.
        shared = set_['shared']; tones = [(0, hz, t60, level) for _, hz, t60, level in tones[:shared]]
        sound = ring(seconds, [(i, 0, hit) for i, _, hit in hits], bodies[:1], tones, set_['full'], rand, set_['soft_hz'], set_['damp'])
    else:
        sound = ring(seconds, hits, bodies, tones, set_['full'], rand, set_['soft_hz'], set_['damp'])
    # The loudest moment peaks at 0.3, and the palm on the skin at 0.12.
    top = max(abs(x) for x in sound) or 1.0
    sound = [x * 0.3 / top for x in sound]
    if set_['skin']:
        skin = thumps(seconds, [x for x in strokes if x[1] > 0.5], set_['skin'])
        top = max(abs(x) for x in skin) or 1.0
        sound = [a + 0.12 * b / top for a, b in zip(sound, skin)]
    peak = max(abs(s) for s in sound)
    with wave.open(out, 'wb') as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE)
        w.writeframes(b''.join(struct.pack('<h', int(max(-1.0, min(1.0, s)) * 32767)) for s in sound))
    # What happened, for the notes.
    def within(a, b): return [h for h in hits if a * RATE <= h[0] < b * RATE]
    one = within(4.0, 4.6)
    first = one[0][0] if one else 0
    late = [h for h in one if h[0] - first > 0.010 * RATE]
    print(f"{which}: {len(bodies)} bodies, {len(tones)} tones, peak {peak:.2f}")
    print(f"  one full stroke: {len(one)} hits; the first {sum(1 for h in one if h[0]-first <= 0.010*RATE)} within 10 ms, "
          f"then {len(late)} more until {1000*((one[-1][0]-first)/RATE if one else 0):.0f} ms")
    print(f"  a light shake at 4 Hz for 1.3 s: {len(within(0.3, 1.7))} hits, strongest {max([h[2] for h in within(0.3,1.7)] or [0]):.2f} m/s")

main()
