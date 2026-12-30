//! Filters (FR-LIB-03).

use crate::cached::Cached;
use crate::hz_run::{HzRun, RUN};
use crate::mix::stereo_port;
use key_track::{CutoffIn, KEY_TRACK, KEY_TRACK_AMOUNT, KeyTrack, PITCH_IN};
use kudelma_core::signal::pitch;
use kudelma_core::{
    Channels, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec, FaceDraw, FaceKind, FaceSpec, Module,
    ModuleConfig, ModuleDescriptor, ModuleRole, Panel, ParamOptions, ParamSpec, PortDefault, PortIo, PortSpec,
    ProcessContext, ResponseAxis, ResponseRing, ResponseShape, SignalType, Widget, param_index,
};
use kudelma_core::{FillsRole, roles};
use kudelma_dsp::filter::{crossover, ladder, one_pole, prewarp, svf};
use kudelma_rt::Smoothed;

pub mod all_pass_stage;
pub mod bank;
pub mod biquad;
pub mod comb;
pub mod formant;
pub mod hilbert;
pub mod key_track;
pub mod low_pass_gate;
pub mod slope;
#[cfg(test)]
pub(crate) mod test_support;

/// The most a long-ringing filter takes in: +60 dB, far above any real signal.
/// The Quarter-Cycle Pair's lowest poles, the Filter Bank's resonant bands, and the
/// Diffuser's loop ring for seconds, so a peak held only at `kudelma_dsp::MOST_INPUT` (300 dB) would still
/// be huge long after the input returns to normal. Below this the filters are
/// exactly linear.
const RINGING_INPUT_LIMIT: f32 = 1_000.0;

/// [`kudelma_dsp::guard`], then held at [`RINGING_INPUT_LIMIT`].
#[inline]
pub(crate) fn guard_ringing(x: f32) -> f32 {
    kudelma_dsp::guard(x).clamp(-RINGING_INPUT_LIMIT, RINGING_INPUT_LIMIT)
}

/// A tuned frequency in Hz for a pitch, clamped to 5 Hz and to 0.45 of the
/// sample rate; a NaN pitch reads 1 kHz for that frame, so it never reaches
/// a filter's state (filters.md, rule 2).
#[inline]
pub(crate) fn tuned_hz(pitch_value: f32, sample_rate: f32) -> f32 {
    let hz = pitch::to_hz(pitch_value);
    if hz.is_nan() { 1_000.0 } else { hz }.clamp(5.0, sample_rate * 0.45)
}

/// The cutoff a filter used on its last sample, voice 1, after its cutoff
/// input and every assignment: what a response curve's band reads
/// (module-faces.md, The band). It is the same at any block size, because it
/// is one sample's value.
const fn cutoff_display(max: f32) -> DisplaySpec {
    DisplaySpec {
        name: "cutoff",
        label: "Cutoff",
        description: "The cutoff the filter uses now, after its cutoff input and assignments.",
        kind: DisplayKind::Level,
        range: DisplayRange {
            min: 0.0,
            max,
            unit: "Hz",
            format: DisplayFormat::Number { decimals: 0 },
        },
        text: None,
    }
}

/// A filter face's dB axis, bottom and top: room for a resonant peak above
/// 0 dB and four octaves of a 12 dB slope below (module-faces.md; navigator,
/// 2026-12-02, Q5).
const FILTER_RANGE_DB: [f32; 2] = [-48.0, 24.0];

/// `core.filter.multimode`: state variable filter with low-pass, band-pass,
/// high-pass, and notch outputs.
pub static SVF: ModuleDescriptor = ModuleDescriptor {
    id: "core.filter.multimode",
    version: 2,
    name: "Multimode Filter",
    category: "Filter",
    family: kudelma_core::Family::FiltersAndEffects,
    description: "A resonant state-variable filter (SVF) with low-pass, band-pass, high-pass, and notch outputs, all four running at once. The cutoff input adds pitch: each +0.1 raises the cutoff one octave.",
    inputs: &[
        PortSpec {
            name: "in",
            label: "In",
            signal: SignalType::Audio,
            description: "The audio to filter.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "cutoff",
            label: "Cutoff",
            signal: SignalType::Pitch,
            description: "Moves the cutoff as pitch: each +0.1 raises it one octave.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::Downmix,
        },
        PITCH_IN,
    ],
    outputs: &[
        PortSpec {
            name: "low_pass",
            label: "Low-pass",
            signal: SignalType::Audio,
            description: "Keeps the frequencies below the cutoff.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "band_pass",
            label: "Band-pass",
            signal: SignalType::Audio,
            description: "Keeps the frequencies near the cutoff.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "high_pass",
            label: "High-pass",
            signal: SignalType::Audio,
            description: "Keeps the frequencies above the cutoff.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "notch",
            label: "Notch",
            signal: SignalType::Audio,
            description: "Cuts a narrow band around the cutoff and passes the rest.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
    ],
    params: &[
        ParamSpec {
            name: "cutoff",
            label: "Cutoff",
            description: "The frequency where the filter starts to cut.",
            min: 20.0,
            max: 20_000.0,
            default: 1_000.0,
            unit: "Hz",
            options: ParamOptions::DEFAULT,
        }
        .logarithmic()
        .smooth(0.01),
        ParamSpec {
            name: "resonance",
            label: "Resonance",
            description: "Boosts the frequencies near the cutoff. High values ring.",
            min: 0.0,
            max: 1.0,
            default: 0.2,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .smooth(0.01),
        KEY_TRACK,
        KEY_TRACK_AMOUNT,
    ],
    role: ModuleRole::Dsp(|config| Box::new(Svf::new(config))),
    panel: Panel::new(
        11,
        11,
        &[
            Widget::face(0, 0, 11, 8, &SVF_FACE),
            Widget::knob(0, 8, "cutoff"),
            Widget::knob(4, 8, "resonance"),
            Widget::toggle(8, 8, "key_track"),
        ],
    ),
    displays: &[cutoff_display(24_000.0)],
    data: &[],
    roles: &[FillsRole {
        outputs: &[("out", "low_pass")],
        ..FillsRole::of(&roles::FILTER)
    }],
};

/// Multimode Filter's face: the response of each output, with one handle for the cutoff
/// and the resonance (module-faces.md, The response curve's handle).
static SVF_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::ResponseCurve,
    handles: &[],
    shows: &["cutoff", "resonance"],
    reads: &["cutoff"],
    mode: None,
    draws: FaceDraw::ResponseCurve {
        responses: &["low_pass", "band_pass", "high_pass", "notch"],
        shapes: &[
            ResponseShape::LowPass,
            ResponseShape::BandPass,
            ResponseShape::HighPass,
            ResponseShape::Notch,
        ],
        magnitude: svf_magnitude,
        axis: ResponseAxis::Level(FILTER_RANGE_DB),
        every_response: false,
        peaks: None,
        turns: None,
        whole: None,
        follows_scale: false,
        motion: None,
        ring: None,
        line: None,
    },
};

/// Multimode Filter's damping for a resonance: 0 to 1 maps to `k = 2 · 100^-r`, from 2
/// to 0.02, a Q from 0.5 to 50 (ADR-0076, A-19). Each equal step of the knob
/// multiplies the Q by the same amount, so the resonance grows evenly to the
/// ear instead of all at the top. At the default 0.2 the Q is about 1.26: the
/// low-pass is 1.98 dB up at the cutoff and 2.73 dB up at its peak.
pub(crate) fn svf_damping(resonance: f32) -> f32 {
    2.0 * (-resonance * core::f32::consts::LN_10 * 2.0).exp()
}

/// The cutoff in Hz that the Multimode Filter plays at a cutoff of `pitch`,
/// and its integrator gain there.
fn svf_warp(hz: f32, sample_rate: f32) -> (f32, f32) {
    let hz = safe_cutoff(hz, 5.0, sample_rate * 0.49);
    (hz, prewarp(hz, sample_rate))
}

/// A cutoff in Hz held from `low` to `high`. `clamp` passes NaN through, and
/// it would reach a filter's state and stay there (#127), so a NaN plays at
/// 1 kHz instead. Infinity is clamped as usual.
#[inline]
fn safe_cutoff(hz: f32, low: f32, high: f32) -> f32 {
    if hz.is_nan() { 1_000.0 } else { hz }.clamp(low, high)
}

/// The magnitude of Multimode Filter's response `response`, in output order, for the
/// face: the cutoff and resonance knobs' values, as the module uses them.
fn svf_magnitude(params: &[f32], response: usize, at_hz: f32, sample_rate: f32) -> f32 {
    const RESPONSES: [svf::Response; 4] = [
        svf::Response::Low,
        svf::Response::Band,
        svf::Response::High,
        svf::Response::Notch,
    ];
    let (Some(&cutoff), Some(&resonance), Some(&response)) = (
        params.get(Svf::CUTOFF),
        params.get(Svf::RESONANCE),
        RESPONSES.get(response),
    ) else {
        return f32::NAN;
    };
    // As the module does: a NaN cutoff is 1 kHz, and the rest is clamped.
    let cutoff = if cutoff.is_nan() { 1_000.0 } else { cutoff }.clamp(5.0, sample_rate * 0.49);
    let resonance = if resonance.is_nan() { 0.0 } else { resonance };
    svf::magnitude_db(
        response,
        cutoff,
        svf_damping(resonance.clamp(0.0, 1.0)),
        at_hz,
        sample_rate,
    )
}

#[derive(Clone)]
struct Svf {
    sample_rate: f32,
    cutoff: Smoothed,
    resonance: Smoothed,
    filter: svf::Svf,
    /// The cutoff the last sample used, in Hz: the `cutoff` display value.
    used_cutoff: f32,
    /// The cutoff pitch in Hz.
    hz: HzRun,
    /// The cutoff the filter plays and the integrator gain, at the last Hz.
    warped: Cached<f32, (f32, f32)>,
    /// The damping at the last resonance.
    damping: Cached<f32, f32>,
    key_track: KeyTrack,
}

impl Svf {
    const CUTOFF: usize = param_index!(SVF, "cutoff");
    const KEY_TRACK: usize = param_index!(SVF, "key_track");
    const KEY_TRACK_AMOUNT: usize = param_index!(SVF, "key_track_amount");
    const RESONANCE: usize = param_index!(SVF, "resonance");
    fn new(config: &ModuleConfig) -> Self {
        let sample_rate = config.sample_rate;
        Self {
            sample_rate: config.sample_rate,
            // Smooth cutoff in the pitch domain, so sweeps sound even.
            // The time matches `ParamSpec::smooth_seconds`, which the engine
            // uses once an assignment is modulating this knob.
            cutoff: Smoothed::new(
                pitch::from_hz(1_000.0),
                config.sample_rate,
                SVF.params[Self::CUTOFF].options.smooth_seconds,
            ),
            resonance: Smoothed::new(
                0.2,
                config.sample_rate,
                SVF.params[Self::RESONANCE].options.smooth_seconds,
            ),
            filter: svf::Svf::new(),
            used_cutoff: SVF.params[Self::CUTOFF].default,
            hz: HzRun::new(0.0),
            warped: Cached::new(1_000.0, |hz| svf_warp(hz, sample_rate)),
            damping: Cached::new(0.2, svf_damping),
            key_track: KeyTrack::new(config.sample_rate),
        }
    }
}

impl Module for Svf {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let (cutoff, on, amount) = (
            io.param(Self::CUTOFF),
            io.param(Self::KEY_TRACK),
            io.param(Self::KEY_TRACK_AMOUNT),
        );
        let resonance_param = io.param(Self::RESONANCE);
        let ([input, add, note], [lp, bp, hp, notch]) = io.split::<3, 4>();
        let cutoff = CutoffIn {
            cutoff,
            on,
            amount,
            add,
            note,
        };
        let sample_rate = self.sample_rate;
        let mut hz = [0.0; RUN];
        for i in 0..input.len() {
            if i % RUN == 0 {
                let frames = (input.len() - i).min(RUN);
                hz = self
                    .hz
                    .of(&cutoff.run(i, frames, &mut self.cutoff, &mut self.key_track), frames);
            }
            let (cutoff_hz, gain) = self.warped.get(hz[i % RUN], |hz| svf_warp(hz, sample_rate));
            let resonance = resonance_param.at_or(i, self.resonance.tick());
            let coefficients = svf::Coefficients::from_gain(gain, self.damping.get(resonance, svf_damping));
            self.used_cutoff = cutoff_hz;

            let x = input[i];
            let x = kudelma_dsp::guard(x);
            let outputs = self.filter.tick(x, coefficients);
            lp[i] = outputs.low;
            bp[i] = outputs.band;
            hp[i] = outputs.high;
            notch[i] = outputs.notch;
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::CUTOFF => self.cutoff.set_target(pitch::from_hz(value)),
            Self::KEY_TRACK => self.key_track.set_on(value),
            Self::KEY_TRACK_AMOUNT => self.key_track.set_amount(value),
            Self::RESONANCE => self.resonance.set_target(value),
            _ => {}
        }
    }

    /// The cutoff the last sample used (module-faces.md, The band).
    fn displays(&self, values: &mut [f32]) {
        values[0] = self.used_cutoff;
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        match index {
            // The cutoff glides in pitch. The engine glides in the knob's
            // position, which is also logarithmic, so the paths match.
            Self::CUTOFF => self.cutoff.gliding().map(pitch::to_hz),
            Self::KEY_TRACK_AMOUNT => self.key_track.gliding_amount(),
            Self::RESONANCE => self.resonance.gliding(),
            _ => None,
        }
    }

    /// Clears the filter memory and snaps the smoothing to its targets
    /// (live patching spec, rule 7).
    fn reset(&mut self) {
        self.filter.reset();
        self.key_track.reset();
        let (cutoff, resonance) = (self.cutoff.target(), self.resonance.target());
        self.cutoff.reset(cutoff);
        self.resonance.reset(resonance);
        self.used_cutoff = pitch::to_hz(cutoff);
    }
}

/// `core.filter.gentle`: a first-order filter with low-pass and high-pass
/// outputs, for smoothing and gentle tone control (MT-FILTER-03).
pub static ONEPOLE: ModuleDescriptor = ModuleDescriptor {
    id: "core.filter.gentle",
    version: 1,
    name: "Gentle Filter",
    category: "Filter",
    family: kudelma_core::Family::FiltersAndEffects,
    description: "A one-pole filter, with a gentle slope of 6 dB per octave and low-pass and high-pass outputs; low cutoffs smooth control signals. The cutoff input adds pitch: each +0.1 raises the cutoff one octave.",
    inputs: &[
        PortSpec {
            name: "in",
            label: "In",
            signal: SignalType::Audio,
            description: "The signal to filter.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "cutoff",
            label: "Cutoff",
            signal: SignalType::Pitch,
            description: "Moves the cutoff as pitch: each +0.1 raises it one octave.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::Downmix,
        },
        PITCH_IN,
    ],
    outputs: &[
        PortSpec {
            name: "low_pass",
            label: "Low-pass",
            signal: SignalType::Audio,
            description: "Keeps the frequencies below the cutoff.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "high_pass",
            label: "High-pass",
            signal: SignalType::Audio,
            description: "Keeps the frequencies above the cutoff.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
    ],
    params: &[
        ParamSpec {
            name: "cutoff",
            label: "Cutoff",
            description: "The frequency where the output is 3 dB down.",
            min: 1.0,
            max: 20_000.0,
            default: 1_000.0,
            unit: "Hz",
            options: ParamOptions::DEFAULT,
        }
        .logarithmic()
        .smooth(0.01),
        KEY_TRACK,
        KEY_TRACK_AMOUNT,
    ],
    role: ModuleRole::Dsp(|config| Box::new(OnePole::new(config))),
    panel: Panel::new(
        11,
        9,
        &[
            Widget::face(0, 0, 11, 6, &ONEPOLE_FACE),
            Widget::knob(2, 6, "cutoff"),
            Widget::toggle(6, 6, "key_track"),
        ],
    ),
    displays: &[cutoff_display(24_000.0)],
    data: &[],
    roles: &[FillsRole {
        outputs: &[("out", "low_pass")],
        ..FillsRole::of(&roles::FILTER)
    }],
};

/// Gentle Filter's face: its two responses, with one handle for the cutoff.
static ONEPOLE_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::ResponseCurve,
    handles: &[],
    shows: &["cutoff"],
    reads: &["cutoff"],
    mode: None,
    draws: FaceDraw::ResponseCurve {
        responses: &["low_pass", "high_pass"],
        shapes: &[ResponseShape::LowPass, ResponseShape::HighPass],
        magnitude: onepole_magnitude,
        axis: ResponseAxis::Level(FILTER_RANGE_DB),
        every_response: false,
        peaks: None,
        turns: None,
        whole: None,
        follows_scale: false,
        motion: None,
        ring: None,
        line: None,
    },
};

/// The magnitude of Gentle Filter's response `response`, in output order.
fn onepole_magnitude(params: &[f32], response: usize, at_hz: f32, sample_rate: f32) -> f32 {
    const RESPONSES: [one_pole::Response; 2] = [one_pole::Response::Low, one_pole::Response::High];
    let (Some(&cutoff), Some(&response)) = (params.get(OnePole::CUTOFF), RESPONSES.get(response)) else {
        return f32::NAN;
    };
    let cutoff = if cutoff.is_nan() { 1_000.0 } else { cutoff };
    one_pole::magnitude_db(response, cutoff.clamp(0.5, sample_rate * 0.49), at_hz, sample_rate)
}

/// The cutoff in Hz that the Gentle Filter plays at a cutoff of `pitch`, and
/// its settings there.
fn one_pole_at(hz: f32, sample_rate: f32) -> (f32, one_pole::Coefficients) {
    let hz = safe_cutoff(hz, 0.5, sample_rate * 0.49);
    (hz, one_pole::Coefficients::new(hz, sample_rate))
}

/// State for `core.filter.gentle`: the smoothed cutoff and the filter.
#[derive(Clone)]
struct OnePole {
    sample_rate: f32,
    /// The cutoff in pitch units, smoothed over 10 ms.
    cutoff: Smoothed,
    filter: one_pole::OnePole,
    /// The cutoff the last sample used, in Hz: the `cutoff` display value.
    used_cutoff: f32,
    /// The cutoff pitch in Hz.
    hz: HzRun,
    /// The cutoff the filter plays and its settings, at the last Hz.
    settings: Cached<f32, (f32, one_pole::Coefficients)>,
    key_track: KeyTrack,
}

impl OnePole {
    const CUTOFF: usize = param_index!(ONEPOLE, "cutoff");
    const KEY_TRACK: usize = param_index!(ONEPOLE, "key_track");
    const KEY_TRACK_AMOUNT: usize = param_index!(ONEPOLE, "key_track_amount");
    /// A one-pole at 1 kHz with a cleared state.
    fn new(config: &ModuleConfig) -> Self {
        let sample_rate = config.sample_rate;
        Self {
            sample_rate: config.sample_rate,
            // Smoothed in the pitch domain, like the Multimode Filter.
            cutoff: Smoothed::new(
                pitch::from_hz(1_000.0),
                config.sample_rate,
                ONEPOLE.params[Self::CUTOFF].options.smooth_seconds,
            ),
            filter: one_pole::OnePole::new(),
            used_cutoff: ONEPOLE.params[Self::CUTOFF].default,
            hz: HzRun::new(0.0),
            settings: Cached::new(1_000.0, |hz| one_pole_at(hz, sample_rate)),
            key_track: KeyTrack::new(config.sample_rate),
        }
    }
}

impl Module for OnePole {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let (cutoff, on, amount) = (
            io.param(Self::CUTOFF),
            io.param(Self::KEY_TRACK),
            io.param(Self::KEY_TRACK_AMOUNT),
        );
        let ([input, add, note], [lp, hp]) = io.split::<3, 2>();
        let cutoff = CutoffIn {
            cutoff,
            on,
            amount,
            add,
            note,
        };
        let sample_rate = self.sample_rate;
        let mut hz = [0.0; RUN];
        for i in 0..input.len() {
            if i % RUN == 0 {
                let frames = (input.len() - i).min(RUN);
                hz = self
                    .hz
                    .of(&cutoff.run(i, frames, &mut self.cutoff, &mut self.key_track), frames);
            }
            let (cutoff_hz, coefficients) = self.settings.get(hz[i % RUN], |hz| one_pole_at(hz, sample_rate));
            self.used_cutoff = cutoff_hz;
            let x = input[i];
            let x = kudelma_dsp::guard(x);
            let outputs = self.filter.tick(x, coefficients);
            lp[i] = outputs.low;
            hp[i] = outputs.high;
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::CUTOFF => self.cutoff.set_target(pitch::from_hz(value)),
            Self::KEY_TRACK => self.key_track.set_on(value),
            Self::KEY_TRACK_AMOUNT => self.key_track.set_amount(value),
            _ => {}
        }
    }

    /// The cutoff the last sample used (module-faces.md, The band).
    fn displays(&self, values: &mut [f32]) {
        values[0] = self.used_cutoff;
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        match index {
            Self::CUTOFF => self.cutoff.gliding().map(pitch::to_hz),
            Self::KEY_TRACK_AMOUNT => self.key_track.gliding_amount(),
            _ => None,
        }
    }

    /// Clears the integrator and snaps the cutoff to its target (live
    /// patching spec, rule 7).
    fn reset(&mut self) {
        self.filter.reset();
        self.key_track.reset();
        let cutoff = self.cutoff.target();
        self.cutoff.reset(cutoff);
        self.used_cutoff = pitch::to_hz(cutoff);
    }
}

/// `core.filter.ladder`: a resonant low-pass made of two, three, or four
/// one-pole stages in a loop, with saturation in the feedback (MT-FILTER-02).
///
/// The algorithm and its sources are in [`ladder`].
///
/// Spec: `docs/design/p1-modules.md`, Ladder low-pass. Explainer:
/// `docs/learn/ladder-filter.md`.
pub static LADDER: ModuleDescriptor = ModuleDescriptor {
    id: "core.filter.ladder",
    version: 1,
    name: "Ladder",
    category: "Filter",
    family: kudelma_core::Family::FiltersAndEffects,
    description: "A resonant low-pass with a 12, 18, or 24 dB slope; high resonance thins the bass and, at 18 and 24 dB, goes on singing after a sound. The cutoff input adds pitch: each +0.1 raises the cutoff one octave.",
    inputs: &[
        PortSpec {
            name: "in",
            label: "In",
            signal: SignalType::Audio,
            description: "The audio to filter.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "cutoff",
            label: "Cutoff",
            signal: SignalType::Pitch,
            description: "Moves the cutoff as pitch: each +0.1 raises it one octave.",
            default: PortDefault::Value(0.0),
            range: kudelma_core::PortRange::Signal,
            channels: Channels::Downmix,
        },
        PITCH_IN,
    ],
    outputs: &[PortSpec {
        name: "out",
        label: "Out",
        signal: SignalType::Audio,
        description: "Keeps the frequencies below the cutoff.",
        default: PortDefault::Value(0.0),
        range: kudelma_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    params: &[
        ParamSpec {
            name: "cutoff",
            label: "Cutoff",
            description: "The frequency where the filter starts to cut.",
            min: 20.0,
            max: 20_000.0,
            default: 1_000.0,
            unit: "Hz",
            options: ParamOptions::DEFAULT,
        }
        .logarithmic()
        .smooth(0.01),
        ParamSpec {
            name: "resonance",
            label: "Resonance",
            description: "Feeds the output back to boost the cutoff. At 1, the 18 and 24 dB slopes oscillate on their own.",
            min: 0.0,
            max: 1.0,
            default: 0.2,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .smooth(0.005),
        ParamSpec {
            name: "drive",
            label: "Drive",
            description: "Raises the input level, up to 8 times (+18 dB), so the feedback saturates sooner.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .smooth(0.005),
        ParamSpec {
            name: "slope",
            label: "Slope",
            description: "How steeply the filter cuts above the cutoff: two, three, or four stages in the loop.",
            min: 0.0,
            max: 2.0,
            default: 2.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["12 dB", "18 dB", "24 dB"]),
        KEY_TRACK,
        KEY_TRACK_AMOUNT,
    ],
    role: ModuleRole::Dsp(|config| Box::new(Ladder::new(config))),
    panel: Panel::new(11, 13, &[
            Widget::face(0, 0, 11, 7, &LADDER_FACE),
            Widget::select(0, 7, "slope").wide(5),
            Widget::knob(7, 7, "drive"),

            // One unit apart, so "Resonance" fits between its neighbours.
            Widget::knob(0, 10, "cutoff"),
            Widget::knob(4, 10, "resonance"),
            Widget::toggle(8, 10, "key_track"),
        ]),
    displays: &[
        cutoff_display(24_000.0),
        DisplaySpec {
            name: "ringing",
            label: "Ringing",
            description: "1 while the filter rings by itself, loud enough to hear.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
    ],
    data: &[],
    roles: &[FillsRole::of(&roles::FILTER)],
};

/// Ladder's face: its small-signal response at the knobs' slope, with one
/// handle for the cutoff and the resonance.
static LADDER_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::ResponseCurve,
    handles: &[],
    shows: &["cutoff", "resonance"],
    reads: &["cutoff", "ringing"],
    mode: Some("slope"),
    draws: FaceDraw::ResponseCurve {
        responses: &["out"],
        shapes: &[],
        magnitude: ladder_magnitude,
        axis: ResponseAxis::Level(FILTER_RANGE_DB),
        every_response: false,
        peaks: None,
        turns: None,
        whole: None,
        follows_scale: false,
        motion: None,
        ring: Some(ResponseRing {
            param: "resonance",
            from: |params| {
                let slope = slope_from(*params.get(Ladder::SLOPE)?);
                Some(slope.rings_from()? / slope.feedback_limit())
            },
            now: "ringing",
            also: "drive",
        }),
        line: None,
    },
};

/// The ladder's response to a quiet input, for the face: the cutoff,
/// resonance, drive, and slope knobs' values as the module uses them. The
/// saturation depends on the input's level, so a loud input bends it
/// (docs/learn/ladder-filter.md).
fn ladder_magnitude(params: &[f32], response: usize, at_hz: f32, sample_rate: f32) -> f32 {
    if response != 0 || params.len() != LADDER.params.len() {
        return f32::NAN;
    }
    let slope = slope_from(params[Ladder::SLOPE]);
    let cutoff = params[Ladder::CUTOFF];
    let settings = ladder::Settings {
        cutoff_hz: if cutoff.is_nan() { 1_000.0 } else { cutoff }.clamp(5.0, sample_rate * 0.45),
        feedback: params[Ladder::RESONANCE].clamp(0.0, 1.0) * slope.feedback_limit(),
        input_gain: ladder_gain(params[Ladder::DRIVE].clamp(0.0, 1.0)),
        sample_rate,
    };
    ladder::magnitude_db(slope, settings, at_hz)
}

/// The slope a knob or a modulated value selects. Rounds to the nearest of 0,
/// 1, and 2, and NaN gives 0.
fn slope_from(value: f32) -> ladder::Slope {
    match value.round().clamp(0.0, 2.0) as usize {
        0 => ladder::Slope::Db12,
        1 => ladder::Slope::Db18,
        _ => ladder::Slope::Db24,
    }
}

/// The input gain at drive 1: 8 times, +18 dB.
const LADDER_MAX_DRIVE: f32 = 8.0;

/// The input gain of a Drive from 0 to 1: 1 to 8, even in dB.
fn ladder_gain(drive: f32) -> f32 {
    LADDER_MAX_DRIVE.powf(drive)
}

/// The cutoff in Hz that the Ladder Filter plays when `hz` is asked for.
#[inline]
fn ladder_cutoff(hz: f32, sample_rate: f32) -> f32 {
    safe_cutoff(hz, 5.0, sample_rate * 0.45)
}

/// The ladder's settings at a cutoff in Hz, a feedback, and an input gain.
fn ladder_settings((cutoff_hz, feedback, input_gain): (f32, f32, f32), sample_rate: f32) -> ladder::Coefficients {
    ladder::Coefficients::new(ladder::Settings {
        cutoff_hz,
        feedback,
        input_gain,
        sample_rate,
    })
}

/// The level over which a ringing Ladder counts as singing: -60 dB, the
/// quietest that is heard beside anything else.
const RINGING_LEVEL: f32 = 1e-3;

/// How slowly the level that says it sings falls: longer than half a cycle
/// of the lowest note it sings, so it never blinks between two peaks.
const RINGING_FALL_SECONDS: f32 = 0.1;

/// State for `core.filter.ladder`.
#[derive(Clone)]
struct Ladder {
    sample_rate: f32,
    /// The cutoff in pitch units, smoothed over 10 ms.
    cutoff: Smoothed,
    resonance: Smoothed,
    drive: Smoothed,
    /// The knob's slope. Modulation counts for one frame only.
    slope: ladder::Slope,
    filter: ladder::Ladder,
    /// The cutoff the last sample used, in Hz: the `cutoff` display value.
    used_cutoff: f32,
    /// The cutoff pitch in Hz.
    hz: HzRun,
    /// The input gain at the last drive.
    input_gain: Cached<f32, f32>,
    /// The settings at the last cutoff, feedback, and input gain.
    settings: Cached<(f32, f32, f32), ladder::Coefficients>,
    /// The peak level of the output while the loop's gain is enough to ring
    /// by itself, falling slowly, and 0 while it is not: the `ringing`
    /// display value.
    ringing: f32,
    /// What `ringing` keeps from one frame to the next.
    ringing_keeps: f32,
    key_track: KeyTrack,
}

impl Ladder {
    const CUTOFF: usize = param_index!(LADDER, "cutoff");
    const KEY_TRACK: usize = param_index!(LADDER, "key_track");
    const KEY_TRACK_AMOUNT: usize = param_index!(LADDER, "key_track_amount");
    const RESONANCE: usize = param_index!(LADDER, "resonance");
    const DRIVE: usize = param_index!(LADDER, "drive");
    const SLOPE: usize = param_index!(LADDER, "slope");
    /// A 24 dB ladder at 1 kHz with a cleared state.
    fn new(config: &ModuleConfig) -> Self {
        let params = LADDER.params;
        let sample_rate = config.sample_rate;
        Self {
            sample_rate: config.sample_rate,
            // Smoothed in the pitch domain, like the Multimode Filter.
            cutoff: Smoothed::new(
                pitch::from_hz(1_000.0),
                config.sample_rate,
                params[Self::CUTOFF].options.smooth_seconds,
            ),
            resonance: Smoothed::new(0.2, config.sample_rate, params[Self::RESONANCE].options.smooth_seconds),
            drive: Smoothed::new(0.0, config.sample_rate, params[Self::DRIVE].options.smooth_seconds),
            slope: ladder::Slope::Db24,
            filter: ladder::Ladder::new(config.sample_rate),
            used_cutoff: params[Self::CUTOFF].default,
            hz: HzRun::new(0.0),
            input_gain: Cached::new(0.0, ladder_gain),
            settings: Cached::new((1_000.0, 0.0, 1.0), |key| ladder_settings(key, sample_rate)),
            ringing: 0.0,
            ringing_keeps: (-1.0 / (RINGING_FALL_SECONDS * config.sample_rate)).exp(),
            key_track: KeyTrack::new(config.sample_rate),
        }
    }
}

impl Module for Ladder {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let (cutoff, on, amount) = (
            io.param(Self::CUTOFF),
            io.param(Self::KEY_TRACK),
            io.param(Self::KEY_TRACK_AMOUNT),
        );
        let resonance_param = io.param(Self::RESONANCE);
        let drive_param = io.param(Self::DRIVE);
        let slope_param = io.param(Self::SLOPE);
        let ([input, add, note], [out]) = io.split::<3, 1>();
        let cutoff = CutoffIn {
            cutoff,
            on,
            amount,
            add,
            note,
        };
        let sample_rate = self.sample_rate;
        let mut hz = [0.0; RUN];
        for i in 0..input.len() {
            if i % RUN == 0 {
                let frames = (input.len() - i).min(RUN);
                hz = self
                    .hz
                    .of(&cutoff.run(i, frames, &mut self.cutoff, &mut self.key_track), frames);
            }
            let cutoff_hz = ladder_cutoff(hz[i % RUN], sample_rate);
            self.used_cutoff = cutoff_hz;
            let resonance = resonance_param.at_or(i, self.resonance.tick()).clamp(0.0, 1.0);
            let drive = drive_param.at_or(i, self.drive.tick()).clamp(0.0, 1.0);
            let slope = slope_param.map_or(i, self.slope, slope_from);
            if slope != self.filter.target() {
                self.filter.change_slope(slope);
            }
            let limit = self.filter.step_slope();

            let x = input[i];
            if !x.is_finite() {
                // A bad input clears the loop, so it cannot stay in it.
                self.filter.clear_loop();
                self.ringing = 0.0;
                out[i] = 0.0;
                continue;
            }
            let x = kudelma_dsp::guard(x);
            let gain = self.input_gain.get(drive, ladder_gain);
            let coefficients = self.settings.get((cutoff_hz, resonance * limit, gain), |key| {
                ladder_settings(key, sample_rate)
            });
            out[i] = self.filter.tick(x, coefficients);
            let rings = slope.rings_from().is_some_and(|from| resonance * limit >= from);
            self.ringing = if rings {
                out[i].abs().max(self.ringing * self.ringing_keeps)
            } else {
                0.0
            };
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::CUTOFF => self.cutoff.set_target(pitch::from_hz(value)),
            Self::KEY_TRACK => self.key_track.set_on(value),
            Self::KEY_TRACK_AMOUNT => self.key_track.set_amount(value),
            Self::RESONANCE => self.resonance.set_target(value),
            Self::DRIVE => self.drive.set_target(value),
            Self::SLOPE => self.slope = slope_from(value),
            _ => {}
        }
    }

    /// The cutoff the last sample used (module-faces.md, The band), and
    /// whether the filter sings (Where a filter starts to sing).
    fn displays(&self, values: &mut [f32]) {
        values[0] = self.used_cutoff;
        values[1] = f32::from(u8::from(self.ringing > RINGING_LEVEL));
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        match index {
            Self::CUTOFF => self.cutoff.gliding().map(pitch::to_hz),
            Self::KEY_TRACK_AMOUNT => self.key_track.gliding_amount(),
            Self::RESONANCE => self.resonance.gliding(),
            Self::DRIVE => self.drive.gliding(),
            _ => None,
        }
    }

    fn reset(&mut self) {
        // Snap smoothing and any slope change to the knobs (live patching,
        // rule 7), and clear the loop.
        self.cutoff.reset(self.cutoff.target());
        self.resonance.reset(self.resonance.target());
        self.drive.reset(self.drive.target());
        self.filter.reset(self.slope);
        self.key_track.reset();
        self.ringing = 0.0;
        self.used_cutoff = pitch::to_hz(self.cutoff.target());
    }
}

/// `core.filter.crossover`: two or three bands that sum to a flat level
/// (MT-FILTER-07). The algorithm is in [`crossover`]. Spec:
/// `docs/design/dynamics-eq-crossover.md`.
pub static CROSSOVER: ModuleDescriptor = ModuleDescriptor {
    id: "core.filter.crossover",
    version: 1,
    name: "Crossover",
    category: "Filter",
    family: kudelma_core::Family::FiltersAndEffects,
    description: "Splits a signal into two or three frequency bands that sum to a flat level.",
    inputs: &[stereo_port("in", "In", "The signal to split.", Channels::PerChannel)],
    outputs: &[
        stereo_port(
            "low",
            "Low",
            "The frequencies below the lower split.",
            Channels::PerChannel,
        ),
        stereo_port(
            "mid",
            "Mid",
            "The frequencies between the splits. Silent with two bands.",
            Channels::PerChannel,
        ),
        stereo_port(
            "high",
            "High",
            "The frequencies above the upper split.",
            Channels::PerChannel,
        ),
    ],
    params: &[
        ParamSpec {
            name: "bands",
            label: "Bands",
            description: "How many bands it makes.",
            min: 0.0,
            max: 1.0,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Two", "Three"]),
        ParamSpec {
            name: "low_split",
            label: "Low split",
            description: "Where the low band ends.",
            min: 20.0,
            max: 16_000.0,
            default: 200.0,
            unit: "Hz",
            options: ParamOptions::DEFAULT,
        }
        .logarithmic()
        .smooth(0.005),
        ParamSpec {
            name: "high_split",
            label: "High split",
            description: "Where the high band starts. It stays at or above the low split.",
            min: 40.0,
            max: 20_000.0,
            default: 2_000.0,
            unit: "Hz",
            options: ParamOptions::DEFAULT,
        }
        .logarithmic()
        .smooth(0.005)
        .shown_when("bands", &[1]),
    ],
    role: ModuleRole::Dsp(|config| Box::new(Crossover::new(config))),
    panel: Panel::new(
        11,
        15,
        &[
            Widget::face(0, 0, 11, 9, &CROSSOVER_FACE),
            Widget::two_way(2, 9, "bands").wide(7),
            Widget::knob(2, 12, "low_split"),
            Widget::knob(6, 12, "high_split"),
        ],
    ),
    displays: &[],
    data: &[],
    roles: &[],
};

/// Crossover's face: each band's response, with a handle for each split.
/// With two bands the mid band is silent and the High split knob hidden, so
/// the face draws two bands and no High split handle (module-faces.md,
/// Modes).
static CROSSOVER_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::ResponseCurve,
    handles: &[],
    shows: &["low_split", "high_split"],
    reads: &[],
    mode: Some("bands"),
    draws: FaceDraw::ResponseCurve {
        responses: &["low", "mid", "high"],
        shapes: &[ResponseShape::LowPass, ResponseShape::Between, ResponseShape::HighPass],
        magnitude: crossover_magnitude,
        axis: ResponseAxis::Level(FILTER_RANGE_DB),
        every_response: true,
        peaks: None,
        turns: None,
        whole: None,
        follows_scale: false,
        motion: None,
        ring: None,
        line: None,
    },
};

/// The magnitude of Crossover's band `response`, in output order, at the
/// knobs' band count. NaN for the mid band with two bands, which is silent
/// and not drawn.
fn crossover_magnitude(params: &[f32], response: usize, at_hz: f32, sample_rate: f32) -> f32 {
    if params.len() != CROSSOVER.params.len() {
        return f32::NAN;
    }
    let three = params[Crossover::BANDS] >= 0.5;
    let band = match (response, three) {
        (0, true) => crossover::Band::Low,
        (0, false) => crossover::Band::Lower,
        (1, true) => crossover::Band::Mid,
        (2, true) => crossover::Band::High,
        (2, false) => crossover::Band::Upper,
        _ => return f32::NAN,
    };
    let top = sample_rate * 0.49;
    let hz = |value: f32, fallback: f32| if value.is_nan() { fallback } else { value }.clamp(1.0, top);
    let low = hz(params[Crossover::LOW_SPLIT], 200.0);
    let high = hz(params[Crossover::HIGH_SPLIT], 2_000.0);
    crossover::magnitude_db(band, low, high, at_hz, sample_rate)
}

/// State for `core.filter.crossover`.
#[derive(Clone)]
struct Crossover {
    sample_rate: f32,
    filter: crossover::Crossover,
    low_split: Smoothed,
    high_split: Smoothed,
    /// The knob's band count, as 0 for two and 1 for three.
    bands: f32,
    /// 0 is two bands and 1 is three, so a change does not click.
    three: Smoothed,
    coefficients: Cached<(f32, f32), crossover::Coefficients>,
}

impl Crossover {
    const BANDS: usize = param_index!(CROSSOVER, "bands");
    const LOW_SPLIT: usize = param_index!(CROSSOVER, "low_split");
    const HIGH_SPLIT: usize = param_index!(CROSSOVER, "high_split");

    fn new(config: &ModuleConfig) -> Self {
        let rate = config.sample_rate;
        let params = CROSSOVER.params;
        let (low, high) = (params[Self::LOW_SPLIT].default, params[Self::HIGH_SPLIT].default);
        let pitch_of = |index: usize| {
            let param = &params[index];
            Smoothed::new(pitch::from_hz(param.default), rate, param.options.smooth_seconds)
        };
        Self {
            sample_rate: rate,
            filter: crossover::Crossover::new(),
            low_split: pitch_of(Self::LOW_SPLIT),
            high_split: pitch_of(Self::HIGH_SPLIT),
            bands: params[Self::BANDS].default,
            three: Smoothed::new(params[Self::BANDS].default, rate, 0.005),
            coefficients: Cached::new((low, high), move |(low, high)| {
                crossover::Coefficients::new(low, high, rate)
            }),
        }
    }
}

impl Module for Crossover {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let bands = io.param(Self::BANDS);
        let low_default = CROSSOVER.params[Self::LOW_SPLIT].default;
        let high_default = CROSSOVER.params[Self::HIGH_SPLIT].default;
        let low_param = io.param(Self::LOW_SPLIT);
        let high_param = io.param(Self::HIGH_SPLIT);
        let top = self.sample_rate * 0.49;
        let hz_of = |value: f32, fallback: f32| {
            let hz = pitch::to_hz(value);
            if hz.is_nan() { fallback } else { hz }.clamp(1.0, top)
        };
        let ([input], [low_out, mid_out, high_out]) = io.split::<1, 3>();
        for i in 0..input.len() {
            let x = kudelma_dsp::guard(input[i]);
            let low = hz_of(low_param.map_or(i, self.low_split.tick(), pitch::from_hz), low_default);
            let high = hz_of(
                high_param.map_or(i, self.high_split.tick(), pitch::from_hz),
                high_default,
            );
            let rate = self.sample_rate;
            let coefficients = self
                .coefficients
                .get((low, high), |(low, high)| crossover::Coefficients::new(low, high, rate));
            self.three
                .set_target(if bands.at_or(i, self.bands) >= 0.5 { 1.0 } else { 0.0 });
            let three = self.three.tick();
            let out = self.filter.tick(x, coefficients);
            low_out[i] = out.lower + three * (out.low - out.lower);
            mid_out[i] = three * out.mid;
            high_out[i] = out.upper + three * (out.high - out.upper);
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::BANDS => self.bands = value,
            Self::LOW_SPLIT => self.low_split.set_target(pitch::from_hz(value)),
            Self::HIGH_SPLIT => self.high_split.set_target(pitch::from_hz(value)),
            _ => {}
        }
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        match index {
            // The splits glide in pitch. The engine glides in the knob's
            // position, which is also logarithmic, so the paths match.
            Self::LOW_SPLIT => self.low_split.gliding().map(pitch::to_hz),
            Self::HIGH_SPLIT => self.high_split.gliding().map(pitch::to_hz),
            _ => None,
        }
    }

    fn reset(&mut self) {
        self.filter.reset();
        self.low_split.reset(self.low_split.target());
        self.high_split.reset(self.high_split.target());
        self.three.reset(if self.bands >= 0.5 { 1.0 } else { 0.0 });
    }
}

/// The modules of this set, in the order the registry lists them
/// ([`crate::MODULE_SETS`]). A new module of the set goes here, and
/// nowhere else in the crate's lists. One per line, so two new modules
/// merge (CONTRIBUTING.md, Lists Git can merge).
#[rustfmt::skip]
pub(crate) static MODULES: &[&kudelma_core::ModuleDescriptor] = &[
    &SVF,
    &ONEPOLE,
    &LADDER,
    &CROSSOVER,
    &slope::SLOPE,
    &all_pass_stage::ALL_PASS_STAGE,
    &comb::COMB,
    &low_pass_gate::LOW_PASS_GATE,
    &biquad::BIQUAD,
    &hilbert::HILBERT,
    &bank::BANK,
    &formant::FORMANT,
];

#[cfg(test)]
mod tests;
