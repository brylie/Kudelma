//! Where a Note Cycle is in its phrase, and what its player does on each frame
//! (`docs/design/note-cycle.md`, Rules): by its own phase ([`Own`]), or by a
//! cable in Phase ([`Swept`]). Nothing here knows a note.

use kudelma_core::TransportInfo;
use kudelma_dsp::phase::wrap;

/// What the player of the phrase does on one frame. Places are in quarter
/// notes from the start of the first loop, and go on from loop to loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::seq) enum Move {
    /// Nothing sounds.
    Silent,
    /// Play goes on from the place `from`, and this frame is at `to`. `origin`
    /// is where the first loop that plays begins.
    Start { from: f64, origin: f64, to: f64 },
    /// The frame is at `to`.
    Go { to: f64 },
    /// The frame is at `to`, but a new loop waits: notes only end.
    Wait { to: f64 },
    /// The frame is at `to`, where every note ends and none starts. Play goes on
    /// from there.
    Cut { to: f64 },
}

/// One frame: what the player does, whether the phrase came to its end, and
/// where in the phrase it is, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Step {
    pub play: Move,
    pub ended: bool,
    pub phase: f32,
}

impl Step {
    /// Silent, at the beginning.
    const SILENT: Self = Self {
        play: Move::Silent,
        ended: false,
        phase: 0.0,
    };
}

/// The `play` input on one frame.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::seq) struct Gate {
    /// Whether it has a cable. Without one it is high.
    pub cabled: bool,
    pub high: bool,
    pub rose: bool,
    pub fell: bool,
}

/// The settings a frame is played with.
#[derive(Clone, Copy, Debug)]
pub(super) struct Settings {
    /// The length of the phrase, in quarter notes.
    pub length: f64,
    /// Whether the phrase goes round.
    pub loops: bool,
    /// Frames a second.
    pub rate: f32,
}

impl Settings {
    /// The longest gate that is a trigger, in frames: 1 ms, rounded down.
    fn trigger(&self) -> u32 {
        (f64::from(self.rate) * 0.001) as u32
    }

    /// How long a new loop waits, in frames: 0.2 ms, rounded up.
    fn wait(&self) -> u32 {
        (f64::from(self.rate) * 0.0002).ceil() as u32
    }
}

/// What the own phase is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    /// It plays nothing until Play rises.
    Idle,
    /// It starts from its beginning where the transport next runs, which can be
    /// this frame.
    Due,
    /// It goes on where the anchor says, on the next frame the transport runs.
    Joins,
    /// It plays.
    Plays,
    /// It came to its end and does not go round.
    Over,
}

/// The own phase: the transport's position less an anchor (rule 2).
#[derive(Clone, Debug)]
pub(super) struct Own {
    run: Run,
    /// The position where the phrase began, in quarter notes.
    anchor: f64,
    /// Where the first loop that plays begins, for the player. Below every
    /// place once loops came before.
    origin: f64,
    /// The loop of the last frame.
    turn: i64,
    /// The length of the last frame.
    length: f64,
    /// It plays to its end whatever Loop says: a trigger started it, or its
    /// gate fell with Loop off.
    once: bool,
    /// It has begun, and has not come to its end.
    under_way: bool,
    /// How many frames ago Play rose, while its fall can still make it a
    /// trigger.
    rose: Option<u32>,
    /// How many frames a new loop still waits.
    wait: u32,
    /// Whether Play had a cable on the last frame.
    cabled: bool,
}

impl Own {
    pub fn new() -> Self {
        Self {
            run: Run::Idle,
            anchor: 0.0,
            origin: 0.0,
            turn: 0,
            length: 0.0,
            once: false,
            under_way: false,
            rose: None,
            wait: 0,
            // So the first frame with no cable starts it.
            cabled: true,
        }
    }

    /// The module follows its own phase again, after a cable.
    pub fn resume(&mut self) {
        if self.run == Run::Plays {
            self.run = Run::Joins;
        }
    }

    /// A frame that a cable in Phase plays. The edges of Play still count for
    /// when the cable is taken out: the own phase is then silent while Play is
    /// low, and starts from its beginning if Play rose meanwhile.
    pub fn wait_out(&mut self, gate: Gate) {
        if gate.rose && gate.cabled {
            self.once = false;
            self.run = Run::Due;
        } else if gate.rose {
            self.home(Run::Joins);
        } else if gate.fell {
            self.run = Run::Idle;
        }
        if gate.rose || gate.fell {
            self.rose = None;
        }
    }

    /// Frame `i` of a call. `reset` is a trigger in the module's Reset.
    pub fn frame(&mut self, transport: &TransportInfo, i: usize, set: Settings, gate: Gate, reset: bool) -> Step {
        let jumped = i == 0 && transport.jumped();
        self.hear(jumped && transport.was_reset(), reset, gate, set);
        if !transport.playing() {
            if self.run == Run::Plays {
                self.run = Run::Joins;
            }
            return Step {
                phase: self.held_phase(transport, i, set),
                ..Step::SILENT
            };
        }
        if self.run == Run::Over && set.loops && gate.high && !self.once {
            // Loop was switched on: it goes on where it would be by now.
            self.run = Run::Joins;
        }
        let jumped = jumped || self.run == Run::Plays && self.moved(transport, i, set);
        match self.run {
            Run::Idle | Run::Over => Step::SILENT,
            Run::Due => {
                self.anchor = line_at(transport, i);
                self.begin(set.length);
                let phase = transport.cycle_from(i, self.anchor, set.length).1;
                Step {
                    play: Move::Start {
                        from: 0.0,
                        origin: 0.0,
                        to: f64::from(phase) * set.length,
                    },
                    ended: false,
                    phase,
                }
            }
            Run::Plays if !jumped => self.go_on(transport, i, set, gate),
            Run::Joins | Run::Plays => self.join(transport, i, set),
        }
    }

    /// Takes the resets and the edges of Play on a frame, in that order.
    /// `home` is the transport's own reset.
    fn hear(&mut self, home: bool, reset: bool, gate: Gate, set: Settings) {
        if !gate.cabled && self.cabled {
            self.home(Run::Joins);
        }
        self.cabled = gate.cabled;
        self.rose = self.rose.map(|frames| frames.saturating_add(1));
        if home || reset {
            self.rose = None;
            self.once = false;
            match (gate.high, home) {
                (true, true) => self.home(Run::Joins),
                (true, false) => self.run = Run::Due,
                (false, _) => self.run = Run::Idle,
            }
        }
        if gate.cabled && gate.rose {
            self.rose = Some(0);
            self.once = false;
            if !home {
                self.run = Run::Due;
            }
        }
        if gate.cabled && gate.fell {
            let trigger = self.rose.take().is_some_and(|frames| frames <= set.trigger());
            if trigger || !set.loops {
                self.once = true;
            } else {
                self.run = Run::Idle;
            }
        }
    }

    /// Puts the anchor at bar 1.
    fn home(&mut self, run: Run) {
        (self.anchor, self.origin, self.run) = (0.0, 0.0, run);
        self.once = false;
        self.under_way = false;
    }

    /// The phrase plays from its beginning, or from inside its first loop.
    fn begin(&mut self, length: f64) {
        self.run = Run::Plays;
        (self.origin, self.turn, self.wait) = (0.0, 0, 0);
        self.length = length;
        self.under_way = true;
    }

    /// Where a stopped phrase waits.
    fn held_phase(&self, transport: &TransportInfo, i: usize, set: Settings) -> f32 {
        if self.run == Run::Joins {
            transport.cycle_from(i, self.anchor, set.length).1
        } else {
            0.0
        }
    }

    /// Whether another length moved the place in the phrase. Where it did not,
    /// the notes sound on.
    fn moved(&mut self, transport: &TransportInfo, i: usize, set: Settings) -> bool {
        if set.length == self.length {
            return false;
        }
        let (past, before) = transport.cycle_from(i, self.anchor, self.length);
        let (turn, now) = transport.cycle_from(i, self.anchor, set.length);
        let shift = f64::from(before) * self.length - f64::from(now) * set.length;
        // Where the old length ends on this very frame, the turn before is still
        // to be ended, so End fires.
        self.turn = turn - i64::from(past > self.turn);
        self.length = set.length;
        shift.abs() > 1e-3 || (turn > 0 && (self.once || !set.loops))
    }

    /// The first frame after a jump, a stop, or a change of the length: play
    /// goes on inside the phrase.
    fn join(&mut self, transport: &TransportInfo, i: usize, set: Settings) -> Step {
        let ends = self.once || !set.loops;
        let (mut turn, _) = transport.cycle_from(i, self.anchor, set.length);
        if turn < 0 {
            // The position went back to before the phrase began.
            if ends {
                self.anchor = transport.position_at(i);
                self.origin = 0.0;
            } else {
                self.anchor += turn as f64 * set.length;
                self.origin = f64::NEG_INFINITY;
            }
            turn = 0;
        }
        if turn > 0 && ends {
            let ended = self.under_way;
            self.run = Run::Over;
            self.under_way = false;
            return Step { ended, ..Step::SILENT };
        }
        let (_, phase) = transport.cycle_from(i, self.anchor, set.length);
        let origin = self.origin;
        self.begin(set.length);
        (self.origin, self.turn) = (origin, turn);
        let to = (turn as f64 + f64::from(phase)) * set.length;
        Step {
            play: Move::Start { from: to, origin, to },
            ended: false,
            phase,
        }
    }

    /// A frame that follows the last one.
    fn go_on(&mut self, transport: &TransportInfo, i: usize, set: Settings, gate: Gate) -> Step {
        let (turn, phase) = transport.cycle_from(i, self.anchor, set.length);
        let ended = turn > self.turn;
        self.wait = self.wait.saturating_sub(1);
        if ended {
            self.turn = turn;
            if self.once || !set.loops {
                self.run = Run::Over;
                self.under_way = false;
                return Step { ended, ..Step::SILENT };
            }
            self.wait = if gate.cabled { set.wait() } else { 0 };
        }
        let to = (turn as f64 + f64::from(phase)) * set.length;
        let play = if self.wait > 0 {
            Move::Wait { to }
        } else {
            Move::Go { to }
        };
        Step { play, ended, phase }
    }
}

/// Where a phrase that starts on frame `i` begins: on the beat, if there was
/// one up to 1 ms before, else on the frame (`docs/design/phrase-sequencer.md`,
/// rule 2). A patched hand-over answers a frame late or more, and an anchor on
/// the frame would add those parts up.
fn line_at(transport: &TransportInfo, i: usize) -> f64 {
    let position = transport.position_at(i);
    let beats = position / transport.beat_length();
    // A position a rounding error before a beat is on it.
    let beat = if (beats - beats.round()).abs() < 1e-9 {
        beats.round()
    } else {
        beats.floor()
    };
    let line = beat * transport.beat_length();
    // A minute has 60,000 ms.
    let late = (position - line) * 60_000.0 / transport.tempo();
    if late <= 1.0 { line } else { position }
}

/// A cable in Phase: the place follows it, forward and backward, also while
/// the transport is stopped (rule 3).
#[derive(Clone, Debug, Default)]
pub(super) struct Swept {
    /// The phase of the last frame.
    last: Option<f32>,
    /// The whole turns the cable has made, less those back.
    turns: i64,
    /// The first loop that has played.
    first: i64,
    /// Whether Play was high on the last frame.
    open: bool,
    /// How many frames a new loop still waits.
    wait: u32,
    /// The length of the last frame.
    length: f64,
}

impl Swept {
    /// Frame `i` of a call, with `phase` from the cable.
    pub fn frame(&mut self, transport: &TransportInfo, i: usize, set: Settings, gate: Gate, phase: f32) -> Step {
        let phase = if phase.is_finite() {
            wrap(phase)
        } else {
            self.last.unwrap_or(0.0)
        };
        let jumped = i == 0 && transport.jumped();
        if jumped {
            // The cable most likely follows the transport, so this is no sweep.
            self.last = None;
            self.turns = 0;
            // After a reset no loop came before, as at the start.
            self.first = if transport.was_reset() { 0 } else { -1 };
        }
        let step = self.last.map_or(0.0, |last| phase - last);
        self.last = Some(phase);
        let turn = i64::from(step < -0.5) - i64::from(step > 0.5);
        self.turns += turn;
        self.first = self.first.min(self.turns);
        self.wait = self.wait.saturating_sub(1);
        let ended = turn != 0;
        if ended && gate.cabled {
            self.wait = set.wait();
        }
        let to = (self.turns as f64 + f64::from(phase)) * set.length;
        let goes_on = self.open && !jumped && set.length == self.length;
        self.open = gate.high;
        self.length = set.length;
        let play = if !gate.high {
            Move::Silent
        } else if !goes_on {
            self.wait = 0;
            Move::Start {
                from: to,
                origin: self.first as f64 * set.length,
                to,
            }
        } else if self.wait > 0 {
            Move::Wait { to }
        } else {
            Move::Go { to }
        };
        Step { play, ended, phase }
    }
}

#[cfg(test)]
mod tests;
