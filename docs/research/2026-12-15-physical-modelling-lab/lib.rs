//! Throwaway instrument prototypes, run by `main.rs` (checks, renders) and by
//! a browser page (live). Our own code from published physics; std only.
use std::f32::consts::PI;
pub struct Line {
    buf: Vec<f32>,
    at: usize,
}
impl Line {
    pub fn new() -> Self {
        Self {
            buf: vec![0.0; 4096],
            at: 0,
        }
    }
    #[inline(always)]
    pub fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & 4095;
        self.buf[self.at] = x;
    }
    #[inline(always)]
    pub fn read(&self, d: f32) -> f32 {
        let d = d.clamp(1.0, 4090.0);
        let i = d as usize;
        let t = d - i as f32;
        let g = |k: usize| self.buf[self.at.wrapping_sub(k) & 4095];
        let (a, b, c, e) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        a * (-t * (t - 1.0) * (t - 2.0) / 6.0)
            + b * ((t + 1.0) * (t - 1.0) * (t - 2.0) / 2.0)
            + c * (-(t + 1.0) * t * (t - 2.0) / 2.0)
            + e * ((t + 1.0) * t * (t - 1.0) / 6.0)
    }
}
pub struct Noise(u32);
impl Noise {
    #[inline(always)]
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / 2147483648.0 - 1.0
    }
}
/// A ring of decaying sines. `set` gives mode k its pitch, decay, and level.
pub struct Modes {
    n: usize,
    y1: [f32; 32],
    y2: [f32; 32],
    a1: [f32; 32],
    a2: [f32; 32],
    b: [f32; 32],
    g: [f32; 32],
}
impl Modes {
    fn new(n: usize) -> Self {
        let z = [0.0; 32];
        Self {
            n,
            y1: z,
            y2: z,
            a1: z,
            a2: z,
            b: z,
            g: z,
        }
    }
    fn set(&mut self, k: usize, hz: f32, t60: f32, g: f32, fs: f32) {
        if hz >= 0.45 * fs {
            self.g[k] = 0.0;
            self.b[k] = 0.0;
            self.a1[k] = 0.0;
            self.a2[k] = 0.0;
            return;
        }
        let r = (-6.9078 / (t60.max(0.002) * fs)).exp();
        let th = 2.0 * PI * hz / fs;
        self.a1[k] = 2.0 * r * th.cos();
        self.a2[k] = -r * r;
        self.b[k] = th.sin();
        self.g[k] = g;
    }
    #[inline(always)]
    fn tick(&mut self, x: f32) -> f32 {
        let mut o = 0.0;
        for k in 0..self.n {
            let y = self.a1[k] * self.y1[k] + self.a2[k] * self.y2[k] + self.b[k] * x;
            self.y2[k] = self.y1[k];
            self.y1[k] = y;
            o += y * self.g[k];
        }
        o
    }
}
/// An invented wooden body: a spread of short modes.
fn body(fs: f32) -> Modes {
    let mut m = Modes::new(24);
    for k in 0..24 {
        m.set(
            k,
            220.0 * 1.145f32.powi(k as i32),
            0.12 / (1.0 + 0.12 * k as f32),
            if k % 2 == 0 { 0.05 } else { -0.04 },
            fs,
        );
    }
    m
}

pub const BOWED: usize = 0;
pub const PLUCKED: usize = 1;
pub const REED: usize = 2;
pub const FLUTE: usize = 3;
pub const BRASS: usize = 4;
pub const SOLID: usize = 5;
pub const DRUM: usize = 6;
pub const SHAKER: usize = 7;
/// One voice that can be any of the prototypes. `p` holds four controls from 0 to 1.
pub struct Voice {
    pub kind: usize,
    pub hz: f32,
    pub p: [f32; 4],
    pub gate: bool,
    pub hit: bool,
    fs: f32,
    s: [f32; 4],
    env: f32,
    f: f32,
    a: Line,
    b: Line,
    lp: f32,
    dc: f32,
    sticking: bool,
    left: u32,
    noise: Noise,
    body: Modes,
    modes: Modes,
    lip: f32,
    lipv: f32,
    pulse: f32,
    len: f32,
    cloud: f32,
    age: u32,
    made: [f32; 5],
}
impl Voice {
    pub fn new(kind: usize, fs: f32) -> Self {
        Self {
            kind,
            hz: 220.0,
            p: [0.5; 4],
            gate: false,
            hit: false,
            fs,
            s: [0.5; 4],
            env: 0.0,
            f: 220.0,
            a: Line::new(),
            b: Line::new(),
            lp: 0.0,
            dc: 0.0,
            sticking: true,
            left: 0,
            noise: Noise(88172645),
            body: body(fs),
            modes: Modes::new(32),
            lip: 0.0,
            lipv: 0.0,
            pulse: 0.0,
            len: 1.0,
            cloud: 0.0,
            age: 0,
            made: [-1.0; 5],
        }
    }
    pub fn tick(&mut self) -> f32 {
        for i in 0..4 {
            self.s[i] += 0.002 * (self.p[i] - self.s[i]);
        } // A struck body keeps its pitch until the next hit.
        if !matches!(self.kind, SOLID | DRUM) {
            self.f += 0.004 * (self.hz - self.f);
        }
        let hit = std::mem::take(&mut self.hit);
        if hit && matches!(self.kind, PLUCKED | SOLID | DRUM) {
            if self.f != self.hz && self.kind != PLUCKED {
                self.modes.y1 = [0.0; 32];
                self.modes.y2 = [0.0; 32];
            }
            self.f = self.hz;
            self.s = self.p;
        }
        let target = if self.gate { 1.0 } else { 0.0 };
        self.env += (target - self.env) * if self.gate { 0.0008 } else { 0.0005 };
        let y = match self.kind {
            BOWED => self.bowed(),
            PLUCKED => self.plucked(hit),
            REED => self.reed(),
            FLUTE => self.flute(),
            BRASS => self.brass(),
            SOLID => self.solid(hit),
            DRUM => self.drum(hit),
            _ => self.shaker(hit),
        };
        if y.is_finite() {
            y.clamp(-4.0, 4.0)
        } else {
            let (k, h, p, g, f) = (self.kind, self.hz, self.p, self.gate, self.fs);
            *self = Self::new(k, f);
            self.hz = h;
            self.p = p;
            self.gate = g;
            0.0
        }
    }
    /// Controls: speed (both ways from the middle), force, distance from the bridge, body.
    fn bowed(&mut self) -> f32 {
        let vb = (self.s[0] * 2.0 - 1.0) * 0.5 * self.env;
        let force = 0.03 * 100f32.powf(self.s[1]) * self.env;
        let beta = 0.03 + 0.2 * self.s[2];
        let total = self.fs / self.f - 0.67;
        let nut = -0.998 * self.a.read(total * (1.0 - beta) - 1.0);
        let b = self.b.read(total * beta - 1.0);
        self.lp += 0.6 * (b - self.lp);
        let bridge = -0.985 * self.lp;
        let vh = nut + bridge;
        let dh = vb - vh;
        let a = dh.abs();
        let k = force / 0.7;
        let c = a - k * 0.3;
        let h = 0.1 - c;
        let disc = h * h - 4.0 * (k * 0.05 - c * 0.1);
        let slip = if disc >= 0.0 { 0.5 * (-h + disc.sqrt()) } else { -1.0 };
        self.sticking = a <= k * 0.8 && (self.sticking || slip <= 0.0);
        let v = if self.sticking {
            vb
        } else {
            vb - dh.signum() * slip.max(0.0)
        };
        self.a.push(bridge + v - vh);
        self.b.push(nut + v - vh);
        let w = self.body.tick(b);
        1.1 * b * (1.0 - self.s[3]) + w * self.s[3] * 0.3
    }
    /// Controls: where it is plucked, pick softness, ring, body.
    fn plucked(&mut self, hit: bool) -> f32 {
        let n = self.fs / self.f;
        if hit {
            self.left = n as u32;
        }
        let mut e = 0.0;
        if self.left > 0 {
            self.left -= 1;
            e = self.noise.next();
        }
        self.pulse += (1.0 - 0.93 * self.s[1]) * (e - self.pulse);
        self.b.push(self.pulse);
        let e = self.pulse - self.b.read(n * (0.04 + 0.46 * self.s[0]));
        let y = self.a.read(n - 1.25);
        self.lp += 0.8 * (y - self.lp);
        let g = 0.001f32.powf(1.0 / (self.f * (0.15 + 7.0 * self.s[2] * self.s[2])));
        self.a.push(0.4 * e + g * self.lp);
        let w = self.body.tick(y);
        y * (1.0 - self.s[3]) * 0.7 + w * self.s[3] * 2.4
    }
    /// Controls: breath, reed opening, breath noise, tone-hole brightness.
    fn reed(&mut self) -> f32 {
        let mouth = 1.1 * self.s[0] * self.env * (1.0 + 0.25 * self.s[2] * self.noise.next());
        let zeta = 0.15 + 0.75 * self.s[1];
        let c = 0.25 + 0.6 * self.s[3];
        let x = self.a.read(self.fs / self.f * 0.5 - 1.0 - (1.0 - c) / c);
        self.lp += c * (x - self.lp);
        let pin = -0.97 * self.lp;
        let q = mouth - 2.0 * pin;
        let (s, a) = (q.signum(), q.abs());
        let drop = if s > 0.0 && a >= 1.0 {
            a
        } else {
            let mut y = a.sqrt();
            for _ in 0..4 {
                let f = y * y + zeta * y * (1.0 - s * y * y) - a;
                y = (y - f / (2.0 * y + zeta * (1.0 - 3.0 * s * y * y)).max(0.05)).max(0.0);
            }
            y * y
        };
        let p = mouth - s * drop;
        self.a.push(p - pin);
        self.high(p - pin * 0.6) * 0.8
    }
    /// A jet that crosses the mouth hole late and tips in or out of the pipe.
    /// Controls: breath, jet length, breath noise, brightness.
    fn flute(&mut self) -> f32 {
        let breath = self.s[0] * self.env;
        let c = 0.25 + 0.6 * self.s[3];
        let n = self.fs / self.f;
        let x = self.a.read(n - 1.0 - (1.0 - c) / c);
        self.lp += c * (x - self.lp);
        let back = 0.96 * self.lp;
        let ac = back - self.dc;
        self.dc += 0.002 * ac;
        self.b.push(ac);
        let jet = self.b.read(n * (0.15 + 0.7 * self.s[1]));
        let turb = self.noise.next() * self.s[2] * breath * 0.25;
        let drive = breath * ((2.6 * jet / (0.15 + breath) + turb * 2.0 + 0.1).tanh() - 0.1);
        self.a.push(0.72 * ac - 0.45 * drive);
        (ac + turb * 0.4) * 1.5
    }
    /// A lip that opens under pressure, on a tube that steepens loud waves.
    /// Controls: breath, lip tension, brassiness, mute.
    fn brass(&mut self) -> f32 {
        let mouth = 1.6 * self.s[0] * self.env * (1.0 + 0.01 * self.noise.next());
        let w = 2.0 * PI * self.f * (0.5 + 0.4 * self.s[1]) / self.fs;
        let n = self.fs / self.f;
        let x = self.a.read(n - 2.0 - 10.0 * self.s[2] * self.len);
        self.lp += 0.5 * (x - self.lp);
        let back = 0.9 * self.lp;
        let pin = back - self.dc;
        self.dc += 0.0005 * pin;
        self.len = x.clamp(-1.5, 1.5);
        let q = mouth - 2.0 * pin;
        let open = 0.8 * self.lip.max(0.0);
        let y = 0.5 * (-open + (open * open + 4.0 * q.abs()).sqrt());
        let p = mouth - q.signum() * y * y;
        self.lipv += w * w * (0.1 + 0.9 * (mouth - p) - self.lip) - w * 0.1 * self.lipv;
        self.lip = (self.lip + self.lipv).clamp(-2.0, 3.0);
        self.a.push(p - pin);
        let out = x - self.pulse;
        self.pulse += (0.04 + 0.5 * self.s[3]) * out;
        (x * (1.0 - self.s[3]) + out * self.s[3] * 1.5) * 0.6
    }
    fn high(&mut self, x: f32) -> f32 {
        let y = x - self.dc;
        self.dc += 0.002 * y;
        y
    }
    /// Struck solids. Controls: body (bar, kalimba, bell, bowl), mallet hardness, ring, strike strength.
    fn solid(&mut self, hit: bool) -> f32 {
        let kind = (self.s[0] * 3.999) as usize;
        let key = [kind as f32, self.f, self.s[2], 0.0, 0.0];
        if key != self.made {
            self.made = key;
            let ring = 0.15 + 2.0 * self.s[2];
            // Bar: ideal ratios, the second tuned to 4. Kalimba: a clamped reed. Bell: the named partials of a tuned church bell. Bowl: rim modes near k squared, each split in two.
            let (r, t): (&[f32], f32) = match kind {
                0 => (&[1.0, 4.0, 9.2, 16.1, 24.6], 0.6),
                1 => (&[1.0, 6.27, 17.55, 34.4], 0.9),
                2 => (&[0.5, 1.0, 1.2, 1.5, 2.0, 2.5, 2.67, 3.0, 4.0, 5.3, 6.7], 4.0),
                _ => (&[1.0, 1.004, 2.83, 2.837, 5.42, 5.435, 8.6, 8.62, 12.3, 12.33], 7.0),
            };
            for k in 0..32 {
                if let Some(r) = r.get(k) {
                    self.modes.set(
                        k,
                        self.f * r,
                        t * ring / r.max(0.5).powf(if kind == 3 { 0.7 } else { 0.9 }),
                        1.0 / (1.0 + 0.5 * k as f32),
                        self.fs,
                    );
                } else {
                    self.modes.set(k, 1e9, 1.0, 0.0, self.fs);
                }
            }
        }
        if hit {
            self.age = 0;
        }
        let len = self.fs * (0.0045 - 0.0042 * self.s[1]);
        let t = self.age as f32;
        self.age = self.age.saturating_add(1);
        let e = if hit || (t < len && self.age < 1000 && self.gate | (t < len)) && t < len {
            (PI * t / len).sin().max(0.0) * 1.6 / len.max(1.0)
        } else {
            0.0
        };
        self.modes.tick(e * (0.2 + self.s[3])) * 0.9
    }
    /// Controls: strike place, pitch drop after a hard hit, ring, snare.
    fn drum(&mut self, hit: bool) -> f32 {
        if hit {
            self.age = 0;
            self.cloud = 1.0;
            self.made[0] = -1.0;
        }
        self.age = self.age.saturating_add(1);
        self.cloud *= 1.0 - 9.0 / self.fs;
        const R: [f32; 12] = [
            1.0,
            1.593,
            2.136,
            2.295,
            2.653,
            2.917,
            3.155,
            3.5,
            3.598,
            3.647,
            4.059,
            4.132,
        ];
        if self.age % 32 == 1 {
            let up = 1.0 + 0.5 * self.s[1] * self.cloud;
            for k in 0..12 {
                let place = (1.0 + k as f32 * 2.2 * self.s[0]).recip()
                    * if k == 0 {
                        0.4 + self.s[0] * 0.2 + 0.5 * (1.0 - self.s[0])
                    } else {
                        0.25 + self.s[0]
                    };
                self.modes.set(
                    k,
                    self.f * 0.5 * R[k] * up,
                    (0.12 + 1.6 * self.s[2]) / R[k],
                    place,
                    self.fs,
                );
            }
            for k in 12..32 {
                self.modes.g[k] = 0.0;
            }
        }
        let len = self.fs * 0.0015;
        let t = self.age as f32;
        let e = if t < len { (PI * t / len).sin() * 0.02 } else { 0.0 };
        let y = self.modes.tick(e);
        let n = self.noise.next();
        self.lp += 0.5 * (n - self.lp);
        y * 0.8 + (n - self.lp) * self.s[3] * y.abs().min(1.0).sqrt() * 0.35 * self.cloud
    }
    /// Controls: how many beads, size, how long it settles, shell.
    fn shaker(&mut self, hit: bool) -> f32 {
        if self.made[1] != self.s[1] || self.made[0] != 7.0 {
            self.made = [7.0, self.s[1], 0.0, 0.0, 0.0];
            for k in 0..4 {
                self.modes.set(
                    k,
                    (1400.0 + 4500.0 * self.s[1]) * (1.0 + 0.43 * k as f32),
                    0.005,
                    0.5,
                    self.fs,
                );
            }
            for k in 4..32 {
                self.modes.g[k] = 0.0;
            }
        }
        if hit {
            self.cloud += 0.8;
        }
        self.cloud += 0.00015 * self.env * self.s[0];
        self.cloud *= 1.0 - (3.0 + 40.0 * (1.0 - self.s[2])) / self.fs;
        let chance = 0.002 + 0.06 * self.s[0];
        if self.noise.next() * 0.5 + 0.5 < chance {
            self.pulse += self.cloud;
        }
        self.pulse *= 0.95;
        let n = self.noise.next() * self.pulse;
        n * (1.0 - self.s[3]) * 0.4 + self.modes.tick(n) * self.s[3]
    }
}
// The browser side: one voice and one output block.
static mut VOICE: Option<Voice> = None;
static mut OUT: [f32; 128] = [0.0; 128];
fn voice() -> &'static mut Voice {
    let v = &raw mut VOICE; /* SAFETY: the page runs on one thread. */
    unsafe { (*v).get_or_insert_with(|| Voice::new(0, 48000.0)) }
}
#[unsafe(no_mangle)]
pub extern "C" fn pick(kind: u32, fs: f32) {
    let o = voice();
    let (h, p) = (o.hz, o.p);
    *o = Voice::new(kind as usize, fs);
    o.hz = h;
    o.p = p;
}
#[unsafe(no_mangle)]
pub extern "C" fn set(i: u32, v: f32) {
    if i < 4 {
        voice().p[i as usize] = v.clamp(0.0, 1.0);
    } else {
        voice().hz = v.clamp(30.0, 3000.0);
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn gate(on: u32) {
    let v = voice();
    v.gate = on > 0;
    if on > 0 {
        v.hit = true;
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn run() -> *const f32 {
    let o = &raw mut OUT;
    let v = voice();
    for i in 0..128 {
        /* SAFETY: as above. */
        unsafe {
            (*o)[i] = v.tick();
        }
    }
    o as *const f32
}
