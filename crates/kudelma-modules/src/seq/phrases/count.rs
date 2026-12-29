//! The running count of a Phrase Sequencer, in quarter notes: the transport's
//! position, or the turns of a cable in Bar phase
//! (`docs/design/phrase-sequencer.md`, rules 1 and 8).

use kudelma_core::TransportInfo;
use kudelma_dsp::phase::wrap;

/// How far before a line a count is on it, as a share of a bar. A bar phase is an
/// `f32`, so the count can come out this much too low, and a line would then be
/// heard a frame late.
const ROUNDING: f64 = 4.0e-8;

/// The count on one frame.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Now {
    /// How far the music has come, in quarter notes.
    pub count: f64,
    /// How far it moves in a frame: below 0 for a cable that runs backward.
    pub step: f64,
    /// Whether the transport runs. While it is stopped nothing plays, also where a
    /// cable moves the count (rule 8).
    pub moving: bool,
    /// Whether the place jumped to here.
    pub jumped: bool,
    /// Where the bars are counted from.
    pub base: f64,
    /// A bar, in quarter notes.
    pub bar: f64,
    /// A beat, in quarter notes.
    pub beat: f64,
}

impl Now {
    /// The number of the last line at or before `count`, of lines `unit` apart.
    fn number(&self, count: f64, unit: f64) -> f64 {
        ((count - self.base) / unit).floor()
    }

    /// The line that was passed since `last`, of lines `unit` apart: the one the
    /// count came to, forward or backward.
    pub fn passed(&self, last: f64, unit: f64) -> Option<f64> {
        let (from, to) = (self.number(last, unit), self.number(self.count, unit));
        (from != to).then(|| self.base + from.max(to) * unit)
    }

    /// The beat that was passed at most `frames` frames ago, or else this frame
    /// (rule 2).
    pub fn line(&self, frames: f64) -> f64 {
        let beats = (self.count - self.base) / self.beat;
        let beat = if self.step < 0.0 { beats.ceil() } else { beats.floor() };
        let line = self.base + beat * self.beat;
        let far = (self.count - line).abs() - 2.0 * ROUNDING * self.bar;
        if far <= frames * self.step.abs() {
            line
        } else {
            self.count
        }
    }
}

/// Counts the music from frame to frame.
#[derive(Clone, Debug, Default)]
pub(super) struct Count {
    /// The count of the last frame.
    last: Option<Now>,
    /// The whole turns of the cable, and its phase on the last frame. `None`
    /// while Bar phase has no cable.
    cable: Option<(i64, f32)>,
}

impl Count {
    /// Frame `i` of a call. `phase` is the cable in Bar phase, if there is one.
    pub fn frame(&mut self, transport: &TransportInfo, i: usize, phase: Option<f32>) -> Now {
        let bar = transport.quarters_per_bar();
        let beat = transport.beat_length();
        let mut now = Now {
            count: 0.0,
            step: transport.beats_per_sample(),
            moving: transport.playing(),
            jumped: i == 0 && transport.jumped(),
            base: 0.0,
            bar,
            beat,
        };
        // Both ways use the bar and its phase, so the Transport's own Bar phase
        // in the cable gives the same count, bit for bit.
        let at = |base: f64, turns: i64, phase: f32| base + (turns as f64 + f64::from(phase) + ROUNDING) * bar;
        if let Some(phase) = phase {
            let (turns, phase) = match (self.cable, self.last) {
                (Some((turns, last)), _) => {
                    let phase = if phase.is_finite() { wrap(phase) } else { last };
                    let step = phase - last;
                    (turns + i64::from(step < -0.5) - i64::from(step > 0.5), phase)
                }
                // Plugged in: the whole bars stay.
                (None, last) => {
                    now.jumped = last.is_some();
                    let turns = last.map_or(transport.bar_at(i).0, |last| last.number(last.count, last.bar) as i64);
                    (turns, if phase.is_finite() { wrap(phase) } else { 0.0 })
                }
            };
            if let Some(last) = self.last.filter(|_| self.cable.is_some()) {
                now.base = last.base;
                if last.bar != bar {
                    // Another time signature: the count stays where it was.
                    now.base = last.count - (at(0.0, turns, phase) - last.step);
                    now.jumped = true;
                }
            }
            now.count = at(now.base, turns, phase);
            // A jump of the transport, which can move its phase too, is not the speed.
            if !(now.jumped || i == 0 && transport.was_reset()) {
                now.step = self.last.map_or(0.0, |last| now.count - last.count);
            }
            self.cable = Some((turns, phase));
        } else {
            now.jumped |= self.cable.take().is_some();
            let (turns, phase) = transport.bar_at(i);
            now.count = at(0.0, turns, phase);
        }
        self.last = Some(now);
        now
    }
}
