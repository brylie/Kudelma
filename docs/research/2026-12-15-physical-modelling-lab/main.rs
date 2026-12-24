use lab::*;
use std::io::Write;
const NAMES: [&str; 8] = ["bowed", "plucked", "reed", "flute", "brass", "solid", "drum", "shaker"];
fn wav(name: &str, x: &[f32]) {
    let pk = x.iter().fold(1e-9f32, |a, b| a.max(b.abs()));
    let mut f = std::fs::File::create(format!("wav/{name}.wav")).unwrap();
    let n = x.len() as u32 * 2;
    f.write_all(b"RIFF").unwrap();
    f.write_all(&(36 + n).to_le_bytes()).unwrap();
    f.write_all(b"WAVEfmt ").unwrap();
    for v in [16u32, 0x10001, 48000, 96000, 0x100002] {
        f.write_all(&v.to_le_bytes()).unwrap();
    }
    f.write_all(b"data").unwrap();
    f.write_all(&n.to_le_bytes()).unwrap();
    for s in x {
        f.write_all(&((s / pk * 0.6 * 32767.0) as i16).to_le_bytes()).unwrap();
    }
}
fn pitch(x: &[f32], hz: f64) -> (f64, f64) {
    let fs = 48000.0;
    let m = x.iter().map(|v| *v as f64).sum::<f64>() / x.len() as f64;
    let x: Vec<f64> = x.iter().map(|v| *v as f64 - m).collect();
    let (lo, hi) = ((fs / hz * 0.4) as usize, (fs / hz * 2.5) as usize);
    let n = x.len() - hi - 1;
    let v: Vec<f64> = (lo..=hi)
        .map(|l| {
            let (mut a, mut b, mut c) = (0.0, 1e-30, 1e-30f64);
            for i in 0..n {
                a += x[i] * x[i + l];
                b += x[i] * x[i];
                c += x[i + l] * x[i + l];
            }
            a / f64::sqrt(b * c)
        })
        .collect();
    let top = v.iter().cloned().fold(-1.0, f64::max);
    let i = (1..v.len() - 1)
        .find(|&i| v[i] > top - 0.02 && v[i] >= v[i - 1] && v[i] >= v[i + 1])
        .unwrap_or(1);
    let d = 0.5 * (v[i - 1] - v[i + 1]) / (v[i - 1] - 2.0 * v[i] + v[i + 1]);
    (fs / ((lo + i) as f64 + d), v[i])
}
pub const P: [[f32; 4]; 8] = [
    [0.72, 0.66, 0.4, 0.7],
    [0.3, 0.3, 0.6, 0.6],
    [0.45, 0.45, 0.1, 0.5],
    [0.6, 0.5, 0.2, 0.5],
    [0.6, 0.5, 0.3, 0.0],
    [0.1, 0.5, 0.5, 0.7],
    [0.3, 0.3, 0.4, 0.0],
    [0.5, 0.6, 0.6, 0.7],
];
fn main() {
    for k in 0..6 {
        for hz in [110.0, 220.0, 440.0, 880.0] {
            let mut v = Voice::new(k, 48000.0);
            v.p = P[k];
            v.hz = hz;
            v.gate = true;
            v.hit = true;
            let y: Vec<f32> = (0..96000).map(|_| v.tick()).collect();
            let w = if matches!(k, 1 | 5) {
                &y[2400..16800]
            } else {
                &y[72000..86400]
            };
            let (f, r) = pitch(w, hz as f64);
            let rms = (w.iter().map(|v| v * v).sum::<f32>() / w.len() as f32).sqrt();
            println!(
                "{:<8} {hz:5} Hz: {f:8.2} Hz {:+7.1} cents periodicity {r:.3} rms {rms:.4} peak {:.2}",
                NAMES[k],
                1200.0 * (f / hz as f64).log2(),
                y.iter().fold(0.0f32, |a, b| a.max(b.abs()))
            );
        }
    }
    for (k, what) in [(3usize, "flute, jet length"), (4, "brass, lip tension")] {
        print!("{what} 0..1 at 220 Hz:");
        for i in 0..=10 {
            let mut v = Voice::new(k, 48000.0);
            v.p = P[k];
            v.p[1] = i as f32 / 10.0;
            v.hz = 220.0;
            v.gate = true;
            let y: Vec<f32> = (0..96000).map(|_| v.tick()).collect();
            let (f, _) = pitch(&y[72000..86400], 220.0);
            let pk = y[72000..].iter().fold(0.0f32, |a, b| a.max(b.abs()));
            print!(" {f:.0}({pk:.2})");
        }
        println!();
    }
    // Wild controls: must stay finite and bounded, and say how often a voice had to be reset.
    for k in 0..8 {
        let mut v = Voice::new(k, 48000.0);
        let mut r = 1u32;
        let mut n = || {
            r ^= r << 13;
            r ^= r >> 17;
            r ^= r << 5;
            r as f32 / 4294967296.0
        };
        let (mut pk, mut clip) = (0.0f32, 0);
        for i in 0..48000 * 20 {
            if i % 1200 == 0 {
                for j in 0..4 {
                    v.p[j] = n();
                }
                v.hz = 40.0 * 50f32.powf(n());
                v.gate = n() > 0.3;
                v.hit = n() > 0.5;
            }
            let y = v.tick();
            assert!(y.is_finite());
            pk = pk.max(y.abs());
            clip += (y.abs() >= 4.0) as u32;
        }
        println!("wild {:<8} peak {pk:.2}, at the limit {clip} frames", NAMES[k]);
    }
    for k in 0..8 {
        let mut v = Voice::new(k, 48000.0);
        v.p = P[k];
        v.gate = true;
        v.hit = true;
        let mut best = f64::MAX;
        for _ in 0..100 {
            let t = std::time::Instant::now();
            for _ in 0..4800 {
                std::hint::black_box(v.tick());
            }
            best = best.min(t.elapsed().as_nanos() as f64 / 4800.0);
        }
        println!("cost {:<8} {best:.1} ns/frame", NAMES[k]);
    }
    let mel = [196.0, 220.0, 261.63, 293.66, 329.63, 293.66, 261.63, 220.0];
    for (name, k, p, oct, step) in [
        ("flute", 3usize, P[3], 2.0f32, 24000usize),
        ("brass", 4, P[4], 1.0, 30000),
        ("marimba", 5, P[5], 1.0, 12000),
        ("kalimba", 5, [0.35, 0.6, 0.5, 0.7], 1.0, 14000),
        ("bell", 5, [0.6, 0.8, 0.5, 0.7], 1.0, 72000),
        ("singing-bowl", 5, [0.9, 0.25, 0.8, 0.7], 1.0, 120000),
        ("drum", 6, P[6], 0.6, 12000),
        ("shaker", 7, P[7], 1.0, 9000),
        ("clarinet", 2, P[2], 1.0, 24000),
    ] {
        let mut v = Voice::new(k, 48000.0);
        v.p = p;
        let y: Vec<f32> = (0..(step * 8).min(48000 * 12))
            .map(|i| {
                if i % step == 0 {
                    v.hz = mel[(i / step) % 8] * oct;
                    v.gate = true;
                    v.hit = true;
                }
                if i % step == step * 4 / 5 {
                    v.gate = false;
                }
                v.tick()
            })
            .collect();
        wav(name, &y);
    }
    // A quartet of bowed voices, then a section of eight players on one line.
    let chords = [
        [392.0, 293.66, 246.94, 98.0f32],
        [392.0, 261.63, 220.0, 110.0],
        [369.99, 293.66, 220.0, 73.42],
        [392.0, 293.66, 246.94, 98.0],
    ];
    let play = |who: usize, parts: &dyn Fn(usize, usize) -> f32, spread: f32| -> Vec<f32> {
        let mut vs: Vec<Voice> = (0..who)
            .map(|_| {
                let mut v = Voice::new(BOWED, 48000.0);
                v.p = [0.68, 0.6, 0.4, 0.7];
                v
            })
            .collect();
        let step = 96000;
        (0..step * 4)
            .map(|i: usize| {
                let t = i as f32 / 48000.0;
                vs.iter_mut()
                    .enumerate()
                    .map(|(j, v)| {
                        let x = j as f32;
                        let late = (spread * 2400.0 * ((x * 2.399).sin() + 1.0)) as usize;
                        let at = i.saturating_sub(late);
                        let wob = 1.0
                            + 0.004 * (2.0 * std::f32::consts::PI * (5.1 + 0.17 * x) * t + x * 1.7).sin()
                            + spread * 0.003 * (x * 4.1).sin();
                        v.hz = parts(j, at / step) * wob;
                        v.p[0] = 0.5 + 0.2 * if (at / step) % 2 == 0 { 1.0 } else { -1.0 };
                        v.gate = at % step < step * 19 / 20;
                        v.tick()
                    })
                    .sum()
            })
            .collect()
    };
    wav("string-quartet", &play(4, &|j, c| chords[c.min(3)][j], 0.0));
    let line = [196.0, 220.0, 246.94, 196.0f32];
    wav("section-of-eight", &play(8, &|_, c| line[c.min(3)], 1.0));
    wav("same-line-solo", &play(1, &|_, c| line[c.min(3)], 0.0));
    for n in [1, 4, 16, 64] {
        let mut vs: Vec<Voice> = (0..n)
            .map(|j| {
                let mut v = Voice::new(BOWED, 48000.0);
                v.p = P[0];
                v.hz = 100.0 + 9.0 * j as f32;
                v.gate = true;
                v
            })
            .collect();
        let mut best = f64::MAX;
        for _ in 0..60 {
            let t = std::time::Instant::now();
            for _ in 0..4800 {
                std::hint::black_box(vs.iter_mut().map(|v| v.tick()).sum::<f32>());
            }
            best = best.min(t.elapsed().as_nanos() as f64 / 4800.0);
        }
        println!(
            "{n:>3} bowed voices with bodies: {best:7.1} ns/frame, {:.2}% of real time, {} KB",
            best / 208.333,
            n * (32768 + std::mem::size_of::<Voice>()) / 1024
        );
    }
}
