//! Every built-in DSP module survives huge finite inputs (#552).
//!
//! Cables carry any `f32` and are never clipped (ADR-0007), so a feedback patch
//! can send very large values into a module. See
//! `Harness::check_extreme_recovery`.

use crate::common;

use common::transport_readers::plays_differently;
use common::{assert_parts_hold_each_case_once, dsp_modules, failure, in_part, in_parts, settings};
use kudelma_core::{InputKey, ModuleDescriptor, ParamKey, TransportSettings, input, output, param, param_index};
use kudelma_modules::{ALL, acoustic, distort, fx, gate, level, math, mix, note, osc, phase, seq, time, voice};
use kudelma_test::{EXTREME_FLIP, EXTREME_FRAMES, EXTREME_RENDER, EXTREME_START, Harness, Signal};

mod lists;
mod note_sources;
use lists::{
    ALL_INPUT_EXCEPTIONS, EXCEPTIONS, FINITE_INPUTS, FINITE_ONLY, HOLDS_UNTIL_NEXT_TRIGGER, NOTE_SOURCES_HOLD,
};

/// Inputs where a huge value rightly leaves a module different from a clean
/// render, and why: `(module, input, reason)`. The module must still stay finite
/// and return to a normal size. Every other input of the module gets the full
/// check, so a reason only excuses the input it is about.
/// Why an oscillator's `pitch` input cannot match a clean render (ADR-0042).
const OWN_PHASE_PITCH: &str = "A huge pitch runs the own phase at its fastest for a while, so the wave comes back at another point in its cycle, as a Phase Generator's output does.";

/// Why Clock Quantise cannot match a clean render on its event and reset
/// inputs, on busy inputs and on port defaults alike.
const QUANTISE_ORDER: &str = "A huge value is a real rising edge, and an event waits for the next grid point, up to a bar, which is longer than the settling time. With busy inputs it also moves the event before or after the reset, so the reset rightly drops a held event, or lets one through.";

/// Why a living system with a reset input differs after a huge one: a reset
/// puts its state back at the start, so it runs from another point in time.
const RESTARTS: &str = "A huge reset is a real rising edge, so the system really restarts, and runs on from its start at another moment than the clean render.";

/// Why Bounce differs after a huge drop: its drop gate is normalled to the
/// transport playing, so a huge value, or the gate's return after a huge
/// negative one, is a real rising edge.
const BOUNCE_DROPS: &str = "A huge drop, or the return of the playing gate after a huge negative one, is a real rising edge, so the ball really falls again and bounces until it rests.";

/// Why Pendulum differs after a huge release: its release gate is
/// normalled to the transport playing, so a huge value, or the gate's
/// return after a huge negative one, is a real rising edge, and a chaotic
/// swing started at another moment never meets the clean one again.
const PENDULUM_RELEASES: &str = "A huge release, or the return of the playing gate after a huge negative one, is a real rising edge, so the arms are let go again, and a chaotic swing started at another moment never meets the clean render again.";

/// Why a note source keeps a huge note: a huge gate is a real rising edge, so
/// a note really plays, with the values its source read at the rise (note
/// effects, rules for sources, rule 3), and its voice holds them after it ends
/// until its next note (polyphony spec, rule 24).
const NOTE_HOLDS: &str = "A huge gate is a real rising edge, so a note really plays, with the values read at its rise, and its released voice holds them until its next note (polyphony spec, rule 24).";

/// Note sources that only have to stay bounded with every input huge at
/// once, in the shared check's runs on busy inputs: the busy gate falls, the
/// last release ends the Arpeggiator's note, and the released voice holds the
/// huge values (polyphony spec, rule 24) until the next note, after the
/// check's window. [`every_note_source_recovers_after_clean_notes`] sees them
/// recover.
const NOTE_SOURCES_BOUNDED_ON_BUSY: &[&str] = &[note::ARPEGGIATOR.id];

/// Note sources the sweeps run with one voice. Of eight voices, the one that
/// had the huge note rightly holds its values until it is taken again
/// (polyphony spec, rule 24), which is long after the check's window. With
/// one, the next note must drop them.
const ONE_VOICE: [&str; 2] = [note::ARPEGGIATOR.id, voice::ASSIGN.id];

/// Modules in the lists that start no note while the transport is stopped,
/// whatever leads them (`docs/design/clock.md`, rule 12), so their entries
/// count only on a playing one.
const PLAYS_WITH_THE_SONG: [&str; 3] = [note::ARPEGGIATOR.id, gate::MARKOV.id, seq::NOTE_CYCLE.id];

/// Why Note Repeat keeps a huge value read at a rise.
const REPEAT_COPIES: &str = "Each copy takes the value its note had at its rise, and at the defaults the copies go on for a second, past the next edge.";

/// Why the Comb Filter keeps a huge peak: in Peaks its loop rings a guarded
/// peak down at the default 90% feedback (filters.md, rule 19).
const COMB_RINGS: &str = "A 300 dB peak recirculates in the comb's loop. The loop's soft limit writes it below 8, and at the default 90% feedback and 220 Hz it falls about 0.9 dB per period, so it still rings when the settling time ends. In Notches the line has no feedback, and the run recovers.";

/// Why the Quarter-Cycle Pair keeps a huge peak: its lowest all-pass poles lie near
/// 1, so its band reaches down to `1.04e-4 f_s` (filters.md, rule 42).
const HILBERT_RINGS: &str = "A huge peak, held at +60 dB as it enters, rings down through the all-pass chains. Their lowest poles, at about 0.9997 so that the 90 degrees reach 5 Hz at 48 kHz, lose about 0.0023 dB a sample, so the peak needs about 1.1 s to fall away, past the settling time. The chains are linear, and the tail falls at that rate to exact zeros.";

/// Why the Delay keeps a huge peak: at its turned-up feedback of 100% the loop
/// holds what it is given (delay-effect.md, rule 14).
const DELAY_HOLDS: &str = "A huge input is a real peak. The soft limit writes it below 2, and the loop rightly keeps its echoes past the end of the check: they fall slowly at the default 40% feedback and 375 ms, and hold at 100%.";

/// Why the Simple Delay keeps a huge peak in Notes: its default note is longer
/// than the check's settling time (delay.md, rule 13).
const LINE_NOTE_HOLDS: &str = "A huge input is a real peak, and a delay line rightly plays it back one delay time later. In Notes the default 1/8 dotted is 375 ms at 120 BPM, past the end of the settling time. In Seconds the default 200 ms is not, and the run recovers.";

/// Why the Reverb keeps a huge peak: its network rings for the decay time, so
/// a guarded peak is still sounding when the check ends (reverb.md, rule 16).
const REVERB_HOLDS: &str = "A huge input is a real peak. The guard holds it to a finite level, the soft limit writes it below 2, and the tail rightly rings past the end of the check at the default 2.8 s decay.";

/// The rate in Hz the check runs Coupled Phases at. The check compares a phase
/// output by its speed, so a restart shows only where a phase wraps, or the
/// pull moves it, inside the compared span of about 0.24 s. At the default
/// 1 Hz that happens for some seeds and not others, so whether its RESTARTS
/// exception is needed would depend on the seed. At 8 Hz every phase wraps
/// about twice in the span, and a restart shows at every seed.
const COUPLED_RATE: f32 = 8.0;

/// [`harness`] for the run of one huge input, `port`. String Section's
/// velocity run has Wander at 0. A huge velocity draws the bow at full speed,
/// so the bow stands elsewhere after it, as the BOW_MOVES_ON exception says.
/// With the players' slow drift on, how far the output is from the clean run
/// after it is down to chance: it measured half the limit, so the case passed
/// by luck, and any later change could tip it over. Every other input, and the
/// all-input runs, still meet the huge values with the drift on.
///
/// The Additive's `phase` run has Drift at 0. The partials drift by a share of
/// each step of the phase, so other steps during a huge value rightly leave
/// them elsewhere, as DRIFT_MOVES_ON in the osc list says. At 0 the wave
/// after it must be the clean one again.
fn harness_on(descriptor: &'static ModuleDescriptor, port: InputKey, running: bool, busy: bool) -> Harness {
    let harness = harness(descriptor, running, busy);
    if port == input!(acoustic::STRING_SECTION, "velocity") {
        harness.param(param!(acoustic::STRING_SECTION, "wander"), 0.0)
    } else if port == input!(osc::ADDITIVE, "phase") {
        harness.param(param!(osc::ADDITIVE, "drift"), 0.0)
    } else {
        harness
    }
}

/// True for an input that swings a delay time up to nearly a second, which
/// rightly keeps the huge value in the line past the end of the check.
fn sets_delay_time(port: InputKey) -> bool {
    port == input!(time::DELAY, "time") || port == input!(time::ALLPASS, "time")
}

/// The inputs a run uses, as [`AllInputException`] names them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Inputs {
    /// Port defaults and a busy signal.
    Any,
    /// Port defaults only.
    Default,
    /// A busy signal on every input only.
    Busy,
    /// Port defaults with the transport playing only: a module whose own
    /// steps run only while it plays.
    DefaultPlaying,
    /// Port defaults and a busy signal, with the transport playing only.
    Playing,
}

/// The runs in which a note source of [`NOTE_SOURCES_HOLD`] keeps a huge note.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Held {
    /// Every run.
    Always,
    /// Runs on port defaults, where no later note comes.
    OnDefaults,
    /// As `OnDefaults`, and each run in a mode with several voices, where a
    /// later note takes another voice.
    UntilTaken,
}

impl Held {
    /// True when the huge note stays in `run`.
    fn covers(self, run: &Run) -> bool {
        match self {
            Held::Always => true,
            Held::OnDefaults => !run.busy,
            Held::UntilTaken => !run.busy || !run.has_one_voice(),
        }
    }
}

/// One run of [`check_all_at_once`]: a module, its inputs, and the one choice
/// parameter moved off its default, if any.
#[derive(Clone, Copy)]
struct Run {
    descriptor: &'static ModuleDescriptor,
    running: bool,
    busy: bool,
    option: Option<(ParamKey, f32)>,
}

impl Run {
    /// Every all-input run of `descriptor` on `running` and `busy`.
    fn each(descriptor: &'static ModuleDescriptor, running: bool, busy: bool) -> Vec<Self> {
        let run = |option| Self {
            descriptor,
            running,
            busy,
            option,
        };
        settings(descriptor, |spec| spec.default).map(run).collect()
    }

    /// The harness this run checks.
    fn harness(&self) -> Harness {
        let harness = harness(self.descriptor, self.running, self.busy);
        match self.option {
            Some((name, value)) => harness.param(name, value),
            None => harness,
        }
    }

    /// The value the choice parameter `key` has in this run. A run that moves
    /// another parameter has `key` at its default.
    fn value_of(&self, key: ParamKey) -> f32 {
        match self.option {
            Some((moved, value)) if moved == key => value,
            _ => key.spec().default,
        }
    }

    /// True when this run's Mode gives the module one voice.
    fn has_one_voice(&self) -> bool {
        (self.descriptor.param_keys()).any(|key| {
            let (spec, value) = (key.spec(), self.value_of(key));
            (spec.options.voices).is_some_and(|count| count.voices(spec, value) == 1)
        })
    }

    /// True when this run only has to stay finite ([`NOTE_SOURCES_HOLD`],
    /// [`HOLDS_UNTIL_NEXT_TRIGGER`]).
    fn holds(&self) -> bool {
        !self.is_silent()
            && NOTE_SOURCES_HOLD
                .iter()
                .any(|(id, held)| *id == self.descriptor.id && held.covers(self))
            || !self.busy && HOLDS_UNTIL_NEXT_TRIGGER.iter().any(|entry| self.held_by(entry))
    }

    /// True on a stopped transport for a module that plays only with the song
    /// ([`PLAYS_WITH_THE_SONG`]). It has no note then, so a huge value leaves
    /// nothing behind, and no list excuses it.
    fn is_silent(&self) -> bool {
        !self.running && PLAYS_WITH_THE_SONG.contains(&self.descriptor.id)
    }

    /// True when `entry` of [`HOLDS_UNTIL_NEXT_TRIGGER`] names this run's
    /// module and setting.
    fn held_by(&self, (id, setting): &(&str, Option<(ParamKey, f32)>)) -> bool {
        *id == self.descriptor.id && setting.is_none_or(|(name, value)| self.value_of(name) == value)
    }

    /// The run, for a failure message.
    fn what(&self) -> String {
        let inputs = if self.busy { "busy inputs" } else { "default inputs" };
        match self.option {
            Some((key, value)) => format!("{inputs}, {} = {value}", key.name()),
            None => format!("{inputs}, defaults"),
        }
    }
}

/// Runs where every input being huge at once rightly leaves a module different
/// from a clean render.
#[derive(Clone, Copy)]
struct AllInputException {
    /// The module's ID.
    module: &'static str,
    /// The inputs of the runs it excuses.
    inputs: Inputs,
    /// The settings a run must have to be excused, each a `(choice parameter,
    /// value)`. A run moves one parameter, and the others have their defaults.
    /// Empty is any setting.
    settings: &'static [(ParamKey, f32)],
    /// Why the module rightly differs there.
    reason: &'static str,
}

impl AllInputException {
    /// True if this entry excuses `run`.
    fn excuses(&self, run: &Run) -> bool {
        self.module == run.descriptor.id
            && !run.is_silent()
            && match self.inputs {
                Inputs::Any => true,
                Inputs::Default => !run.busy,
                Inputs::Busy => run.busy,
                Inputs::DefaultPlaying => !run.busy && run.running,
                Inputs::Playing => run.running,
            }
            && self.settings.iter().all(|(name, value)| run.value_of(*name) == *value)
    }
}

/// Why Drive still differs after a huge peak: its Low cut rings the peak down,
/// and the drive gain lifts the tail into the curve.
const DRIVE_LOW_CUT: &str = "A 300 dB peak rings down through Low cut, a 12 dB/octave high-pass at the 30 Hz default, whose tail decays as e^(-133 t): about 0.06 is left 0.28 s later, and the drive gain lifts that tail into the curve, too slow for the settling time. A linear filter's tail of that size passes; a curve after it makes the tail audible.";

/// Why the State Machine differs after a huge event: the move is real.
const STATE_MACHINE_MOVES: &str = "A huge event is a real rising edge, after the reset on its frame, so the machine really moves to another state and stays there with no later event. A move to Stay, to State 1, or to a state above the four in use leaves it in State 1. Busy inputs recover only because the events and the reset get the same wave.";

/// Why Dynamics still turns down after a huge peak, in its modes that do so.
const FOLLOWER_RELEASE: &str = "A huge input is a real peak, held at +24 dB. The level falls from it at the release, 0.15 s by default, which takes longer than the settling time.";
const FUNCTION_SLEW: &str = "A huge input is a real target. While nothing runs the output slews toward it at 1 per fall time, 0.2 s by default, so it climbs during the hold and comes back down more slowly than the settling time.";
/// Why Glide keeps a way back from a huge pitch.
const GLIDE_SLIDES: &str = "A huge pitch is a new note, and so is the return from it. The slide back starts at most 20 octaves away and takes Time, 0.3 s by default, or longer in Same speed, which is longer than the settling time.";
const DYNAMICS_RELEASE: &str = "A huge input is a real peak, read at the detector's +24 dB ceiling. Its release from there takes longer than the settling time.";

/// True if [`ALL_INPUT_EXCEPTIONS`] excuses `run`.
fn all_input_excused(run: &Run) -> bool {
    ALL_INPUT_EXCEPTIONS.iter().any(|entry| entry.excuses(run))
}

/// A harness for `descriptor`, on a transport that plays if `running`, with the
/// check's slow signal on every input if `busy`.
fn harness(descriptor: &'static ModuleDescriptor, running: bool, busy: bool) -> Harness {
    let harness = Harness::new(descriptor)
        .frames(EXTREME_RENDER)
        .transport(TransportSettings {
            running,
            ..TransportSettings::default()
        });
    let harness = if descriptor.id == phase::COUPLED.id {
        harness.param(param!(phase::COUPLED, "rate"), COUPLED_RATE)
    } else if ONE_VOICE.contains(&descriptor.id) {
        harness.output_voices(1)
    } else {
        harness
    };
    descriptor
        .input_keys()
        .filter(|port| busy && !sets_delay_time(*port))
        .fold(harness, |h, port| h.input(port, Signal::extreme_busy()))
}

/// `harness` with its continuous parameters at their maximum. Whole-number and
/// choice parameters keep their defaults: a mute at its maximum would silence the
/// input under test, and modes have their own run.
fn turned_up(descriptor: &'static ModuleDescriptor, harness: Harness) -> Harness {
    descriptor
        .param_keys()
        .filter(|key| !key.spec().options.integer)
        .fold(harness, |h, key| h.param(key, key.spec().max))
}

/// True when `descriptor` is in [`FINITE_ONLY`].
fn finite_only(descriptor: &ModuleDescriptor) -> bool {
    FINITE_ONLY.iter().any(|(input, _)| input.is_of(descriptor))
}

/// The DSP modules. On a playing transport, only those that can play
/// otherwise there, on a busy signal if `busy`: any other renders as it does
/// in the stopped sweep (module-test-harness.md, "Playing runs").
fn playing_modules(running: bool, busy: bool) -> impl Iterator<Item = &'static ModuleDescriptor> {
    dsp_modules().filter(move |descriptor| !running || plays_differently(descriptor, busy))
}

/// Every input of every DSP module in part `part` ([`in_part`]), on
/// `running` and `busy`, where a playing run takes only the modules that
/// follow the transport ([`playing_modules`]): one in [`FINITE_INPUTS`] stays finite, one with an
/// exception stays bounded, and any other recovers. Panics with all that fail, not only the first.
fn check_all(part: usize, running: bool, busy: bool) {
    let mut failed = Vec::new();
    for descriptor in in_part(playing_modules(running, busy), part) {
        let harness = harness(descriptor, running, busy);
        if finite_only(descriptor) {
            failed.extend(failure(descriptor.id, || harness.check_extreme_finite()));
            continue;
        }
        let finite = |port: InputKey| busy && FINITE_INPUTS.iter().any(|(input, _)| *input == port);
        if descriptor.input_keys().any(finite) {
            // The harness has no finite check for one input, so every input
            // takes it, which those that recover pass too.
            failed.extend(failure(descriptor.id, || harness.check_extreme_finite()));
        }
        for port in descriptor.input_keys().filter(|port| !finite(*port)) {
            let excused = EXCEPTIONS.iter().any(|(input, _)| *input == port);
            let harness = harness_on(descriptor, port, running, busy);
            failed.extend(if excused {
                failure(descriptor.id, || harness.check_extreme_stays_bounded_on(port))
            } else {
                failure(descriptor.id, || harness.check_extreme_recovery_on(port))
            });
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

in_parts!(
    /// Each input on its port default, on a stopped transport.
    every_module_survives_with_default_inputs_when_stopped,
    |part| check_all(part, false, false)
);

in_parts!(
    /// Each input on its port default, on a playing transport.
    every_module_survives_with_default_inputs_when_playing,
    |part| check_all(part, true, false)
);

in_parts!(
    /// Each input on a busy signal, on a stopped transport.
    every_module_survives_with_busy_inputs_when_stopped,
    |part| check_all(part, false, true)
);

in_parts!(
    /// Each input on a busy signal, on a playing transport.
    every_module_survives_with_busy_inputs_when_playing,
    |part| check_all(part, true, true)
);

/// Every input of a DSP module ([`playing_modules`]) takes the huge value
/// together, on `running` and `busy`, at the defaults and in each option of each
/// choice parameter, for the runs of part `part` ([`in_part`]). An excused run stays bounded, and any
/// other recovers. Panics with all that fail.
fn check_all_at_once(part: usize, running: bool, busy: bool) {
    let mut failed = Vec::new();
    let runs = playing_modules(running, busy).flat_map(|descriptor| {
        let runs = Run::each(descriptor, running, busy).into_iter();
        runs.map(move |run| (descriptor, run))
    });
    for (descriptor, run) in in_part(runs, part) {
        let message = failure(descriptor.id, || {
            if run.holds() || finite_only(descriptor) {
                run.harness().check_extreme_finite_all();
            } else if all_input_excused(&run) || run.busy && NOTE_SOURCES_BOUNDED_ON_BUSY.contains(&descriptor.id) {
                run.harness().check_extreme_stays_bounded_all();
            } else {
                run.harness().check_extreme_recovery_all();
            }
        });
        failed.extend(message.map(|message| format!("{}: {message}", run.what())));
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

in_parts!(
    /// Every input at once on its port default's run, on a stopped transport.
    every_module_survives_every_input_huge_with_default_inputs_when_stopped,
    |part| check_all_at_once(part, false, false)
);

in_parts!(
    /// Every input at once on its port default's run, on a playing transport.
    every_module_survives_every_input_huge_with_default_inputs_when_playing,
    |part| check_all_at_once(part, true, false)
);

in_parts!(
    /// Every input at once on a busy signal, on a stopped transport.
    every_module_survives_every_input_huge_with_busy_inputs_when_stopped,
    |part| check_all_at_once(part, false, true)
);

in_parts!(
    /// Every input at once on a busy signal, on a playing transport.
    every_module_survives_every_input_huge_with_busy_inputs_when_playing,
    |part| check_all_at_once(part, true, true)
);

/// Each module in part `part` ([`in_part`]) on `busy` with its continuous
/// parameters at their maximum stays finite, each input in turn and every
/// input at once. A gain above 1 overflows on one huge input. Panics with all
/// that fail.
fn check_turned_up(part: usize, busy: bool) {
    let mut failed = Vec::new();
    for descriptor in in_part(dsp_modules(), part) {
        let harness = turned_up(descriptor, harness(descriptor, true, busy));
        failed.extend(failure(descriptor.id, || harness.check_extreme_finite()));
        failed.extend(failure(descriptor.id, || harness.check_extreme_finite_all()));
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

in_parts!(
    /// Parameters at their maximum, with inputs on their port defaults.
    every_module_stays_finite_turned_up_with_default_inputs,
    |part| check_turned_up(part, false)
);

in_parts!(
    /// Parameters at their maximum, with inputs on a busy signal.
    every_module_stays_finite_turned_up_with_busy_inputs,
    |part| check_turned_up(part, true)
);

/// The stopped and playing, default and busy runs of the check.
const RUNS: [(bool, bool); 4] = [(false, false), (false, true), (true, false), (true, true)];

/// The entries of [`ALL_INPUT_EXCEPTIONS`] in part `part` ([`in_part`]):
/// every run each excuses fails the full check.
fn check_exceptions_needed(part: usize) {
    let mut unneeded = Vec::new();
    let mut runs = Vec::new();
    for entry in ALL_INPUT_EXCEPTIONS {
        let descriptor = ALL
            .iter()
            .find(|descriptor| descriptor.id == entry.module)
            .unwrap_or_else(|| panic!("{} is not a module", entry.module));
        let excused: Vec<Run> = RUNS
            .into_iter()
            .filter(|&(running, busy)| !running || plays_differently(descriptor, busy))
            .flat_map(|(running, busy)| Run::each(descriptor, running, busy))
            .filter(|run| !run.holds() && entry.excuses(run))
            .collect();
        assert!(!excused.is_empty(), "{} excuses no run: {}", entry.module, entry.reason);
        runs.extend(excused.into_iter().map(|run| (entry, run)));
    }
    for (entry, run) in in_part(runs.into_iter(), part) {
        if failure(entry.module, || run.harness().check_extreme_recovery_all()).is_none() {
            unneeded.push(format!(
                "{}: {} passes the full check with every input huge, so it needs no exception ({})",
                entry.module,
                run.what(),
                entry.reason
            ));
        }
    }
    assert!(unneeded.is_empty(), "{}", unneeded.join("\n"));
}

in_parts!(
    /// Every run an all-input exception excuses fails the full check, so the table
    /// cannot go stale, or cover a run that passes, and hide a later bug. Runs of a
    /// module in [`HOLDS_UNTIL_NEXT_TRIGGER`] on port defaults take another check, so
    /// they do not count.
    every_all_input_exception_is_needed,
    check_exceptions_needed
);

/// Each module that keeps the huge value on port defaults still does, in
/// every run its entry names, so [`HOLDS_UNTIL_NEXT_TRIGGER`] cannot go
/// stale.
#[test]
fn every_held_value_exception_is_needed() {
    for entry in HOLDS_UNTIL_NEXT_TRIGGER {
        let id = entry.0;
        let descriptor = ALL
            .iter()
            .find(|descriptor| descriptor.id == id)
            .unwrap_or_else(|| panic!("{id} is not a module"));
        let held: Vec<Run> = [false, true]
            .into_iter()
            .flat_map(|running| Run::each(descriptor, running, false))
            .filter(|run| run.held_by(entry))
            .collect();
        assert!(!held.is_empty(), "{id} holds in no run");
        for run in held {
            assert!(
                failure(id, || run.harness().check_extreme_stays_bounded_all()).is_some(),
                "{id}, {}: returns to a normal size with every input huge, so it needs no exception",
                run.what()
            );
        }
    }
}

/// Each exception of part `part` is still needed for its own input.
fn check_input_exceptions(part: usize) {
    for (input, _) in in_part(EXCEPTIONS.iter(), part) {
        let (descriptor, input) = (input.descriptor(), *input);
        let id = descriptor.id;
        let needed = [(false, false), (false, true), (true, false), (true, true)]
            .into_iter()
            .any(|(running, busy)| {
                failure(id, || {
                    harness_on(descriptor, input, running, busy).check_extreme_recovery_on(input)
                })
                .is_some()
            });
        assert!(
            needed,
            "{id} `{}` passes the full check, so it needs no exception",
            input.name()
        );
    }
}

in_parts!(
    /// Each exception is still needed, so the table cannot go stale and hide a later
    /// bug.
    every_exception_is_needed,
    check_input_exceptions
);

/// The last frame of output `out` of `harness`, past any start-up.
fn last(harness: Harness, out: kudelma_core::OutputKey) -> f32 {
    *harness.render().output(out).last().expect("the render has frames")
}

/// Multiply holds a product that overflows at the largest finite value,
/// keeping its sign (ADR-0037).
#[test]
fn multiply_holds_a_product_that_overflows() {
    let product = |b: f32| {
        Harness::new(&math::MUL)
            .frames(8)
            .input(input!(math::MUL, "a"), Signal::constant(f32::MAX))
            .input(input!(math::MUL, "b"), Signal::constant(b))
    };
    assert_eq!(last(product(f32::MAX), output!(math::MUL, "out")), f32::MAX);
    assert_eq!(last(product(-f32::MAX), output!(math::MUL, "out")), -f32::MAX);
    assert_eq!(last(product(0.0), output!(math::MUL, "out")), 0.0);
}

/// Depth and Offset holds a result that overflows at its widest depth, keeping its
/// sign, and a depth of 0 with an offset gives the offset, not NaN
/// (ADR-0037, ADR-0072).
#[test]
fn scale_holds_a_result_that_overflows() {
    let huge = |depth: f32, offset: f32| {
        Harness::new(&level::SCALE)
            .frames(8)
            .param(param!(level::SCALE, "depth"), depth)
            .param(param!(level::SCALE, "offset"), offset)
            .input(input!(level::SCALE, "in"), Signal::constant(f32::MAX))
    };
    assert_eq!(last(huge(10.0, 0.0), output!(level::SCALE, "out")), f32::MAX);
    assert_eq!(last(huge(-10.0, 0.0), output!(level::SCALE, "out")), -f32::MAX);
    assert_eq!(last(huge(0.0, 0.5), output!(level::SCALE, "out")), 0.5);
}

/// The overflow rule keeps the sign.
#[test]
fn a_held_overflow_keeps_its_sign() {
    let huge = Signal::constant;
    let mul = Harness::new(&math::MUL)
        .frames(8)
        .input(input!(math::MUL, "a"), huge(f32::MAX))
        .input(input!(math::MUL, "b"), huge(-f32::MAX));
    assert_eq!(last(mul, output!(math::MUL, "out")), -f32::MAX);
    let add = Harness::new(&math::ADD)
        .frames(8)
        .input(input!(math::ADD, "a"), huge(-f32::MAX))
        .input(input!(math::ADD, "b"), huge(-f32::MAX));
    assert_eq!(last(add, output!(math::ADD, "out")), -f32::MAX);
    let sub = Harness::new(&math::SUB)
        .frames(8)
        .input(input!(math::SUB, "a"), huge(f32::MAX))
        .input(input!(math::SUB, "b"), huge(-f32::MAX));
    assert_eq!(last(sub, output!(math::SUB, "out")), f32::MAX);
    let fade = Harness::new(&mix::CROSSFADE)
        .frames(8)
        .input(input!(mix::CROSSFADE, "a"), huge(-f32::MAX))
        .input(input!(mix::CROSSFADE, "b"), huge(-f32::MAX));
    assert_eq!(last(fade, output!(mix::CROSSFADE, "out")), -f32::MAX);
}

/// A muted Mixer input with its level turned up gives 0, not NaN: the level
/// overflows it first, and infinity times a mute of 0 is NaN.
#[test]
fn a_muted_mixer_input_stays_silent_at_a_huge_level() {
    let mixer = Harness::new(&mix::MIXER)
        .frames(8)
        .param(param!(mix::MIXER, "level1"), 2.0)
        .param(param!(mix::MIXER, "mute1"), 1.0)
        .input(input!(mix::MIXER, "in1"), Signal::constant(f32::MAX));
    assert_eq!(last(mixer, output!(mix::MIXER, "out")), 0.0);
}

/// Amplifier holds a huge input at its top gain, above 1, and its gain of 0
/// is silence.
#[test]
fn the_amplifier_holds_an_overflow() {
    let amp = |gain: f32| {
        Harness::new(&level::AMP)
            .frames(8)
            .param(param!(level::AMP, "gain"), gain)
            .input(input!(level::AMP, "in"), Signal::constant(f32::MAX))
    };
    assert_eq!(last(amp(2.0), output!(level::AMP, "out")), f32::MAX);
    assert_eq!(last(amp(0.0), output!(level::AMP, "out")), 0.0);
}

/// The rule is about finite inputs only: an infinite input still passes through,
/// as a cable may carry it (ADR-0007).
#[test]
fn a_non_finite_input_still_passes_through() {
    let infinity = || Signal::constant(f32::INFINITY);
    assert_eq!(
        last(
            Harness::new(&math::MUL)
                .frames(8)
                .input(input!(math::MUL, "a"), infinity())
                .input(input!(math::MUL, "b"), Signal::constant(2.0)),
            output!(math::MUL, "out")
        ),
        f32::INFINITY
    );
    assert_eq!(
        last(
            Harness::new(&math::ADD)
                .frames(8)
                .input(input!(math::ADD, "a"), infinity()),
            output!(math::ADD, "out")
        ),
        f32::INFINITY
    );
    assert_eq!(
        last(
            Harness::new(&math::SUB)
                .frames(8)
                .input(input!(math::SUB, "a"), infinity()),
            output!(math::SUB, "out")
        ),
        f32::INFINITY
    );
    assert_eq!(
        last(
            Harness::new(&mix::MIXER)
                .frames(8)
                .input(input!(mix::MIXER, "in1"), infinity()),
            output!(mix::MIXER, "out")
        ),
        f32::INFINITY
    );
    assert_eq!(
        last(
            Harness::new(&level::SCALE)
                .frames(8)
                .input(input!(level::SCALE, "in"), infinity()),
            output!(level::SCALE, "out")
        ),
        f32::INFINITY,
        "Depth and Offset at depth 1"
    );
}

/// The proof behind Spring's all-input exception: at its shortest decay,
/// 0.1 s, Spring's tail dies within the check, so a huge value on every
/// input at once leaves it as a clean render does, on a stopped and on a
/// playing transport. If Spring ever held a value for good, this fails.
#[test]
fn spring_recovers_at_its_shortest_decay() {
    let reverb = &fx::reverb::REVERB;
    let decay = reverb.params[param_index!(fx::reverb::REVERB, "decay")].min;
    assert_eq!(decay, 0.1);
    for running in [false, true] {
        harness(reverb, running, false)
            .param(param!(fx::reverb::REVERB, "mode"), 4.0)
            .param(param!(fx::reverb::REVERB, "decay"), decay)
            .check_extreme_recovery_all();
    }
}

/// With Low cut at its top, 1 kHz, its tail dies within the check, so a
/// huge value on Drive's input leaves it as a clean render does, in every
/// mode, on busy and default inputs. This backs the Low cut reason of its
/// exception: if Drive held a value for good, this fails.
#[test]
fn drive_recovers_with_low_cut_at_its_top() {
    let drive = &distort::drive::DRIVE;
    let lowcut = drive.params[param_index!(distort::drive::DRIVE, "low_cut")].max;
    assert_eq!(lowcut, 1_000.0);
    for mode in 0..6 {
        for busy in [false, true] {
            harness(drive, true, busy)
                .param(param!(distort::drive::DRIVE, "mode"), mode as f32)
                .param(param!(distort::drive::DRIVE, "low_cut"), lowcut)
                .check_extreme_recovery_all();
        }
    }
}

/// Each [`FINITE_ONLY`] entry names a module with that one input, and the
/// module still fails to come back to a normal size within the window, so
/// the entry is needed.
#[test]
fn every_finite_only_entry_is_needed() {
    for &(input, _) in FINITE_ONLY {
        let descriptor = input.descriptor();
        let inputs: Vec<InputKey> = descriptor.input_keys().collect();
        assert_eq!(
            inputs,
            [input],
            "{}: an entry names a module with that one input",
            descriptor.id
        );
        let harness = harness(descriptor, false, false);
        assert!(
            failure(descriptor.id, || harness.check_extreme_stays_bounded_on(input)).is_some(),
            "{}: comes back within the window, so it needs no entry",
            descriptor.id
        );
    }
}

/// The Additive's all-input exception on busy inputs is for its Drift alone:
/// with Drift at 0 it comes back to the clean render after every input was
/// huge at once.
#[test]
fn the_additive_recovers_on_busy_inputs_with_no_drift() {
    harness(&osc::ADDITIVE, false, true)
        .param(param!(osc::ADDITIVE, "drift"), 0.0)
        .check_extreme_recovery_all();
}
