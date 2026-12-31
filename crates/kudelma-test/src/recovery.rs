//! The checks that a module recovers from a bad or a huge input: NaN and infinity
//! ([`Harness::check_non_finite_recovery`]), and the largest finite values
//! ([`Harness::check_extreme_recovery`]).

use super::{Harness, MAX_BLOCK, Render};
use kudelma_core::{InputKey, SignalType};

/// First frame of the non-finite input in
/// [`Harness::check_non_finite_recovery`]. The module runs normally before
/// it, so it has state to lose. The bad frames cover [`BAD_EDGE`].
pub const BAD_START: usize = 998;

/// How many frames the non-finite input lasts in
/// [`Harness::check_non_finite_recovery`].
pub const BAD_FRAMES: usize = 8;

/// The rising edge of [`Signal::non_finite_busy`](super::Signal::non_finite_busy) inside the bad frames. A
/// module that stores an input on a trigger on another input takes the bad
/// value here.
pub const BAD_EDGE: usize = 1_002;

/// The next rising edge of [`Signal::non_finite_busy`](super::Signal::non_finite_busy). It overwrites bad state
/// that [`BAD_EDGE`] captured, so the recovery time must end before it, or the
/// check would pass a module that kept the bad value until then.
pub const BAD_NEXT_EDGE: usize = 1_962;

/// Time a module may take to give finite output again after the
/// non-finite input ends, in [`Harness::check_non_finite_recovery`], in
/// seconds. The check turns it into frames at the harness's sample rate, so
/// the rule is the same 10 ms at any rate (480 frames at 48 kHz).
pub const RECOVERY_SECONDS: f64 = 0.010;

/// Frame where [`Harness::check_extreme_recovery`] starts to hold the extreme
/// value. It holds across the first rising edge of [`Signal::extreme_busy`](super::Signal::extreme_busy), so
/// state captured on a trigger sees the value.
pub const EXTREME_START: usize = 544;

/// How long [`Harness::check_extreme_recovery`] holds the extreme value, in
/// frames.
pub const EXTREME_FRAMES: usize = 960;

/// Frame where one pass of [`Harness::check_extreme_recovery`] flips the sign,
/// after the first rising edge. Subtracting a new huge value from a stored one
/// of the other sign overflows, which holding one sign never shows.
pub const EXTREME_FLIP: usize = 1_144;

/// Frames from the end of the hold until output must match a clean render, in
/// [`Harness::check_extreme_recovery`]. A huge value takes time to leave a slow
/// filter or envelope.
pub const EXTREME_SETTLE: usize = 12_000;

/// The second rising edge of [`Signal::extreme_busy`](super::Signal::extreme_busy). That edge overwrites bad
/// state captured on the first one, so the comparison must end here, or it
/// would pass a module that kept the bad value until then.
pub const EXTREME_NEXT_EDGE: usize = 25_032;

/// The shortest render for [`Harness::check_extreme_recovery`]: two periods of
/// [`Signal::extreme_busy`](super::Signal::extreme_busy).
pub const EXTREME_RENDER: usize = 48_000;

/// Which inputs take the huge value in the extreme check.
#[derive(Clone, Copy)]
enum ExtremeTarget {
    /// Each input in turn, the others staying normal.
    Each,
    /// One input, by index.
    One(usize),
    /// Every input together.
    AllAtOnce,
}

/// What the extreme check requires of the outputs. Each level includes the ones
/// below it.
#[derive(Clone, Copy, PartialEq)]
enum ExtremeLevel {
    /// Matches a clean render after the settling time.
    Recovers,
    /// Returns to a normal size after the next edge.
    Bounded,
    /// Stays finite for the whole render.
    Finite,
}

/// What is wrong with the output `samples` of a render with a huge input, against the
/// `clean` render of the same output, at the level the check requires. `None` when it
/// holds.
fn extreme_fault(samples: &[f32], clean: &[f32], phase: bool, level: ExtremeLevel) -> Option<String> {
    if let Some(frame) = samples.iter().position(|value| !value.is_finite()) {
        return Some(format!("{} at frame {frame}: not finite", samples[frame]));
    }
    if level == ExtremeLevel::Finite {
        return None;
    }
    let peak = clean.iter().fold(1.0f32, |peak, value| peak.max(value.abs()));
    let differs = |&frame: &usize| {
        if phase {
            // A captured value may rightly leave a phase at another offset, but it must
            // move at the same speed, the shorter way round the cycle.
            let step = |s: &[f32]| s[frame] - s[frame - 1];
            let gap = step(samples) - step(clean);
            (gap - gap.round()).abs() > 1e-6
        } else {
            (samples[frame] - clean[frame]).abs() > peak * 1e-3
        }
    };
    let compare_from = EXTREME_START + EXTREME_FRAMES + EXTREME_SETTLE;
    if level == ExtremeLevel::Recovers
        && let Some(frame) = (compare_from..EXTREME_NEXT_EDGE).find(differs)
    {
        return Some(format!(
            "{} at frame {frame}, but {} on a clean render: it did not recover",
            samples[frame], clean[frame]
        ));
    }
    let frame = (EXTREME_NEXT_EDGE..samples.len()).find(|&frame| samples[frame].abs() > peak * 10.0)?;
    Some(format!(
        "{} at frame {frame}, but a clean render peaks at {peak}: it stayed huge",
        samples[frame]
    ))
}

impl Harness {
    /// Checks that the module recovers from a non-finite input (#127).
    ///
    /// For each input in turn, and for each of NaN, infinity, and minus
    /// infinity, it renders with that value on the input for
    /// [`BAD_FRAMES`] frames from frame [`BAD_START`] (or the configured
    /// [`Harness::non_finite_start`]), in blocks of 1 frame (as a feedback loop
    /// calls the module) and of [`MAX_BLOCK`]. The input
    /// counts as connected. Every other frame and input reads what the
    /// render reads without the check: its signal, or its port default. It
    /// panics unless every output is finite again from [`RECOVERY_SECONDS`]
    /// after the bad frames to the end of the render.
    ///
    /// Only inputs get bad values. Parameters cannot: the engine fills a
    /// modulated parameter through `ParamSpec::denormalize`, which turns NaN
    /// into the default and clamps infinity.
    ///
    /// A module passes when it ignores a non-finite input or recovers from
    /// it. It fails when it keeps the value in its state, because the patch
    /// then stays broken after its input is sane again. The render must be
    /// long enough to show that: more than the configured start + [`BAD_FRAMES`]
    /// frames plus [`RECOVERY_SECONDS`] of frames, and longer for a module that holds
    /// samples, such as a delay, so a held bad value would come out again.
    #[track_caller]
    pub fn check_non_finite_recovery(&self) {
        let frames = self.frame_count();
        let start = self.non_finite_start;
        let recovery_frames = (RECOVERY_SECONDS * f64::from(self.sample_rate)).ceil() as usize;
        let clean_from = start + BAD_FRAMES + recovery_frames;
        assert!(
            frames > clean_from,
            "{}: the render is {frames} frames long, but the non-finite check needs more than {clean_from}",
            self.descriptor.id
        );
        let (clean, connected) = self.input_buffers();
        for (port, spec) in self.descriptor.inputs.iter().enumerate() {
            for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                let mut inputs = clean.clone();
                inputs[port][start..start + BAD_FRAMES].fill(bad);
                let mut connected = connected.clone();
                connected[port] = true;
                // Block size 1 is how a feedback loop calls the module.
                for block in [1, MAX_BLOCK] {
                    let render = self.run(block, &inputs, &connected);
                    self.assert_finite_from(clean_from, (&render, block), || {
                        let end = start + BAD_FRAMES - 1;
                        format!("after {bad} on input `{}` (frames {start} to {end})", spec.name)
                    });
                }
            }
        }
    }

    /// Panics unless every output of `render` is finite from frame `clean_from` on, naming
    /// the input that `after` tells of.
    #[track_caller]
    fn assert_finite_from(&self, clean_from: usize, (render, block): (&Render, usize), after: impl Fn() -> String) {
        for (output, samples) in render.outputs.iter().enumerate() {
            let Some(frame) = samples[clean_from..].iter().position(|value| !value.is_finite()) else {
                continue;
            };
            let frame = clean_from + frame;
            panic!(
                "{}: {}, output `{}` is still {} at frame {frame} (block size {block}). A module must ignore a non-finite \
                 input or recover from it, not keep it in its state.",
                self.descriptor.id,
                after(),
                self.descriptor.outputs[render.layout.port_of(output)].name,
                samples[frame],
            );
        }
    }

    /// Checks that a module survives huge finite inputs (#552). Cables are never
    /// clipped (ADR-0007), so a feedback patch can send these. For each input in
    /// turn, it holds `f32::MAX`, then `-f32::MAX`, then one flipping to the other
    /// at [`EXTREME_FLIP`], from [`EXTREME_START`] for [`EXTREME_FRAMES`]
    /// frames. It panics unless every output is finite for
    /// the whole render, matches a clean render from the end of the settling
    /// time up to [`EXTREME_NEXT_EDGE`], and has a normal size after that. A
    /// phase output matches by its speed, not its value.
    ///
    /// The render must last [`EXTREME_RENDER`] frames at 48 kHz, on inputs of
    /// [`Signal::extreme_busy`](super::Signal::extreme_busy) or their defaults.
    #[track_caller]
    pub fn check_extreme_recovery(&self) {
        self.check_extreme(ExtremeTarget::Each, ExtremeLevel::Recovers);
    }

    /// [`Harness::check_extreme_recovery`] for one input.
    #[track_caller]
    pub fn check_extreme_recovery_on(&self, input: InputKey) {
        self.check_extreme(ExtremeTarget::One(self.extreme_port(input)), ExtremeLevel::Recovers);
    }

    /// The part of [`Harness::check_extreme_recovery`] that does not compare
    /// with a clean render, for one input. It is for an input where a huge value
    /// is a real event, so the module rightly diverges from a clean render, such
    /// as a counter's trigger. The output must still stay finite and return to a
    /// normal size.
    #[track_caller]
    pub fn check_extreme_stays_bounded_on(&self, input: InputKey) {
        self.check_extreme(ExtremeTarget::One(self.extreme_port(input)), ExtremeLevel::Bounded);
    }

    /// [`Harness::check_extreme_recovery`] with the huge value on every input at
    /// once. A bug that needs two huge inputs together, such as a product that
    /// overflows, never shows with one input at a time.
    #[track_caller]
    pub fn check_extreme_recovery_all(&self) {
        self.check_extreme(ExtremeTarget::AllAtOnce, ExtremeLevel::Recovers);
    }

    /// [`Harness::check_extreme_stays_bounded_on`] with the huge value on every
    /// input at once, for a module with a stated exception.
    #[track_caller]
    pub fn check_extreme_stays_bounded_all(&self) {
        self.check_extreme(ExtremeTarget::AllAtOnce, ExtremeLevel::Bounded);
    }

    /// Only the finite part of [`Harness::check_extreme_recovery`], each input in
    /// turn. It is for a module with its parameters turned up, which may rightly
    /// ring for a long time.
    #[track_caller]
    pub fn check_extreme_finite(&self) {
        self.check_extreme(ExtremeTarget::Each, ExtremeLevel::Finite);
    }

    /// [`Harness::check_extreme_finite`] with the huge value on every input at
    /// once.
    #[track_caller]
    pub fn check_extreme_finite_all(&self) {
        self.check_extreme(ExtremeTarget::AllAtOnce, ExtremeLevel::Finite);
    }

    /// The index of input `key`, for the extreme check.
    #[track_caller]
    fn extreme_port(&self, key: InputKey) -> usize {
        self.own(key.descriptor(), key.index(), "input")
    }

    /// Runs the extreme check on `target`, requiring `level` of the outputs.
    #[track_caller]
    fn check_extreme(&self, target: ExtremeTarget, level: ExtremeLevel) {
        let id = self.descriptor.id;
        let frames = self.frame_count();
        assert!(
            frames >= EXTREME_RENDER,
            "{id}: the render is {frames} frames long, but the extreme check needs {EXTREME_RENDER}"
        );
        let hold_end = EXTREME_START + EXTREME_FRAMES;
        let (clean_inputs, connected) = self.input_buffers();
        let base = self.run(MAX_BLOCK, &clean_inputs, &connected);
        for (ports, name) in self.extreme_runs(target) {
            // A clean render differs only if the check adds a cable.
            let added = ports.iter().any(|&port| !connected[port]);
            let mut connected = connected.clone();
            for &port in &ports {
                connected[port] = true;
            }
            let own = added.then(|| self.run(MAX_BLOCK, &clean_inputs, &connected));
            let clean = own.as_ref().unwrap_or(&base);
            for (extreme, flipped) in [(f32::MAX, f32::MAX), (-f32::MAX, -f32::MAX), (f32::MAX, -f32::MAX)] {
                let mut inputs = clean_inputs.clone();
                for &port in &ports {
                    inputs[port][EXTREME_START..EXTREME_FLIP].fill(extreme);
                    inputs[port][EXTREME_FLIP..hold_end].fill(flipped);
                }
                let render = self.run(MAX_BLOCK, &inputs, &connected);
                for (output, (samples, clean)) in render.outputs.iter().zip(&clean.outputs).enumerate() {
                    let port = &self.descriptor.outputs[render.layout.port_of(output)];
                    let wrong = extreme_fault(samples, clean, port.signal == SignalType::Phase, level);
                    if let Some(wrong) = wrong {
                        panic!(
                            "{id}: after {extreme:e} then {flipped:e} on {name}, output `{}` is {wrong}",
                            port.name
                        );
                    }
                }
            }
        }
    }

    /// The runs `target` asks for: the inputs that take the huge value together,
    /// and how a failure names them. A module with no inputs has no run.
    fn extreme_runs(&self, target: ExtremeTarget) -> Vec<(Vec<usize>, String)> {
        let inputs = self.descriptor.inputs;
        let one = |port: usize| (vec![port], format!("input `{}`", inputs[port].name));
        match target {
            ExtremeTarget::Each => (0..inputs.len()).map(one).collect(),
            ExtremeTarget::One(port) => vec![one(port)],
            ExtremeTarget::AllAtOnce if inputs.is_empty() => Vec::new(),
            ExtremeTarget::AllAtOnce => vec![((0..inputs.len()).collect(), "every input at once".to_string())],
        }
    }
}
