//! Which of N steps a phase or a clock is on, and when a step is entered.
//! Euclidean Rhythm and Clock Quantise share it, so their grids agree
//! (`docs/design/p2-modules.md`, Euclidean rhythm; `docs/design/clock.md`,
//! Clock Quantise).

use kudelma_core::TransportInfo;
use kudelma_core::signal::WrapDetector;
use kudelma_dsp::phase::wrap;

/// Where the steps come from on one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StepSource {
    /// From a phase. `follows_bar` is true while the phase input reads the
    /// transport's bar phase, so the transport's rule for jumps applies.
    Phase {
        /// The phase input reads its default, the bar phase.
        follows_bar: bool,
    },
    /// From clock edges, one step for each.
    Clock {
        /// A rising edge on the clock input on this frame.
        clock: bool,
        /// A rising edge on the reset input on this frame: back to the wait
        /// before step 0.
        reset: bool,
    },
}

/// What happened on one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StepFrame {
    /// The transport is stopped: nothing plays, whatever the source is
    /// (`docs/design/clock.md`, rule 12).
    Stopped,
    /// The steps moved, or did not.
    Running {
        /// The step entered on this frame, if one was.
        enter: Option<u32>,
        /// The entry is silent: the first running frame after a stop, away
        /// from the start of a phase cycle, or after a jump, away from the
        /// start of a bar.
        silent: bool,
        /// The step was cleared on this frame, by a stop, a jump, or a reset.
        cleared: bool,
        /// The playhead went round on this frame: the phase wrapped, either
        /// way, or a clock moved from the last step to the first. Entering a
        /// step after the start, a stop, a jump, or a reset is no wrap.
        wrapped: bool,
    },
}

/// Follows the steps of a phase or a clock, frame by frame.
#[derive(Debug, Clone)]
pub(crate) struct StepFollower {
    /// The step playing now. `None` before a step is entered: in Clock mode
    /// that is the wait for the first clock, and in Phase mode it lasts until
    /// the first frame.
    step: Option<u32>,
    /// The steps when the current step was entered. It says when that step
    /// ends, so turning a knob never cuts it in half.
    entered_steps: u32,
    /// Whether the last frame followed the bar. A frame that starts following
    /// it, from Clock mode or when a cable is pulled, enters its step
    /// silently, as the first running frame does.
    following: bool,
    /// The transport stopped, and no step was entered since. The step a phase
    /// is in at the start is entered silently.
    halted: bool,
    wrap: WrapDetector,
}

impl StepFollower {
    /// A follower before its first step.
    pub(crate) const fn new() -> Self {
        Self {
            step: None,
            entered_steps: 1,
            following: false,
            halted: false,
            wrap: WrapDetector::new(),
        }
    }

    /// The step playing now, or `None` before the first.
    pub(crate) fn step(&self) -> Option<u32> {
        self.step
    }

    /// Back to before the first step.
    pub(crate) fn reset(&mut self) {
        self.step = None;
        self.following = false;
        self.halted = false;
        self.wrap.reset();
    }

    /// The step a phase points at, with `steps` steps.
    fn step_at(phase: f32, steps: u32) -> u32 {
        ((phase * steps as f32) as u32).min(steps - 1)
    }

    /// Follows frame `i` of a call: `phase` is the phase input's value on it
    /// (seen in every mode, so a change of source is no event), and `steps`
    /// the number of steps, at least 1.
    pub(crate) fn frame(
        &mut self,
        phase: f32,
        steps: u32,
        source: StepSource,
        transport: &TransportInfo,
        i: usize,
    ) -> StepFrame {
        // A bad phase holds the step, and must not reach the wrap detector.
        let wrapped_phase = phase.is_finite().then(|| wrap(phase));
        let wrapped = wrapped_phase.is_some_and(|phase| self.wrap.wrapped(phase));
        let follows_bar = matches!(source, StepSource::Phase { follows_bar: true });
        let mut cleared = false;
        // A stop ends the step, whatever leads it. A phase loses its place in
        // the steps, and finds it again at the start. Clocks move nothing
        // while stopped, so the next one after the start goes on from here.
        // The wrap detector keeps this frame's phase, as Clock does, so a
        // cycle that starts on the next frame still fires.
        if !transport.playing() {
            match source {
                StepSource::Phase { .. } => {
                    self.step = None;
                    self.halted = true;
                }
                StepSource::Clock { reset: true, .. } => self.step = None,
                StepSource::Clock { .. } => {}
            }
            return StepFrame::Stopped;
        }
        // Following the bar, a jump enters no step mid-way either.
        if follows_bar && i == 0 && transport.jumped() {
            self.step = None;
            cleared = true;
        }
        // The first running frame after a stop or a jump plays only at the
        // very start of a cycle. Anywhere else it takes its step silently, and
        // plays from the next boundary.
        let joins = self.halted || follows_bar && (self.step.is_none() || !self.following);
        let silent = joins && matches!(source, StepSource::Phase { .. }) && wrapped_phase != Some(0.0);
        self.following = follows_bar;

        let (enter, went_round) = match source {
            StepSource::Clock { clock, reset } => {
                if reset {
                    self.step = None;
                    cleared = true;
                }
                let next = clock.then(|| match self.step {
                    Some(step) if step + 1 < steps => step + 1,
                    _ => 0,
                });
                (next, next == Some(0) && self.step.is_some())
            }
            // The current step is judged with the steps it was entered with,
            // so a turn of the knob waits for the next step.
            StepSource::Phase { .. } => (
                wrapped_phase.and_then(|phase| match self.step {
                    Some(step) if !wrapped && Self::step_at(phase, self.entered_steps) == step => None,
                    _ => Some(Self::step_at(phase, steps)),
                }),
                wrapped && self.step.is_some(),
            ),
        };
        if let Some(step) = enter {
            self.entered_steps = steps;
            self.step = Some(step);
            self.halted = false;
        }
        StepFrame::Running {
            enter,
            silent,
            cleared,
            wrapped: went_round && enter.is_some(),
        }
    }
}

#[cfg(test)]
mod tests;
