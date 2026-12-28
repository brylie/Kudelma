//! Which phrase of a Phrase Sequencer plays, where it is, and what plays next
//! (`docs/design/phrase-sequencer.md`, Rules). Nothing here knows a note.

use super::count::{Count, Now};
use crate::seq::note_cycle::place::{Gate, Move};
use kudelma_core::{PhraseNext, PhrasePress, PhraseWait, TransportInfo};

/// The most phrases.
pub(super) const PHRASES: usize = 8;

/// How near two places are the same one, in quarter notes.
const NEAR: f64 = 1.0e-3;

/// When the marked phrase takes over (rule 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ChangeAt {
    LoopEnd,
    Bar,
    Beat,
    Now,
}

impl ChangeAt {
    /// The choice that a parameter's value says.
    pub fn from_value(value: f32) -> Self {
        match value.round().clamp(0.0, 3.0) as u32 {
            0 => Self::LoopEnd,
            1 => Self::Bar,
            2 => Self::Beat,
            _ => Self::Now,
        }
    }
}

/// What ends the tile by itself (rule 15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StopAfter {
    Never,
    Rounds(u32),
    Bars(u32),
}

/// The settings a frame is played with.
#[derive(Clone, Copy, Debug)]
pub(super) struct Settings {
    /// How many phrases there are, from 1 to [`PHRASES`].
    pub phrases: usize,
    /// How many bars long each one is.
    pub bars: [f64; PHRASES],
    pub change_at: ChangeAt,
    pub keep_place: bool,
    pub stop_after: StopAfter,
    /// Frames a second.
    pub rate: f32,
}

impl Settings {
    /// 1 ms in frames: the longest gate that is a trigger, and how late an answer
    /// to a beat is still on it.
    fn trigger(&self) -> f64 {
        (f64::from(self.rate) * 0.001).floor()
    }

    /// How long a cable in Select has at a line, in frames: 0.2 ms, rounded up.
    fn wait(&self) -> u32 {
        (f64::from(self.rate) * 0.0002).ceil() as u32
    }

    /// How long `phrase` is, in quarter notes.
    fn length(&self, phrase: usize, now: &Now) -> f64 {
        self.bars[phrase] * now.bar
    }
}

/// What the inputs say on one frame. All but the gate and Select are triggers.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Heard {
    pub gate: Gate,
    pub reset: bool,
    pub previous: bool,
    pub next: bool,
    pub random: bool,
    /// The cable in Select. `None` with no cable.
    pub select: Option<f32>,
}

/// One frame of the sequencer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Step {
    /// What the player of the notes does. Places count from the anchor.
    pub play: Move,
    /// The phrase it plays.
    pub phrase: usize,
    /// How long that phrase is, in quarter notes.
    pub length: f64,
    /// Where in the phrase the music is, in quarter notes.
    pub place: f64,
    /// The phrase passes its beginning.
    pub start: bool,
    /// The tile ended by itself.
    pub done: bool,
}

/// What the sequencer is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    /// It is silent until Play rises or a reset comes.
    Idle,
    /// It starts where the music next moves, which can be this frame. The anchor
    /// goes there, or stays.
    Due { moves: bool },
    /// It goes on at the place where the music next is.
    Joins,
    /// It plays.
    Plays,
}

/// The phrase that is marked as next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mark {
    phrase: usize,
    /// Whether coming back to A by it ends a round (rule 14).
    counts: bool,
}

/// A line where a cable in Select still has time to answer (rule 10).
#[derive(Clone, Copy, Debug)]
struct Wait {
    /// How many frames are left.
    left: u32,
    line: f64,
    /// A loop ended on the line.
    ended: bool,
    /// The line is where a run starts.
    starts: bool,
}

/// Which phrase plays, and where.
#[derive(Clone, Debug)]
pub(super) struct Turns {
    count: Count,
    /// The count of the last frame.
    last: Now,
    run: Run,
    /// The count that stands for the start of bar 1 of a phrase.
    anchor: f64,
    phrase: usize,
    /// How long it was on the last frame.
    length: f64,
    /// The loop of the last frame, counted from the anchor.
    turn: f64,
    mark: Option<Mark>,
    /// The step of Select on the last frame.
    step: Option<usize>,
    /// How many phrases there were on the last frame.
    phrases: usize,
    wait: Option<Wait>,
    /// A trigger started the run.
    once: bool,
    /// How many frames ago Play rose, while its fall can still make it a trigger.
    rose: Option<u32>,
    /// Whether Play had a cable on the last frame.
    cabled: bool,
    /// Where the run began, for Stop after Bars.
    from: f64,
    /// The rounds that have ended, for Stop after Rounds.
    rounds: u32,
    /// The transport runs again under a cable in Bar phase, and the notes under the
    /// place have still to start (rule 8).
    returns: bool,
}

impl Turns {
    pub fn new() -> Self {
        Self {
            count: Count::default(),
            last: Now {
                bar: 4.0,
                beat: 1.0,
                ..Now::default()
            },
            run: Run::Idle,
            anchor: 0.0,
            phrase: 0,
            length: 0.0,
            turn: 0.0,
            mark: None,
            step: None,
            phrases: 1,
            wait: None,
            once: false,
            rose: None,
            // So the first frame with no cable starts it.
            cabled: true,
            from: 0.0,
            rounds: 0,
            returns: false,
        }
    }

    /// The phrase that plays, or played last.
    pub fn phrase(&self) -> usize {
        self.phrase
    }

    /// The phrase that is marked as next.
    fn marked(&self) -> Option<usize> {
        self.mark.map(|mark| mark.phrase)
    }

    /// Takes a press on the tile, before the next frame.
    pub fn press(&mut self, press: PhrasePress) {
        match press {
            PhrasePress::Phrase(phrase) => self.ask(phrase, false),
            PhrasePress::Previous => self.ask_previous(),
            PhrasePress::Next => self.ask_next(),
            PhrasePress::Removed(phrase) => self.remove(phrase),
        }
    }

    /// Phrase `gone` is taken out, and those after it move up. The one that plays
    /// goes on, and if it is the one that is gone, what comes in its place joins.
    fn remove(&mut self, gone: usize) {
        if self.phrases == 1 || gone >= self.phrases {
            return;
        }
        let moved = |phrase: usize| phrase - usize::from(phrase > gone);
        self.mark = (self.mark.filter(|mark| mark.phrase != gone)).map(|mark| Mark {
            phrase: moved(mark.phrase),
            ..mark
        });
        if self.phrase == gone {
            self.join_again();
        }
        self.phrase = moved(self.phrase);
    }

    /// What plays joins at its place on the next frame that the music moves, as
    /// after a jump. A run that waits to start still starts.
    fn join_again(&mut self) {
        if self.run == Run::Plays && self.wait.is_none_or(|wait| !wait.starts) {
            self.wait = None;
            self.run = Run::Joins;
        }
    }

    /// The marked phrase, and how long after the last frame it comes. It has a time
    /// only when it comes in this run.
    pub fn coming(&self, set: &Settings) -> Option<PhraseNext> {
        let mark = self.mark?;
        let now = &self.last;
        let plays = self.run == Run::Plays && now.moving && self.wait.is_none_or(|wait| !wait.starts);
        // How far the music goes from `place` to the next line, of lines `unit` apart.
        let to_line = |place: f64, unit: f64| {
            let past = place.rem_euclid(unit);
            if now.step < 0.0 { past } else { unit - past }
        };
        let loop_end = to_line(now.count - self.anchor, self.length.max(now.beat));
        let (line, unit) = match set.change_at {
            ChangeAt::LoopEnd => (loop_end, now.bar),
            ChangeAt::Bar => (to_line(now.count - now.base, now.bar), now.bar),
            ChangeAt::Beat | ChangeAt::Now => (to_line(now.count - now.base, now.beat), now.beat),
        };
        // Whether the run ends at that line or before it.
        let ends = match set.stop_after {
            StopAfter::Never => self.once && loop_end <= line + NEAR,
            StopAfter::Bars(bars) => {
                let left = f64::from(bars) * now.bar - (now.count - self.from).abs();
                left <= line + NEAR
            }
            StopAfter::Rounds(rounds) => mark.phrase == 0 && mark.counts && self.rounds + 1 >= rounds,
        };
        // On the line itself it is still to come.
        let units = (line / unit - NEAR).ceil().max(1.0) as u16;
        let wait = match set.change_at {
            _ if !plays || ends => PhraseWait::Unknown,
            ChangeAt::Beat => PhraseWait::Beats(units),
            ChangeAt::Now => PhraseWait::Unknown,
            ChangeAt::LoopEnd | ChangeAt::Bar => PhraseWait::Bars(units),
        };
        Some(PhraseNext {
            phrase: mark.phrase as u8,
            wait,
        })
    }

    /// Marks the phrase before the marked one, or before the one that plays.
    fn ask_previous(&mut self) {
        let from = self.marked().unwrap_or(self.phrase);
        self.ask((from + self.phrases - 1) % self.phrases, false);
    }

    /// Marks the phrase after the marked one, or after the one that plays.
    fn ask_next(&mut self) {
        let from = self.marked().unwrap_or(self.phrase);
        self.ask((from + 1) % self.phrases, true);
    }

    /// Frame `i` of a call. `phase` is the cable in Bar phase, if there is one,
    /// and `draw` gives a number from 0 up to 1 for Random.
    pub fn frame(
        &mut self,
        transport: &TransportInfo,
        i: usize,
        phase: Option<f32>,
        set: &Settings,
        heard: Heard,
        draw: impl FnOnce() -> f32,
    ) -> Step {
        let now = self.count.frame(transport, i, phase);
        let home = i == 0 && transport.was_reset();
        // With a cable the count does not go back, so bar 1 is this frame.
        let bar_one = if phase.is_some() { now.line(set.trigger()) } else { 0.0 };
        self.count_phrases(set, heard.select);
        if now.jumped {
            // The bars that were left are still left.
            let passed = (self.last.count - self.from) / self.last.bar;
            self.from = now.count - now.step - passed * now.bar;
        }
        self.hear(&now, home, bar_one, set, heard);
        self.requests(heard, draw);
        let step = if now.moving {
            let stops = self.last.runs && !now.runs;
            self.returns |= now.runs && !self.last.runs && self.run == Run::Plays;
            let step = self.play(&now, set, heard.select.is_some());
            self.follow_transport(step, stops, &now)
        } else {
            if self.run == Run::Plays {
                self.run = if self.wait.take().is_some_and(|wait| wait.starts) {
                    Run::Due { moves: false }
                } else {
                    Run::Joins
                };
            }
            self.silent(&now, set)
        };
        self.last = now;
        step
    }

    /// What a stop and a start of the transport do to the notes of `step`, while a
    /// cable in Bar phase plays on (rule 8): they end once at a stop, and at a start
    /// those under the place sound. With no cable the frames before are silent, and
    /// there is nothing left to do.
    fn follow_transport(&mut self, step: Step, stops: bool, now: &Now) -> Step {
        let to = now.count - self.anchor;
        let play = match step.play {
            Move::Silent => Move::Silent,
            _ if stops => Move::Cut { to },
            // They start at the end of the wait.
            Move::Wait { .. } => return step,
            Move::Go { .. } if self.returns => Move::Start {
                from: to,
                origin: Self::origin(to, now),
                to,
            },
            play => play,
        };
        self.returns = false;
        Step { play, ..step }
    }

    /// Takes a new number of phrases, which asks for nothing (rule 10).
    fn count_phrases(&mut self, set: &Settings, select: Option<f32>) {
        if self.phrases == set.phrases {
            return;
        }
        self.phrases = set.phrases;
        self.mark = self.mark.filter(|mark| mark.phrase < set.phrases);
        self.step = select.and_then(|select| self.step_of(select)).or(self.step);
        if self.phrase >= set.phrases {
            self.phrase = set.phrases - 1;
            self.join_again();
        }
    }

    /// The step that `select` is in, or nothing for a value that is no number.
    fn step_of(&self, select: f32) -> Option<usize> {
        let step = select.clamp(0.0, 1.0) * self.phrases as f32;
        select.is_finite().then(|| (step as usize).min(self.phrases - 1))
    }

    /// Takes the resets and the edges of Play, in that order (rules 2, 4, and
    /// 11). `home` is the transport's own reset, and `bar_one` where bar 1 then is.
    fn hear(&mut self, now: &Now, home: bool, bar_one: f64, set: &Settings, heard: Heard) {
        let gate = heard.gate;
        if !gate.cabled && self.cabled {
            self.anchor = 0.0;
            self.once = false;
            self.start(false);
        }
        self.cabled = gate.cabled;
        self.rose = self.rose.map(|frames| frames.saturating_add(1));
        let reset = home || heard.reset;
        if reset {
            if matches!(self.run, Run::Plays | Run::Joins) && !self.once {
                // A request while a gate plays is for the next line, and not for
                // the start, so the song starts the same each time.
                self.mark = None;
            }
            self.rose = None;
            self.once = false;
            self.anchor = if home { bar_one } else { now.line(set.trigger()) };
            self.start(!home);
            if !gate.high {
                self.run = Run::Idle;
            }
        }
        if gate.cabled && gate.rose {
            self.rose = Some(0);
            self.once = false;
            if !reset {
                self.start(!set.keep_place);
            }
        }
        if gate.cabled && gate.fell {
            if self
                .rose
                .take()
                .is_some_and(|frames| f64::from(frames) <= set.trigger())
            {
                self.once = true;
            } else {
                if self.run != Run::Idle {
                    // Only a request that comes while Play is low counts for the
                    // next Play, so a part sounds the same each time it comes back.
                    self.mark = None;
                }
                self.run = Run::Idle;
                self.wait = None;
            }
        }
    }

    /// Starts a run where the music next moves. `moves` puts the anchor there.
    fn start(&mut self, moves: bool) {
        self.run = Run::Due { moves };
        self.wait = None;
    }

    /// Takes the requests for the next phrase, in the order of rule 10.
    fn requests(&mut self, heard: Heard, draw: impl FnOnce() -> f32) {
        let count = self.phrases;
        if heard.previous {
            self.ask_previous();
        }
        if heard.next {
            self.ask_next();
        }
        if heard.random && count > 1 {
            let other = ((draw() * (count - 1) as f32) as usize).min(count - 2);
            self.ask(other + usize::from(other >= self.phrase), true);
        }
        let step = heard.select.and_then(|select| self.step_of(select));
        if let Some(step) = step.filter(|_| step != self.step) {
            self.ask(step, true);
        }
        // A value that is no number changes nothing. A cable taken out does.
        self.step = heard.select.and(step.or(self.step));
    }

    /// Marks `phrase`. To mark the one that plays takes the mark away.
    fn ask(&mut self, phrase: usize, counts: bool) {
        let starts = self.wait.is_some_and(|wait| wait.starts);
        let plays = matches!(self.run, Run::Plays | Run::Joins) && !starts;
        self.mark = (!plays || phrase != self.phrase).then_some(Mark { phrase, counts });
    }

    /// A frame on which the music moves.
    fn play(&mut self, now: &Now, set: &Settings, selects: bool) -> Step {
        if now.jumped {
            self.join_again();
        }
        match self.run {
            Run::Idle => self.silent(now, set),
            Run::Due { moves } => {
                let line = now.line(set.trigger());
                if moves {
                    self.anchor = line;
                }
                (self.from, self.rounds, self.run) = (line, 0, Run::Plays);
                if selects {
                    self.wait = Some(Wait {
                        left: set.wait(),
                        line,
                        ended: false,
                        starts: true,
                    });
                    return self.silent(now, set);
                }
                let phrase = self.mark.map_or(0, |mark| mark.phrase);
                self.enter(phrase, line, now, set)
            }
            Run::Joins => self.enter_kept(now, set),
            Run::Plays => self.go_on(now, set, selects),
        }
    }

    /// `phrase` plays from `line` on, at the place that the anchor gives.
    fn enter(&mut self, phrase: usize, line: f64, now: &Now, set: &Settings) -> Step {
        self.phrase = phrase;
        self.mark = None;
        self.join(line, now, set)
    }

    /// The same phrase goes on after a jump or a stop. The mark stays.
    fn enter_kept(&mut self, now: &Now, set: &Settings) -> Step {
        self.join(now.count, now, set)
    }

    /// Play goes on from `line`, where the notes around the place sound.
    fn join(&mut self, line: f64, now: &Now, set: &Settings) -> Step {
        self.run = Run::Plays;
        self.wait = None;
        self.length = set.length(self.phrase, now);
        let (from, to) = (line - self.anchor, now.count - self.anchor);
        self.turn = (to / self.length).floor();
        let past = from.rem_euclid(self.length);
        let origin = Self::origin(from, now);
        let start = past.min(self.length - past) <= now.step.abs() * 0.5 + 1.0e-6;
        self.step(Move::Start { from, origin, to }, now, start)
    }

    /// Where the first loop that plays begins, for a run that goes on at the place
    /// `from`: a whole loop came before only where the music is before the anchor.
    fn origin(from: f64, now: &Now) -> f64 {
        if from < -NEAR || now.step < 0.0 {
            f64::NEG_INFINITY
        } else {
            0.0
        }
    }

    /// A frame that follows the last one.
    fn go_on(&mut self, now: &Now, set: &Settings, selects: bool) -> Step {
        let to = now.count - self.anchor;
        if let Some(wait) = self.wait.filter(|wait| wait.starts) {
            if let Some(left) = wait.left.checked_sub(1).filter(|&left| left > 0) {
                self.wait = Some(Wait { left, ..wait });
                return self.silent(now, set);
            }
            return self.enter(self.step.unwrap_or(0), wait.line, now, set);
        }
        // By the length that the last frame had, so a new length on the line of an
        // end does not lose the end.
        let turn = (to / self.length).floor();
        let ended = (turn != self.turn).then(|| self.anchor + turn.max(self.turn) * self.length);
        self.turn = turn;
        let length = set.length(self.phrase, now);
        if length != self.length {
            let moved = to.rem_euclid(length) - to.rem_euclid(self.length);
            self.turn = (to / length).floor();
            self.length = length;
            if moved.abs() > NEAR {
                self.wait = None;
                return self.enter_kept(now, set);
            }
        }
        let over = match set.stop_after {
            StopAfter::Never => self.once && ended.is_some(),
            StopAfter::Rounds(_) => false,
            StopAfter::Bars(bars) => (now.count - self.from).abs() >= f64::from(bars) * now.bar,
        };
        if over {
            return self.finish(now);
        }
        if let Some(wait) = self.wait {
            let ended = wait.ended || ended.is_some();
            return match wait.left.saturating_sub(1) {
                0 => self.decide(wait.line, ended, now, set),
                left => {
                    self.wait = Some(Wait { left, ended, ..wait });
                    self.step(Move::Wait { to }, now, false)
                }
            };
        }
        let line = match set.change_at {
            ChangeAt::LoopEnd => ended,
            ChangeAt::Bar => now.passed(self.last.count, now.bar),
            ChangeAt::Beat => now.passed(self.last.count, now.beat),
            ChangeAt::Now => self.mark.map(|_| now.count),
        };
        match line {
            Some(line) if selects && set.change_at != ChangeAt::Now => {
                self.wait = Some(Wait {
                    left: set.wait(),
                    line,
                    ended: ended.is_some(),
                    starts: false,
                });
                self.step(Move::Wait { to }, now, false)
            }
            Some(line) => self.decide(line, ended.is_some(), now, set),
            None => self.pass(ended.is_some(), now, set),
        }
    }

    /// The marked phrase takes over at `line`, if there is one.
    fn decide(&mut self, line: f64, ended: bool, now: &Now, set: &Settings) -> Step {
        self.wait = None;
        let Some(mark) = self.mark else {
            return self.pass(ended, now, set);
        };
        if mark.phrase == 0 && mark.counts && self.round_ends(set) {
            return self.finish(now);
        }
        if !set.keep_place {
            self.anchor = line;
        }
        self.enter(mark.phrase, line, now, set)
    }

    /// The phrase plays on, into its next loop if one `ended`.
    fn pass(&mut self, ended: bool, now: &Now, set: &Settings) -> Step {
        if ended && self.phrases == 1 && self.round_ends(set) {
            return self.finish(now);
        }
        let to = now.count - self.anchor;
        self.step(Move::Go { to }, now, ended)
    }

    /// Counts a round, and says whether it was the last one.
    fn round_ends(&mut self, set: &Settings) -> bool {
        self.rounds = self.rounds.saturating_add(1);
        matches!(set.stop_after, StopAfter::Rounds(rounds) if self.rounds >= rounds)
    }

    /// The tile ends by itself. A mark that came while Play was low stays for the
    /// next Play.
    fn finish(&mut self, now: &Now) -> Step {
        if !self.once {
            self.mark = None;
        }
        self.run = Run::Idle;
        self.wait = None;
        Step {
            done: true,
            ..self.step(Move::Silent, now, false)
        }
    }

    /// A frame with no sound.
    fn silent(&mut self, now: &Now, set: &Settings) -> Step {
        self.length = set.length(self.phrase, now);
        let step = self.step(Move::Silent, now, false);
        let place = if self.run == Run::Joins { step.place } else { 0.0 };
        Step { place, ..step }
    }

    fn step(&self, play: Move, now: &Now, start: bool) -> Step {
        Step {
            play,
            phrase: self.phrase,
            length: self.length,
            place: (now.count - self.anchor).rem_euclid(self.length),
            start,
            done: false,
        }
    }
}

#[cfg(test)]
mod tests;
