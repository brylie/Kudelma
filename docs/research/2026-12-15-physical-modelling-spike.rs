//! Throwaway prototypes behind the research snapshot
//! `2026-12-15-physical-modelling.md`. Not part of the workspace, and not a
//! design: it shows that the models run in tune, and what their inner loops
//! cost. The waveguide structures follow J. O. Smith, *Physical Audio Signal
//! Processing*. The friction curve, its constants, the string's impedance, and
//! the body are our own choices, not measurements.
//!
//! Run: make a new binary crate outside the workspace, add `loom-dsp` as a path
//! dependency, use this file as `src/main.rs`, and run it with `--release`. An
//! argument names a folder for the WAV renders.
use loom_dsp::modal::{Bank, Body, Settings};
use std::{f64::consts::PI, hint::black_box, io::Write, time::Instant};

const FS: f64 = 48_000.0;

/// A delay line read with a third-order Lagrange fraction.
struct Line {
    buf: Vec<f32>,
    at: usize,
}
impl Line {
    fn new() -> Self {
        Self {
            buf: vec![0.0; 4096],
            at: 0,
        }
    }
    #[inline(always)]
    fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & 4095;
        self.buf[self.at] = x;
    }
    /// The value `d` frames before the last pushed one (d >= 1).
    #[inline(always)]
    fn read(&self, d: f32) -> f32 {
        let i = d as usize;
        let t = d - i as f32;
        let g = |k: usize| self.buf[(self.at.wrapping_sub(k)) & 4095];
        let (a, b, c, e) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        // Lagrange at nodes -1, 0, 1, 2
        a * (-t * (t - 1.0) * (t - 2.0) / 6.0)
            + b * ((t + 1.0) * (t - 1.0) * (t - 2.0) / 2.0)
            + c * (-(t + 1.0) * t * (t - 2.0) / 2.0)
            + e * ((t + 1.0) * t * (t - 1.0) / 6.0)
    }
}

/// N two-pole modes in f32, laid out so the compiler can vectorise.
struct Modes<const N: usize> {
    y1: [f32; N],
    y2: [f32; N],
    a1: [f32; N],
    a2: [f32; N],
    b: [f32; N],
    g: [f32; N],
}
impl<const N: usize> Modes<N> {
    fn new(hz: impl Fn(usize) -> f64, t60: impl Fn(usize) -> f64, g: impl Fn(usize) -> f64, fs: f64) -> Self {
        let mut m = Self {
            y1: [0.0; N],
            y2: [0.0; N],
            a1: [0.0; N],
            a2: [0.0; N],
            b: [0.0; N],
            g: [0.0; N],
        };
        for k in 0..N {
            let f = hz(k);
            if f >= 0.45 * fs {
                continue;
            }
            let r = (-6.907755 / (t60(k) * fs)).exp();
            let th = 2.0 * PI * f / fs;
            m.a1[k] = (2.0 * r * th.cos()) as f32;
            m.a2[k] = (-r * r) as f32;
            m.b[k] = th.sin() as f32;
            m.g[k] = g(k) as f32;
        }
        m
    }
    #[inline(always)]
    fn tick(&mut self, x: f32) -> f32 {
        let mut y = [0.0f32; N];
        for k in 0..N {
            y[k] = self.a1[k] * self.y1[k] + self.a2[k] * self.y2[k] + self.b[k] * x;
        }
        self.y2 = self.y1;
        self.y1 = y;
        let mut acc = [0.0f32; 4];
        for (y, g) in y.chunks_exact(4).zip(self.g.chunks_exact(4)) {
            for i in 0..4 {
                acc[i] += y[i] * g[i];
            }
        }
        acc[0] + acc[1] + acc[2] + acc[3]
    }
}
/// A PLACEHOLDER body: invented modes, only to cost a body and hear the idea.
fn body(fs: f64) -> Modes<24> {
    Modes::new(
        |k| 220.0 * 1.145f64.powi(k as i32),
        |k| 0.12 / (1.0 + 0.12 * k as f64),
        |k| if k % 2 == 0 { 0.05 } else { -0.04 },
        fs,
    )
}

/// A bowed string: two segments, the bow's friction solved exactly, with the
/// memory of whether the string was sticking or slipping.
struct Bowed {
    nut: Line,
    bridge: Line,
    lp: f32,
    sticking: bool,
    fs: f32,
    half_z: f32,
}
impl Bowed {
    fn new(fs: f64) -> Self {
        Self {
            nut: Line::new(),
            bridge: Line::new(),
            lp: 0.0,
            sticking: true,
            fs: fs as f32,
            half_z: 1.0 / (2.0 * 0.35),
        }
    }
    #[inline(always)]
    fn tick(&mut self, hz: f32, vb: f32, force: f32, beta: f32) -> f32 {
        const MS: f32 = 0.8;
        const MD: f32 = 0.3;
        const V0: f32 = 0.1;
        // Round trip, less the one-frame push delays and the filter's delay (about 0.67 frames at a = 0.4).
        let total = self.fs / hz - 0.67;
        let from_nut = -0.998 * self.nut.read((total * (1.0 - beta) - 1.0).max(1.0));
        let b = self.bridge.read((total * beta - 1.0).max(1.0));
        self.lp += 0.6 * (b - self.lp);
        let from_bridge = -0.985 * self.lp;
        let vh = from_nut + from_bridge;
        let dh = vb - vh;
        let (s, a) = (dh.signum(), dh.abs());
        let k = force.max(0.0) * self.half_z;
        let c = a - k * MD;
        let h = V0 - c;
        let disc = h * h - 4.0 * (k * (MS - MD) * V0 - c * V0);
        let slip = if disc >= 0.0 { 0.5 * (-h + disc.sqrt()) } else { -1.0 };
        let can_stick = a <= k * MS;
        self.sticking = can_stick && (self.sticking || slip <= 0.0);
        let v = if self.sticking { vb } else { vb - s * slip.max(0.0) };
        let add = v - vh;
        self.nut.push(from_bridge + add);
        self.bridge.push(from_nut + add);
        b
    }
}

/// A plucked string in one loop, with a pick-position comb on the burst.
struct Pluck {
    line: Line,
    lp: f32,
    rng: u32,
    left: u32,
    comb: Line,
}
impl Pluck {
    fn new() -> Self {
        Self {
            line: Line::new(),
            lp: 0.0,
            rng: 1,
            left: 0,
            comb: Line::new(),
        }
    }
    #[inline(always)]
    fn tick(&mut self, hz: f32, hit: bool) -> f32 {
        if hit {
            self.left = (FS as f32 / hz) as u32;
        }
        let mut e = 0.0;
        if self.left > 0 {
            self.left -= 1;
            self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
            e = self.rng as f32 / 2147483648.0 - 1.0;
        }
        self.comb.push(e);
        let e = e - self.comb.read(FS as f32 / hz * 0.18);
        let y = self.line.read(FS as f32 / hz - 1.0 - 0.25);
        self.lp += 0.8 * (y - self.lp);
        self.line.push(0.3 * e + 0.996 * self.lp);
        y
    }
}

/// A cylinder driven by a quasi-static reed (Bernoulli flow, the reed a spring).
struct Reed {
    bore: Line,
    lp: f32,
}
impl Reed {
    fn new() -> Self {
        Self {
            bore: Line::new(),
            lp: 0.0,
        }
    }
    #[inline(always)]
    fn tick(&mut self, hz: f32, mouth: f32, zeta: f32, fs: f32) -> f32 {
        let x = self.bore.read(fs / hz * 0.5 - 1.0 - 1.0);
        self.lp += 0.5 * (x - self.lp);
        let pin = -0.97 * self.lp;
        // Solve gamma - D - 2 pin = zeta (1 - D) sqrt(D), D the drop over the reed.
        let q = mouth - 2.0 * pin;
        let s = q.signum();
        let a = q.abs();
        let drop = if s > 0.0 && a >= 1.0 {
            a
        } else {
            let mut y = a.sqrt();
            for _ in 0..4 {
                let f = y * y + zeta * y * (1.0 - s * y * y) - a;
                let d = 2.0 * y + zeta * (1.0 - 3.0 * s * y * y);
                y = (y - f / d.max(0.05)).max(0.0);
            }
            y * y
        };
        let p = mouth - s * drop;
        self.bore.push(p - pin);
        p
    }
}

/// A shaker: random hits in a decaying cloud, through four resonances.
struct Shaker {
    rng: u32,
    energy: f32,
    env: f32,
    m: Modes<4>,
}
impl Shaker {
    fn new() -> Self {
        Self {
            rng: 7,
            energy: 0.0,
            env: 0.0,
            m: Modes::new(|k| 2600.0 + 1300.0 * k as f64, |_| 0.004, |_| 0.5, FS),
        }
    }
    #[inline(always)]
    fn next(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        self.rng as f32 / 4294967296.0
    }
    #[inline(always)]
    fn tick(&mut self, shake: f32) -> f32 {
        self.energy = self.energy * 0.9995 + shake;
        if self.next() < 0.02 {
            self.env += self.energy;
        }
        self.env *= 0.95;
        let n = self.next() * 2.0 - 1.0;
        self.m.tick(n * self.env)
    }
}

/// Times one frame of `f`, over 400 runs of 4800 frames.
fn time(name: &str, mut f: impl FnMut() -> f32) {
    for _ in 0..48_000 {
        black_box(f());
    }
    let mut runs: Vec<f64> = (0..400)
        .map(|_| {
            let t = Instant::now();
            for _ in 0..4800 {
                black_box(f());
            }
            t.elapsed().as_nanos() as f64 / 4800.0
        })
        .collect();
    runs.sort_by(f64::total_cmp);
    println!(
        "{name:<44} best {:6.1}  median {:6.1} ns/frame   {:5.2}% of real time (best)",
        runs[0],
        runs[200],
        runs[0] / 20833.3 * 100.0
    );
}
/// Writes a mono 16-bit WAV, when a folder was given.
fn wav(dir: &Option<String>, name: &str, x: &[f32]) {
    let Some(dir) = dir else { return };
    let peak = x.iter().fold(1e-9f32, |a, b| a.max(b.abs()));
    let mut f = std::fs::File::create(format!("{dir}/{name}.wav")).unwrap();
    let n = x.len() as u32 * 2;
    f.write_all(b"RIFF").unwrap();
    f.write_all(&(36 + n).to_le_bytes()).unwrap();
    f.write_all(b"WAVEfmt ").unwrap();
    for v in [16u32, 0x0001_0001, 48000, 96000, 0x0010_0002] {
        f.write_all(&v.to_le_bytes()).unwrap();
    }
    f.write_all(b"data").unwrap();
    f.write_all(&n.to_le_bytes()).unwrap();
    for s in x {
        f.write_all(&((s / peak * 0.6 * 32767.0) as i16).to_le_bytes()).unwrap();
    }
}
/// The period by the best autocorrelation between 0.4 and 2.5 expected periods, and its strength.
fn pitch(x: &[f32], hz: f64, fs: f64) -> (f64, f64) {
    let m = x.iter().map(|v| *v as f64).sum::<f64>() / x.len() as f64;
    let x: Vec<f64> = x.iter().map(|v| *v as f64 - m).collect();
    let (lo, hi) = ((fs / hz * 0.4) as usize, (fs / hz * 2.5) as usize);
    let n = x.len() - hi - 1;
    let r = |l: usize| {
        let (mut a, mut b, mut c) = (0.0, 1e-30, 1e-30);
        for i in 0..n {
            a += x[i] * x[i + l];
            b += x[i] * x[i];
            c += x[i + l] * x[i + l];
        }
        a / (b * c as f64).sqrt()
    };
    let v: Vec<f64> = (lo..=hi).map(r).collect();
    let top = v.iter().cloned().fold(-1.0, f64::max);
    let i = (1..v.len() - 1)
        .find(|&i| v[i] > top - 0.02 && v[i] >= v[i - 1] && v[i] >= v[i + 1])
        .unwrap_or(1);
    let d = 0.5 * (v[i - 1] - v[i + 1]) / (v[i - 1] - 2.0 * v[i] + v[i + 1]);
    (fs / ((lo + i) as f64 + d), v[i])
}
/// How far `a` is above `b`, in cents.
fn cents(a: f64, b: f64) -> f64 {
    1200.0 * (a / b).log2()
}

/// Runs the checks, the renders, and the timings.
fn main() {
    println!("== checks");
    for hz in [130.81, 220.0, 440.0, 880.0] {
        for over in [1.0, 2.0] {
            let fs = FS * over;
            let mut s = Bowed::new(fs);
            let y: Vec<f32> = (0..(fs * 2.0) as usize)
                .map(|i| s.tick(hz as f32, 0.2 * (i as f32 / (0.05 * fs as f32)).min(1.0), 0.6, 0.11))
                .collect();
            let (f, r) = pitch(&y[fs as usize..fs as usize + (fs * 0.3) as usize], hz, fs);
            println!(
                "bowed {hz:7.2} Hz x{over}: {f:8.2} Hz ({:+6.1} cents) periodicity {r:.3}",
                cents(f, hz)
            );
        }
        let mut p = Pluck::new();
        let y: Vec<f32> = (0..48000).map(|i| p.tick(hz as f32, i == 0)).collect();
        let (f, r) = pitch(&y[4800..19200], hz, FS);
        println!(
            "pluck {hz:7.2} Hz   : {f:8.2} Hz ({:+6.1} cents) periodicity {r:.3}",
            cents(f, hz)
        );
        let mut c = Reed::new();
        let y: Vec<f32> = (0..96000)
            .map(|i| c.tick(hz as f32, 0.45 * (i as f32 / 2400.0).min(1.0), 0.5, FS as f32))
            .collect();
        let (f, r) = pitch(&y[48000..62400], hz, FS);
        println!(
            "reed  {hz:7.2} Hz   : {f:8.2} Hz ({:+6.1} cents) periodicity {r:.3}",
            cents(f, hz)
        );
    }
    println!("== reed: level against mouth pressure (1 closes the reed)");
    for m in [0.2, 0.3, 0.33, 0.36, 0.4, 0.5, 0.7, 0.9, 1.1] {
        let mut c = Reed::new();
        let y: Vec<f32> = (0..96000)
            .map(|i| c.tick(220.0, m * (i as f32 / 2400.0).min(1.0), 0.5, FS as f32))
            .collect();
        let t = &y[72000..];
        let mean = t.iter().sum::<f32>() / t.len() as f32;
        let rms = (t.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / t.len() as f32).sqrt();
        println!("  {m:.2}: {rms:.4}");
    }
    println!("== bowed 220 Hz, 0.2 m/s: H one slip a period at pitch, o other. Rows bow force (N), columns beta");
    let betas = [0.03, 0.05, 0.08, 0.11, 0.15, 0.2];
    println!("          {betas:?}");
    for slow in [true, false] {
        println!(
            "  {}",
            if slow {
                "from rest, 50 ms start"
            } else {
                "started at 0.8 N and beta 0.11, then moved over 0.5 s"
            }
        );
        for n in [0.02, 0.05, 0.1, 0.2, 0.4, 0.8, 1.6, 3.2, 6.4] {
            print!("  {n:5.2} N  ");
            for b in betas {
                let mut s = Bowed::new(FS);
                let (mut slips, mut was) = (0, true);
                let mut y = vec![];
                for i in 0..144000 {
                    let t = ((i as f32 - 24000.0) / 24000.0).clamp(0.0, 1.0);
                    let (f, be) = if slow {
                        (n, b)
                    } else {
                        (0.8 * (n / 0.8f32).powf(t), 0.11 + (b - 0.11) * t)
                    };
                    let o = s.tick(220.0, 0.2 * (i as f32 / 2400.0).min(1.0), f, be);
                    if i >= 96000 {
                        if was && !s.sticking {
                            slips += 1;
                        }
                        y.push(o);
                    }
                    was = s.sticking;
                }
                let (f, r) = pitch(&y[..14400], 220.0, FS);
                print!(
                    "{}",
                    if (slips as f64 / 220.0 - 1.0).abs() < 0.03 && cents(f, 220.0).abs() < 60.0 && r > 0.95 {
                        "    H"
                    } else {
                        "    o"
                    }
                );
            }
            println!();
        }
    }

    println!("== LFO as bow speed, 196 Hz, peak 0.3 m/s: steady share of the 50 ms windows with no reversal in them");
    for rate in [0.25f32, 0.5, 1.0, 2.0, 4.0] {
        for (name, base, swing) in [
            ("force fixed at 0.5 N", 0.5f32, 0.0f32),
            ("force follows speed, 0.05 to 0.6 N", 0.05, 0.55),
        ] {
            let lfo = |i: usize| (2.0 * std::f32::consts::PI * rate * i as f32 / 48000.0).sin();
            let mut s = Bowed::new(FS);
            let y: Vec<f32> = (0..48000 * 21)
                .map(|i| {
                    let l = lfo(i);
                    s.tick(196.0, 0.3 * l, base + swing * l.abs(), 0.11)
                })
                .collect();
            let (mut all, mut good) = (0, 0);
            for w in 20..420 {
                let at = w * 2400;
                if (2.0 * rate * at as f32 / 48000.0 + 1e-3).floor()
                    != (2.0 * rate * (at + 2399) as f32 / 48000.0 - 1e-3).floor()
                {
                    continue;
                }
                all += 1;
                let (f, r) = pitch(&y[at..at + 2400], 196.0, FS);
                good += (r > 0.95 && cents(f, 196.0).abs() < 60.0) as u32;
            }
            println!(
                "  {rate:4.2} Hz, {name:<36} {good:3} of {all:3} = {:3.0}%",
                good as f64 / all as f64 * 100.0
            );
        }
    }
    let dir = std::env::args().nth(1);
    let mut s = Bowed::new(FS);
    let mut bd = body(FS);
    wav(
        &dir,
        "lfo-bowed-string",
        &(0..48000 * 12)
            .map(|i| {
                let t = i as f32 / 48000.0;
                let rate = if t < 6.0 { 0.5 } else { 2.0 };
                let l = (2.0 * std::f32::consts::PI * rate * t).sin();
                let v = s.tick(196.0, 0.3 * l, 0.15 + 0.5 * l.abs(), 0.11);
                0.3 * v + bd.tick(v)
            })
            .collect::<Vec<_>>(),
    );
    let mut s = Bowed::new(FS);
    let mut bd = body(FS);
    wav(
        &dir,
        "bow-position-sweep",
        &(0..48000 * 8)
            .map(|i| {
                let t = i as f32 / 48000.0;
                let v = s.tick(196.0, 0.2 * (t / 0.05).min(1.0), 0.6, 0.2 - 0.17 * t / 8.0);
                0.3 * v + bd.tick(v)
            })
            .collect::<Vec<_>>(),
    );
    let mut c = Reed::new();
    wav(
        &dir,
        "reed-breath-swell",
        &(0..48000 * 8)
            .map(|i| {
                let t = i as f32 / 48000.0;
                c.tick(196.0, 0.9 * (PI as f32 * t / 8.0).sin(), 0.5, FS as f32)
            })
            .collect::<Vec<_>>(),
    );
    let mut p = Pluck::new();
    let mut bd = body(FS);
    let notes = [146.83, 196.0, 220.0, 293.66];
    wav(
        &dir,
        "plucked-string",
        &(0..48000 * 6)
            .map(|i| {
                let v = p.tick(notes[(i / 36000) % 4], i % 36000 == 0);
                0.4 * v + bd.tick(v)
            })
            .collect::<Vec<_>>(),
    );
    let mut m: Modes<32> = Modes::new(
        |k| 262.0 * Body::Bar.ratio(k),
        |k| 1.2 / (1.0 + k as f64 * 1.5),
        |k| 1.0 / (k as f64 + 1.0),
        FS,
    );
    wav(
        &dir,
        "struck-bar",
        &(0..48000 * 4)
            .map(|i| m.tick(if i % 24000 == 0 { 1.0 } else { 0.0 }))
            .collect::<Vec<_>>(),
    );

    println!("== cost, one voice, one thread, wall time");
    for n in [8, 16, 32] {
        let mut b = Bank::new();
        b.set(
            Settings {
                body: Body::String,
                modes: n,
                hz: 110.0,
                decay: 3.0,
                damping: 0.1,
                position: 0.2,
            },
            FS,
        );
        assert_eq!(b.live(), n);
        let mut i = 0u32;
        time(&format!("Modal, today's loom-dsp Bank, f64, {n} modes"), || {
            i += 1;
            b.tick(0.0, i % 24000 == 1) as f32
        });
    }
    let mut a: Modes<16> = Modes::new(|k| 110.0 * (k + 1) as f64, |_| 3.0, |_| 0.05, FS);
    let mut i = 0u32;
    time("Modal, f32 laid out for SIMD, 16 modes", || {
        i += 1;
        a.tick((i % 24000 == 1) as u8 as f32)
    });
    let mut a: Modes<32> = Modes::new(|k| 110.0 * (k + 1) as f64, |_| 3.0, |_| 0.05, FS);
    let mut i = 0u32;
    time("Modal, f32 laid out for SIMD, 32 modes", || {
        i += 1;
        a.tick((i % 24000 == 1) as u8 as f32)
    });
    let mut p = Pluck::new();
    let mut i = 0u32;
    time("Plucked string", || {
        i += 1;
        p.tick(black_box(220.0), i % 24000 == 1)
    });
    let mut p = Pluck::new();
    let mut bd = body(FS);
    let mut i = 0u32;
    time("Plucked string + 24-mode body", || {
        i += 1;
        let v = p.tick(black_box(220.0), i % 24000 == 1);
        bd.tick(v)
    });
    let mut s = Bowed::new(FS);
    time("Bowed string", || {
        s.tick(black_box(220.0), black_box(0.2), black_box(0.6), black_box(0.11))
    });
    let mut s = Bowed::new(FS);
    let mut bd = body(FS);
    time("Bowed string + 24-mode body", || {
        let v = s.tick(black_box(220.0), black_box(0.2), black_box(0.6), black_box(0.11));
        bd.tick(v)
    });
    let mut s = Bowed::new(FS * 2.0);
    let mut bd = body(FS);
    time("Bowed string at 2x (no filters) + body", || {
        let a = s.tick(black_box(220.0), black_box(0.2), black_box(0.6), black_box(0.11));
        let b = s.tick(black_box(220.0), black_box(0.2), black_box(0.6), black_box(0.11));
        bd.tick(0.5 * (a + b))
    });
    let mut c = Reed::new();
    time("Reed and cylinder", || {
        c.tick(black_box(220.0), black_box(0.45), black_box(0.5), FS as f32)
    });
    let mut k = Shaker::new();
    let mut i = 0u32;
    time("Shaker, 4 resonances", || {
        i += 1;
        k.tick(if i % 12000 < 600 { 0.001 } else { 0.0 })
    });
    let mut sv: Vec<_> = (0..24).map(|_| Bowed::new(FS)).collect();
    let mut rv: Vec<_> = (0..12).map(|_| Reed::new()).collect();
    let mut pv: Vec<_> = (0..6).map(|_| Pluck::new()).collect();
    let mut mv: Vec<Modes<32>> = (0..8)
        .map(|j| Modes::new(move |k| (80.0 + 9.0 * j as f64) * (k + 1) as f64, |_| 3.0, |_| 0.05, FS))
        .collect();
    let mut bv: Vec<_> = (0..8).map(|_| body(FS)).collect();
    let mut i = 0u32;
    time("50 voices: 24 bowed 12 reed 6 pluck 8 modal, 8 bodies", || {
        i += 1;
        let hit = i % 24000 == 1;
        let mut o = 0.0;
        for (j, s) in sv.iter_mut().enumerate() {
            o += s.tick(110.0 + 17.0 * j as f32, 0.2, 0.6, 0.11);
        }
        for (j, c) in rv.iter_mut().enumerate() {
            o += c.tick(150.0 + 21.0 * j as f32, 0.45, 0.5, FS as f32);
        }
        for (j, p) in pv.iter_mut().enumerate() {
            o += p.tick(120.0 + 30.0 * j as f32, hit);
        }
        for m in &mut mv {
            o += m.tick(hit as u8 as f32);
        }
        let mut t = 0.0;
        for b in &mut bv {
            t += b.tick(o);
        }
        t
    });
}
