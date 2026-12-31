//! The note sources that the shared check lets off, as a huge note may sound on until a
//! clean one takes its voice: each still needs its entry, and each recovers.

use super::*;

/// The modules of [`NOTE_SOURCES_HOLD`], each with the inputs its entry
/// excuses.
fn held_note_sources() -> impl Iterator<Item = (&'static ModuleDescriptor, Option<bool>)> {
    NOTE_SOURCES_HOLD.iter().map(|(id, busy)| {
        let descriptor = ALL
            .iter()
            .find(|descriptor| descriptor.id == *id)
            .unwrap_or_else(|| panic!("{id} is not a module"));
        (*descriptor, *busy)
    })
}

/// Every run an entry of [`NOTE_SOURCES_HOLD`] excuses.
fn held_runs() -> impl Iterator<Item = Run> {
    held_note_sources().flat_map(|(descriptor, busy)| {
        RUNS.into_iter()
            .filter(move |(_, run_busy)| busy.is_none_or(|busy| busy == *run_busy))
            .flat_map(move |(running, run_busy)| Run::each(descriptor, running, run_busy))
            .filter(|run| !run.is_silent())
    })
}

/// The runs of [`held_runs`] in part `part` ([`in_part`]) each fail the
/// bounded check with every input huge.
fn check_holds_needed(part: usize) {
    let mut unneeded = Vec::new();
    for run in in_part(held_runs(), part) {
        let id = run.descriptor.id;
        if failure(id, || run.harness().check_extreme_stays_bounded_all()).is_none() {
            let running = if run.running { "playing" } else { "stopped" };
            unneeded.push(format!("{id}, {}, {running}", run.what()));
        }
    }
    assert!(
        unneeded.is_empty(),
        "these runs return to a normal size with every input huge, so their entry is too wide:\n{}",
        unneeded.join("\n")
    );
}

in_parts!(
    /// Each note source in [`NOTE_SOURCES_HOLD`] still fails the bounded check
    /// with every input huge in every run its entry excuses, so the list cannot
    /// go stale or excuse more than it needs.
    every_note_source_hold_is_needed,
    check_holds_needed
);

/// Each note source in [`NOTE_SOURCES_BOUNDED_ON_BUSY`] still fails the
/// recovery check with every input huge in every run on busy inputs, and is
/// in [`NOTE_SOURCES_HOLD`], so a longer check sees it recover.
#[test]
fn every_bounded_note_source_is_needed() {
    let mut unneeded = Vec::new();
    for id in NOTE_SOURCES_BOUNDED_ON_BUSY {
        assert!(
            NOTE_SOURCES_HOLD.iter().any(|(held, _)| held == id),
            "{id} is not in NOTE_SOURCES_HOLD, so no check sees it recover"
        );
        let descriptor = ALL
            .iter()
            .find(|descriptor| descriptor.id == *id)
            .unwrap_or_else(|| panic!("{id} is not a module"));
        for running in [false, true] {
            for run in Run::each(descriptor, running, true)
                .into_iter()
                .filter(|run| !run.is_silent())
            {
                if failure(id, || run.harness().check_extreme_recovery_all()).is_none() {
                    unneeded.push(format!("{id}, {}, running {running}", run.what()));
                }
            }
        }
    }
    assert!(
        unneeded.is_empty(),
        "these runs recover with every input huge, so they need no entry:\n{}",
        unneeded.join("\n")
    );
}

/// Each input in [`FINITE_INPUTS`] still fails the bounded check in every
/// run on busy inputs, the runs it excuses, so the list cannot go stale; and
/// its module is in [`NOTE_SOURCES_HOLD`], so
/// [`every_note_source_recovers_after_clean_notes`] checks that it recovers.
#[test]
fn every_finite_input_is_needed() {
    let mut unneeded = Vec::new();
    for (input, _) in FINITE_INPUTS {
        let (descriptor, input) = (input.descriptor(), *input);
        let id = &descriptor.id;
        assert!(
            NOTE_SOURCES_HOLD.iter().any(|(held, _)| held == id),
            "{id} is in FINITE_INPUTS but not NOTE_SOURCES_HOLD, so no check sees it recover"
        );
        for running in [false, true] {
            if failure(id, || {
                harness(descriptor, running, true).check_extreme_stays_bounded_on(input)
            })
            .is_none()
            {
                unneeded.push(format!("{id} `{}`, running {running}", input.name()));
            }
        }
    }
    assert!(
        unneeded.is_empty(),
        "these inputs return to a normal size on busy inputs, so they need no entry:\n{}",
        unneeded.join("\n")
    );
}

/// How many periods of the busy signal [`note_source_recovers`] renders.
/// The busy gate rises once a period, so the source plays a clean note in
/// each after the huge one.
const NOTE_PERIODS: usize = 6;

/// The busy signal's period: one rise of its gate, in frames.
const BUSY_PERIOD: usize = EXTREME_RENDER / 2;

/// The busy signal, as `Signal::extreme_busy` makes it, on frame `frame`,
/// for the inputs that also take a huge value. The others, and every input of
/// the clean render, take `Signal::extreme_busy` itself, so if this copy
/// drifted from it, no render would match the clean one.
fn busy(frame: usize) -> f32 {
    0.75 * (frame as f64 * std::f64::consts::TAU * 2.0 / 48_000.0).sin() as f32
}

/// `run` on busy inputs, at one voice, rendered for [`NOTE_PERIODS`] with
/// `value` then `flipped` on the inputs `huge` over the shared check's window.
fn note_source_render(run: &Run, huge: &[InputKey], (value, flipped): (f32, f32)) -> kudelma_test::Render {
    let huge_window = move |frame: usize| match frame {
        f if (EXTREME_START..EXTREME_FLIP).contains(&f) => Some(value),
        f if (EXTREME_FLIP..EXTREME_START + EXTREME_FRAMES).contains(&f) => Some(flipped),
        _ => None,
    };
    let voices = run
        .descriptor
        .param_keys()
        .find(|key| key.name() == "voices")
        .expect("a note source has a voice count");
    let harness = run
        .descriptor
        .input_keys()
        .fold(Harness::new(run.descriptor), |h, port| {
            let signal = if huge.contains(&port) {
                Signal::from_fn(move |f| huge_window(f).unwrap_or(busy(f)))
            } else {
                Signal::extreme_busy()
            };
            h.input(port, signal)
        })
        .frames(NOTE_PERIODS * BUSY_PERIOD)
        .transport(TransportSettings {
            running: run.running,
            ..TransportSettings::default()
        })
        .param(voices, 1.0);
    match run.option {
        // A run of the voice count is the same run at one voice.
        Some((key, _)) if key == voices => harness,
        None => harness,
        Some((key, value)) => harness.param(key, value),
    }
    .render()
}

/// Panics unless `run` of a note source, at one voice with huge values on
/// the inputs `huge`, plays its last period of busy notes as a clean render
/// does: the huge note is gone once clean notes have taken its voice.
fn note_source_recovers(run: &Run, huge: &[InputKey]) {
    let names: Vec<&str> = huge.iter().map(|key| key.name()).collect();
    let clean = note_source_render(run, &[], (0.0, 0.0));
    let from = (NOTE_PERIODS - 1) * BUSY_PERIOD;
    let mut touched = false;
    for pair in [(f32::MAX, f32::MAX), (-f32::MAX, -f32::MAX), (f32::MAX, -f32::MAX)] {
        let render = note_source_render(run, huge, pair);
        for output in run.descriptor.output_keys() {
            let (a, b) = (render.voice_output(output, 0, 0), clean.voice_output(output, 0, 0));
            let peak = b.iter().fold(1.0f32, |peak, v| peak.max(v.abs()));
            touched |= (0..from).any(|f| (a[f] - b[f]).abs() > peak * 1e-3);
            if let Some(frame) = (from..a.len()).find(|&f| (a[f] - b[f]).abs() > peak * 1e-3) {
                panic!(
                    "{}, {}: after {:e} then {:e} on {names:?}, output `{}` is {} at frame {frame}, but {} on a clean render",
                    run.descriptor.id,
                    run.what(),
                    pair.0,
                    pair.1,
                    output.name(),
                    a[frame],
                    b[frame]
                );
            }
        }
    }
    // The huge values changed the notes, so the match at the end is a recovery.
    assert!(
        touched,
        "{}, {}: huge values on {names:?} change nothing",
        run.descriptor.id,
        run.what()
    );
}

/// The inputs of `descriptor` listed in [`FINITE_INPUTS`].
fn listed_inputs(descriptor: &'static ModuleDescriptor) -> impl Iterator<Item = InputKey> {
    (FINITE_INPUTS.iter())
        .map(|(input, _)| *input)
        .filter(move |input| input.is_of(descriptor))
}

/// Every case of [`every_note_source_recovers_after_clean_notes`]: each held
/// note source in each run on busy inputs, with every input huge at once, and
/// with each of its [`listed_inputs`] alone.
fn recovery_cases() -> impl Iterator<Item = (Run, Vec<InputKey>)> {
    held_note_sources().flat_map(|(descriptor, _)| {
        [false, true]
            .into_iter()
            .flat_map(move |running| Run::each(descriptor, running, true))
            .filter(|run| !run.is_silent())
            .flat_map(move |run| {
                std::iter::once(descriptor.input_keys().collect())
                    .chain(listed_inputs(descriptor).map(|input| vec![input]))
                    .map(move |huge| (run, huge))
            })
    })
}

in_parts!(
    /// Each note source the shared check lets off with finite outputs
    /// ([`NOTE_SOURCES_HOLD`], [`FINITE_INPUTS`]) still recovers: at one voice
    /// on busy inputs, once clean notes have followed the huge one, in every run
    /// of its choices, with every input huge at once and with each listed input
    /// alone. So the lists cannot hide a module that sticks. *Why split by case
    /// and not only by module:* Note Repeat alone took two thirds of the time.
    every_note_source_recovers_after_clean_notes,
    |part| {
        for (run, huge) in in_part(recovery_cases(), part) {
            note_source_recovers(&run, &huge);
        }
    }
);

/// The note source sweeps' parts together run every entry of
/// [`NOTE_SOURCES_HOLD`] in every run it is checked in, and every entry of
/// [`FINITE_INPUTS`] alone, each once.
#[test]
fn the_parts_hold_every_note_source_case() {
    let name = |run: &Run| format!("{}, {}, playing {}", run.descriptor.id, run.what(), run.running);
    assert_parts_hold_each_case_once(|| held_runs().map(|run| name(&run)));
    assert_parts_hold_each_case_once(|| {
        recovery_cases().map(|(run, huge)| {
            let huge: Vec<&str> = huge.iter().map(|key| key.name()).collect();
            format!("{}, {huge:?}", name(&run))
        })
    });
    for (id, busy) in NOTE_SOURCES_HOLD {
        let of = |run: &Run| run.descriptor.id == *id;
        let descriptor = held_note_sources().find(|(d, _)| d.id == *id).unwrap().0;
        let choices = settings(descriptor, |spec| spec.default).count();
        // Stopped and playing, on the inputs the entry names.
        let transports = if PLAYS_WITH_THE_SONG.contains(id) { 1 } else { 2 };
        let kinds = if busy.is_some() { transports } else { 2 * transports };
        assert_eq!(held_runs().filter(of).count(), kinds * choices, "{id}");
        // Stopped and playing, with every input huge and each listed one.
        let huge = 1 + listed_inputs(descriptor).count();
        let cases = recovery_cases().filter(|(run, _)| of(run)).count();
        assert_eq!(cases, transports * choices * huge, "{id}");
    }
    for (input, _) in FINITE_INPUTS {
        assert!(
            recovery_cases().any(|(_, huge)| huge == [*input]),
            "{} `{}` is never checked alone",
            input.descriptor().id,
            input.name()
        );
    }
}

/// A huge note on an output voice past the first is gone once a clean note
/// takes that voice again. With two output voices, each note takes the voice
/// free the longest (polyphony spec, rule 19): the clean note at frame 0
/// takes voice 0, the huge one at 200 voice 1, the clean one at 400 voice 0,
/// and the clean one at 600 voice 1 again. A voice not taken again may keep
/// its values (rule 24), so only the reused voice is checked.
#[test]
fn a_note_source_reusing_a_voice_drops_its_huge_note() {
    let clean = 0.1;
    use kudelma_core::{input, output, param};
    use kudelma_modules::note::{HOLD, STRUM};
    let sources = [
        (
            &STRUM,
            param!(STRUM, "voices"),
            input!(STRUM, "pitch"),
            input!(STRUM, "gate"),
            output!(STRUM, "pitch"),
            output!(STRUM, "gate"),
        ),
        (
            &HOLD,
            param!(HOLD, "voices"),
            input!(HOLD, "pitch"),
            input!(HOLD, "gate"),
            output!(HOLD, "pitch"),
            output!(HOLD, "gate"),
        ),
    ];
    for (descriptor, voices, pitch_in, gate_in, pitch_out, gate_out) in sources {
        let id = descriptor.id;
        for huge in [f32::MAX, -f32::MAX] {
            let render = Harness::new(descriptor)
                .frames(800)
                .param(voices, 2.0)
                .input(
                    pitch_in,
                    Signal::from_fn(move |f| if (200..300).contains(&f) { huge } else { clean }),
                )
                .input(gate_in, Signal::from_fn(|f| if f % 200 < 100 { 1.0 } else { 0.0 }))
                .render();
            let pitch = render.voice_output(pitch_out, 1, 0);
            assert_eq!(pitch[250], huge, "{id}: the huge note is on voice 1");
            assert_eq!(pitch[650], clean, "{id}: voice 1, taken again, plays the clean note");
            assert_eq!(
                render.voice_output(gate_out, 1, 0)[650],
                1.0,
                "{id}: voice 1 plays at 650"
            );
        }
    }
}
