//! What Repeater and Gate Shaper publish for their faces: the gate that came
//! in, and the gates that go out (docs/design/module-faces.md, The lane
//! form). It only looks, and never changes what a module plays.

use crate::refresh::Refresh;
use kudelma_core::{DisplayKind, DisplayRange, DisplaySpec, LaneState, seconds_text};

/// The display value that is high while a gate moves in the picture.
pub(crate) const MOVING: &str = "picture_moves";

/// That display. The gate kind latches it, so a gate shorter than the time
/// between two reads still asks for a frame.
pub(crate) const MOVING_DISPLAY: DisplaySpec = DisplaySpec {
    name: MOVING,
    label: "Picture moves",
    description: "1 while a gate moves in the picture, else 0.",
    kind: DisplayKind::Gate,
    range: DisplayRange::UNIT,
    text: None,
};

/// Watches the gates of one module, counted in its own frames.
#[derive(Debug, Clone)]
pub(super) struct GateWatch {
    refresh: Refresh,
    /// True when a gate came or went since the last version.
    stirred: bool,
    /// How many gates have gone out.
    starts: u32,
    /// The frame the input rose on, while it is high.
    rose: Option<u64>,
    /// How long the last whole gate was high, in frames, or 0 before one.
    heard: u64,
}

impl GateWatch {
    /// Nothing heard yet, at `sample_rate` frames a second.
    pub(super) fn new(sample_rate: f32) -> Self {
        Self {
            refresh: Refresh::new(sample_rate),
            stirred: false,
            starts: 0,
            rose: None,
            heard: 0,
        }
    }

    /// The gate that comes in rose on frame `now`.
    #[inline]
    pub(super) fn rise(&mut self, now: u64) {
        self.rose = Some(now);
        self.stirred = true;
    }

    /// The gate that comes in fell on frame `now`.
    #[inline]
    pub(super) fn fall(&mut self, now: u64) {
        if let Some(rose) = self.rose.take() {
            self.heard = now.saturating_sub(rose);
        }
        self.stirred = true;
    }

    /// A gate went out.
    #[inline]
    pub(super) fn start(&mut self) {
        self.starts = self.starts.wrapping_add(1);
        self.stirred = true;
    }

    /// Counts one frame, in which `busy` says that a gate plays or waits.
    #[inline]
    pub(super) fn tick(&mut self, busy: bool) {
        self.stirred |= busy || self.rose.is_some();
        let stirred = &mut self.stirred;
        self.refresh.tick(|| std::mem::take(stirred));
    }

    /// True while the picture moves.
    pub(super) fn moving(&self) -> bool {
        self.stirred || self.refresh.moving()
    }

    /// What the module's `readout_version` gives.
    pub(super) fn version(&self) -> u32 {
        self.refresh.version()
    }

    /// How long the gate that came last was high, in frames. One that is
    /// still high counts once it is longer than the one before it, so the
    /// picture holds still while steady gates come in.
    fn heard(&self, now: u64) -> u64 {
        let so_far = self.rose.map_or(0, |rose| now.saturating_sub(rose));
        self.heard.max(so_far)
    }

    /// The state at frame `now`: `sounds` where a gate goes out, `place` in
    /// the module's own count, and `between` the frames between two gates.
    pub(super) fn state(
        &self,
        now: u64,
        (sounds, place): (bool, f32),
        between: Option<u64>,
        sample_rate: f64,
    ) -> LaneState {
        let seconds = |frames: u64| (frames as f64 / sample_rate) as f32;
        LaneState {
            high: sounds,
            starts: self.starts,
            place,
            times: [seconds(self.heard(now)), seconds(between.unwrap_or(0))],
            mode: 0,
        }
    }

    /// Back to nothing heard, for `Module::reset`. The version moves, so the
    /// picture follows.
    pub(super) fn clear(&mut self) {
        self.stirred = false;
        self.starts = 0;
        self.rose = None;
        self.heard = 0;
        self.refresh.touch();
    }
}

/// What stands beside the gate that came in, which was high for `heard`
/// seconds: "In 84.0 ms". Empty before any gate, so the picture says nothing
/// of what is not there.
pub(super) fn came(heard: f32) -> String {
    if heard > 0.0 {
        format!("In {}", seconds_text(f64::from(heard), None))
    } else {
        String::new()
    }
}

/// What a screen reader hears of the measured `heard` and `between`. Empty
/// before any gate.
pub(super) fn measured([heard, between]: [f32; 2]) -> String {
    let text = |seconds: f32| seconds_text(f64::from(seconds), None);
    match (heard > 0.0, between > 0.0) {
        (false, _) => String::new(),
        (true, false) => format!("The last gate in lasted {}.", text(heard)),
        (true, true) => format!(
            "The last gate in lasted {}, and gates come {} apart.",
            text(heard),
            text(between)
        ),
    }
}

#[cfg(test)]
mod tests;
