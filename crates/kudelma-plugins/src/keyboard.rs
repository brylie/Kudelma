//! The keyboard and stereo acoustic space shared by WebAssembly, CLAP and VST3.
//! Every delay and all 88 voices have fixed storage before processing starts.
use crate::controls::*;
use crate::room::Hall;
use kudelma_lab::piano::{Kind, Piano};
use kudelma_lab::{Instrument, Play};

pub(crate) const N: usize = 1024;
pub(crate) const VOICES: usize = 88;
pub(crate) const FIRST: usize = 21;

/// One persistent set of strings per key. A lifted key can keep ringing.
struct Key {
    piano: Piano,
    index: usize,
    kind: Kind,
    hz: f32,
    bass: f32,
    left: f32,
    right: f32,
    velocity: f32,
    gate: bool,
    caught: bool,
    strike: bool,
    age: u32,
    quiet: u32,
    peak: f32,
    rate: f32,
    refresh: bool,
}
impl Key {
    /// Prepare a silent key at its position on the soundboard.
    fn new(index: usize, rate: f32) -> Self {
        let n = (index + FIRST) as f32;
        let pos = ((n - 61.) / 51.).clamp(-1., 1.);
        Self {
            piano: Piano::new(rate, Kind::Grand),
            index,
            kind: Kind::Grand,
            hz: (440.0f64 * 2f64.powf((n as f64 - 69.) / 12.)) as f32,
            bass: ((65. - n) / 27.).clamp(0., 1.),
            left: (1. - pos * 0.56).sqrt(),
            right: (1. + pos * 0.56).sqrt(),
            velocity: 0.,
            gate: false,
            caught: false,
            strike: false,
            age: 0,
            quiet: 0,
            peak: 0.,
            rate,
            refresh: false,
        }
    }
    /// Arm the key for its next sample.
    fn hit(&mut self, velocity: f32) {
        if self.refresh {
            self.piano = Piano::new(self.rate, self.kind);
            self.refresh = false;
        }
        self.velocity = velocity;
        self.gate = true;
        self.strike = true;
        self.age = 1;
        self.quiet = 0;
        self.peak = 0.;
    }
    /// Play one sample and retire the key once its tail is below audibility.
    #[inline]
    fn sample(&mut self, settings: &[f32; STRINGS], bend: f32) -> f32 {
        let x = self.piano.tick(&Play {
            voice: self.index,
            hz: self.hz * bend,
            velocity: self.velocity,
            gate: self.gate || self.caught,
            strike: std::mem::take(&mut self.strike),
            controls: settings,
        });
        self.age += 1;
        self.peak = self.peak.max(x.abs());
        if self.age & 1023 == 0 {
            self.quiet = if self.peak < 0.000002 { self.quiet + 1 } else { 0 };
            self.peak = 0.;
            if self.quiet >= 6 {
                self.age = 0;
            }
        }
        x
    }
}

/// A soft safety knee that leaves all ordinary playing unchanged.
#[inline]
fn limit(x: f32) -> f32 {
    let t = (x.abs() - 0.72).max(0.);
    if t > 0.0 {
        (0.72 + 0.24 * t / (0.24 + t)).copysign(x)
    } else {
        x
    }
}
/// One instance of the instrument, owned by a single audio thread.
pub(crate) struct Keyboard {
    keys: Vec<Key>,
    settings: [f32; STRINGS],
    target: [f32; STRINGS],
    room: Hall,
    ambience: f32,
    hall: f32,
    weight: f32,
    bass: f32,
    bend: f32,
    sostenuto: bool,
    glide: f32,
    master: f32,
    volume: f32,
    // The host can mute the master or room while strings and echoes
    // are still moving. Accumulate over all spans of one host callback.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) motion: bool,
    audio: [[f32; N]; 2],
}
impl Keyboard {
    /// Allocate all voices and delays on the control thread.
    pub(crate) fn new(rate: f32) -> Self {
        let controls = std::array::from_fn(|i| Kind::Grand.controls()[i].default);
        Self {
            keys: (0..VOICES).map(|i| Key::new(i, rate)).collect(),
            settings: controls,
            target: controls,
            room: Hall::new(rate),
            ambience: 0.32,
            hall: 0.32,
            weight: 0.,
            bass: 0.,
            bend: 1.,
            sostenuto: false,
            glide: 1. - (-120. / rate).exp(),
            master: 0.68,
            volume: 0.68,
            #[cfg(not(target_arch = "wasm32"))]
            motion: false,
            audio: [[0.; N]; 2],
        }
    }
    /// Set one control. Continuous gains move gradually.
    pub(crate) fn update(&mut self, param: usize, value: f32) {
        if !value.is_finite() {
            return;
        }
        match param {
            LID | SUSTAIN | HARDNESS | SOFT | RESONANCE | ACTION => self.target[param] = value.clamp(0., 100.),
            SEED => self.target[SEED] = value.round().clamp(1., 65535.),
            ROOM => self.hall = value.clamp(0., 1.),
            VOLUME => self.volume = value.clamp(0., 1.6),
            BEND => self.bend = 2f32.powf(value.clamp(-2., 2.) / 12.),
            BASS => self.bass = value.clamp(0., 0.4),
            MODEL => {
                let kind = if value == 1. { Kind::Upright } else { Kind::Grand };
                if self.keys[0].kind != kind {
                    self.clear();
                    for k in &mut self.keys {
                        k.kind = kind;
                    }
                }
            }
            SOSTENUTO => {
                // Capture the keys once on the downstroke, without
                // opening the dampers of notes played afterwards.
                let down = value >= 0.5;
                if self.sostenuto != down {
                    self.sostenuto = down;
                    for key in &mut self.keys {
                        key.caught = down && key.gate;
                    }
                }
            }
            _ => {}
        }
    }
    /// Start or release a key. An out-of-range note is silent.
    pub(crate) fn play(&mut self, note: usize, v: f32) {
        if let Some(key) = self.keys.get_mut(note.wrapping_sub(FIRST)) {
            if v > 0. {
                key.hit(v.min(1.));
            } else {
                key.gate = false;
            }
        }
    }
    /// Clear voices, delays and the pitch wheel without changing allocations.
    pub(crate) fn clear(&mut self) {
        for key in &mut self.keys {
            key.age = 0;
            key.refresh = true;
            key.gate = false;
            key.strike = false;
            key.caught = false;
        }
        self.room.clear();
        self.target[SUSTAIN] = 0.;
        self.bend = 1.;
        self.sostenuto = false;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.motion = false;
        }
        self.snap();
    }
    /// Reinitialise all smoothing filters before the first block after a reset.
    pub(crate) fn snap(&mut self) {
        self.settings = self.target;
        self.ambience = self.hall;
        self.weight = self.bass;
        self.master = self.volume;
    }

    /// The current owner keeps its string tails after a note off.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn sounding(&self, index: usize) -> bool {
        self.keys[index].age != 0
    }

    /// Stop the requested string without erasing reverberation from other keys.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn choke(&mut self, index: usize) {
        let key = &mut self.keys[index];
        key.age = 0;
        key.refresh = true;
        key.gate = false;
        key.strike = false;
        key.caught = false;
    }

    /// Render up to N frames per channel. The right buffer follows the left.
    pub(crate) fn run(&mut self, count: usize) -> &[f32] {
        // Keep one key's resonators in cache across a short run of samples.
        // Each mix still sums keys in pitch order, even in a one-frame block.
        const TILE: usize = 64;
        let n = count.min(N);
        for start in (0..n).step_by(TILE) {
            let end = n.min(start + TILE);
            let mut curve = [([0.; STRINGS], 0.); TILE];
            let curve = &mut curve[..end - start];
            for value in curve.iter_mut() {
                for idx in [LID, SUSTAIN, RESONANCE, ACTION] {
                    glide(&mut self.settings[idx], self.target[idx], self.glide);
                }
                for idx in [HARDNESS, SOFT, SEED] {
                    self.settings[idx] = self.target[idx];
                }
                glide(&mut self.weight, self.bass, self.glide);
                *value = (self.settings, self.weight);
            }
            let [left, right] = &mut self.audio;
            let (left, right) = (&mut left[start..end], &mut right[start..end]);
            left.fill(0.);
            right.fill(0.);
            for key in &mut self.keys {
                if key.age == 0 {
                    continue;
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.motion = true;
                }
                for ((l, r), (settings, weight)) in left.iter_mut().zip(right.iter_mut()).zip(curve.iter()) {
                    let mono = key.sample(settings, self.bend) * (1. + key.bass * weight);
                    *l += mono * key.left;
                    *r += mono * key.right;
                    if key.age == 0 {
                        break;
                    }
                }
            }
        }
        for i in 0..n {
            let (l, r) = (self.audio[0][i], self.audio[1][i]);
            let (a, b, side) = self.room.room(l, r);
            #[cfg(not(target_arch = "wasm32"))]
            {
                self.motion |= a != 0. || b != 0. || side != 0.;
            }
            glide(&mut self.ambience, self.hall, self.glide);
            glide(&mut self.master, self.volume, self.glide);
            self.audio[0][i] = limit(self.master * (l + side + a * self.ambience));
            self.audio[1][i] = limit(self.master * (r - side + b * self.ambience));
        }
        self.audio.as_flattened()
    }
}

/// Exponential smoothing with an exact final value, including silence.
#[inline]
fn glide(now: &mut f32, target: f32, rate: f32) {
    let move_by = (target - *now) * rate;
    if move_by.abs() <= 1e-10 || *now + move_by == *now {
        *now = target;
    } else {
        *now += move_by;
    }
}
