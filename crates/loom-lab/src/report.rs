//! Measures instruments and sounds, and says what changed between two reports
//! (`docs/design/instrument-lab.md`, The command).

use crate::instrument::{CONTROLS, Entry, catalogue};
use crate::player::{LIMIT, Player};
use crate::scene::Scene;
use crate::sound::{or_dash, peak};
use loom_analysis::tone::{self, cents};
use serde::{Deserialize, Serialize};
use std::fmt::Write;

/// The sample rate of every report.
pub const RATE: f32 = 48_000.0;

/// The numbers of copies whose cost is measured.
pub const COPIES: [usize; 4] = [1, 4, 16, 64];

/// How long the controls move at random, in seconds.
pub const RANDOM_SECONDS: f64 = 20.0;

/// How long each tuning note is held, in seconds.
const NOTE_SECONDS: f64 = 1.5;

/// The pitch of one note.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tuning {
    /// The note asked for, in hertz.
    pub hz: f32,
    /// How far the sound is from it, in cents. `None` when no pitch was found.
    pub cents: Option<f64>,
    /// When the note speaks, in seconds.
    pub onset: Option<f64>,
    /// The largest sample.
    pub peak: f32,
    /// Samples held at the limit.
    pub limited: u32,
}

/// What an instrument did while its controls moved at random.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Random {
    /// How long it played, in seconds.
    pub seconds: f64,
    /// The largest sample, at most the limit.
    pub peak: f32,
    /// Samples that were not finite.
    pub not_finite: u32,
    /// Samples held at the limit.
    pub limited: u32,
}

/// What some copies cost.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cost {
    /// How many copies play.
    pub copies: usize,
    /// The share of real time they take on this machine, in percent. `None`
    /// when no clock was given.
    pub percent: Option<f64>,
    /// The memory they take, in bytes.
    pub bytes: usize,
}

/// One instrument's report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// The instrument's name in the catalogue.
    pub instrument: String,
    /// Whether it is a sketch.
    pub sketch: bool,
    /// Each tuning note.
    pub tuning: Vec<Tuning>,
    /// The controls moving at random.
    pub random: Random,
    /// One, and then more, copies.
    pub cost: Vec<Cost>,
}

/// Times a job, in seconds. The command gives one; a test need not.
pub type Clock<'a> = &'a dyn Fn(&mut dyn FnMut()) -> f64;

/// Measures one tuning note of instrument `index`.
#[must_use]
pub fn tuning(index: usize, hz: f32) -> Tuning {
    let mut player = Player::of_scene(Scene::of_one_note(index, hz, NOTE_SECONDS, NOTE_SECONDS), RATE);
    let sound = player.play(NOTE_SECONDS);
    // A struck note is read soon after the strike, while it is loud, and a
    // held one after it has settled.
    let from = if player.entry().struck { 0.05 } else { 1.2 };
    let part = |seconds: f64| (seconds * f64::from(RATE)) as usize;
    let window = &sound[part(from)..part(from + 0.2)];
    let (rate, wanted) = (f64::from(RATE), f64::from(hz));
    Tuning {
        hz,
        cents: tone::pitch(window, rate, wanted * 0.4, wanted * 2.5).map(|found| cents(found.hz, wanted)),
        onset: tone::onset_seconds(&sound, rate),
        peak: peak(&sound),
        limited: player.faults().limited,
    }
}

/// Plays instrument `index` with new control values and notes 20 times a
/// second, from a fixed seed.
#[must_use]
pub fn random(index: usize, seconds: f64) -> Random {
    let mut player = Player::new(index, RATE);
    let mut seed = 2_463_534_242;
    let mut next = || loom_dsp::noise::next_white(&mut seed) * 0.5 + 0.5;
    let mut most = 0.0f32;
    for _ in 0..(seconds * 20.0).round() as usize {
        for i in 0..CONTROLS {
            let place = next();
            player.set(i, player.entry().controls[i].at(place));
        }
        if next() < 0.3 {
            player.note(0, 40.0 * 50f32.powf(next()));
        } else if next() < 0.2 {
            player.release(0);
        }
        most = most.max(peak(&player.play(0.05)));
    }
    let faults = player.faults();
    Random {
        seconds,
        peak: most,
        not_finite: faults.not_finite,
        limited: faults.limited,
    }
}

/// What `copies` of instrument `index` take, each on its own note.
#[must_use]
pub fn cost(index: usize, copies: usize, clock: Option<Clock<'_>>) -> Cost {
    let mut player = Player::new(index, RATE);
    player.set_voices(copies);
    for voice in 0..copies {
        player.note(voice, 100.0 + 9.0 * voice as f32);
    }
    let bytes = player.bytes();
    let percent = clock.map(|clock| {
        let mut block = vec![0.0; 4800];
        // The least of some runs, as anything else on the machine only adds.
        let least = (0..20)
            .map(|_| clock(&mut || player.fill(std::hint::black_box(&mut block))))
            .fold(f64::MAX, f64::min);
        least / (4800.0 / f64::from(RATE)) * 100.0
    });
    Cost { copies, percent, bytes }
}

/// What one control does to one held note.
///
/// The text is a table with a line for each of `steps` values across the
/// control's range: the pitch and how far off it is, the level, the brightness,
/// and when the note speaks.
#[must_use]
pub fn sweep(index: usize, control: usize, hz: f32, steps: usize) -> String {
    let entry = &catalogue()[index];
    let control_ = &entry.controls[control];
    let mut out = String::new();
    let _ = writeln!(out, "{}, {} at {hz} Hz", entry.id, control_.id);
    let _ = writeln!(
        out,
        "     value    pitch Hz   off cents   level dB   bright Hz   speaks ms"
    );
    for step in 0..steps {
        let value = control_.at(step as f32 / (steps.max(2) - 1) as f32);
        let mut scene = Scene::of_one_note(index, hz, NOTE_SECONDS, NOTE_SECONDS);
        scene.controls[control] = value;
        let samples = Player::of_scene(scene, RATE).play(NOTE_SECONDS);
        let from = if entry.struck { 0.05 } else { 1.2 };
        let from = (from * f64::from(RATE)) as usize;
        let window = &samples[from..from + (0.2 * f64::from(RATE)) as usize];
        let (rate, wanted) = (f64::from(RATE), f64::from(hz));
        let pitch = tone::pitch(window, rate, wanted * 0.2, wanted * 5.0).map(|found| found.hz);
        let mut spectrum = tone::Spectrum::new(8192);
        let mut levels = vec![0.0; spectrum.bins()];
        spectrum.read(window, &mut levels);
        let _ = writeln!(
            out,
            "{value:10.3}   {:>9}   {:>9}   {:8.1}   {:>9}   {:>9}",
            or_dash(pitch, 2),
            or_dash(pitch.map(|found| cents(found, wanted)), 1),
            tone::level(f64::from(peak(window))),
            or_dash(tone::brightness(&levels, rate), 0),
            or_dash(tone::onset_seconds(&samples, rate).map(|s| s * 1000.0), 0),
        );
    }
    out
}

/// The whole report of instrument `index`.
#[must_use]
pub fn instrument(index: usize, clock: Option<Clock<'_>>) -> Report {
    let entry: &Entry = &catalogue()[index];
    // An instrument with no clear pitch still has a level and an onset.
    let pitches = if entry.pitches.is_empty() {
        &[220.0]
    } else {
        entry.pitches
    };
    let mut tuning: Vec<Tuning> = pitches.iter().map(|&hz| self::tuning(index, hz)).collect();
    if entry.pitches.is_empty() {
        tuning.iter_mut().for_each(|note| note.cents = None);
    }
    Report {
        instrument: entry.id.into(),
        sketch: entry.sketch,
        tuning,
        random: random(index, RANDOM_SECONDS),
        cost: COPIES.map(|copies| cost(index, copies, clock)).into(),
    }
}

impl Report {
    /// The report as text.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = String::new();
        let sketch = if self.sketch { " (sketch)" } else { "" };
        // Writing to a String cannot fail.
        let _ = writeln!(out, "{}{sketch}", self.instrument);
        let _ = writeln!(out, "  note Hz   off cents   speaks ms   peak   at limit");
        for note in &self.tuning {
            let _ = writeln!(
                out,
                "  {:7.1}   {:>9}   {:>9}   {:4.2}   {:8}",
                note.hz,
                or_dash(note.cents, 1),
                or_dash(note.onset.map(|s| s * 1000.0), 0),
                note.peak,
                note.limited
            );
        }
        let random = &self.random;
        let _ = writeln!(
            out,
            "  random controls for {} s: peak {:.2}, {} at the limit of {LIMIT}, {} not finite",
            random.seconds, random.peak, random.limited, random.not_finite
        );
        for cost in &self.cost {
            let _ = writeln!(
                out,
                "  {:2} copies: {} % of real time, {} KB",
                cost.copies,
                or_dash(cost.percent, 2),
                cost.bytes.div_ceil(1024)
            );
        }
        out
    }

    /// What changed since `before`, one line each. Small changes are left out:
    /// under half a cent, 5 ms, or 0.01 of level, and a cost within a quarter,
    /// as timing is never the same twice.
    #[must_use]
    pub fn changes(&self, before: &Self) -> Vec<String> {
        let mut out = Vec::new();
        let mut say = |what: String, was: Option<f64>, now: Option<f64>, small: f64, digits: usize| {
            let same = match (was, now) {
                (Some(was), Some(now)) => (was - now).abs() <= small,
                (None, None) => true,
                _ => false,
            };
            if !same {
                out.push(format!(
                    "{}: {what} was {}, is {}",
                    self.instrument,
                    or_dash(was, digits),
                    or_dash(now, digits)
                ));
            }
        };
        for now in &self.tuning {
            let Some(was) = before.tuning.iter().find(|was| was.hz == now.hz) else {
                continue;
            };
            let hz = now.hz;
            say(format!("cents off at {hz} Hz"), was.cents, now.cents, 0.5, 1);
            let ms = |s: Option<f64>| s.map(|s| s * 1000.0);
            say(format!("ms to speak at {hz} Hz"), ms(was.onset), ms(now.onset), 5.0, 0);
            let level = |x: f32| Some(f64::from(x));
            say(format!("peak at {hz} Hz"), level(was.peak), level(now.peak), 0.01, 2);
        }
        let count = |x: u32| Some(f64::from(x));
        let (was, now) = (&before.random, &self.random);
        say(
            "samples at the limit with random controls".into(),
            count(was.limited),
            count(now.limited),
            0.0,
            0,
        );
        say(
            "samples not finite with random controls".into(),
            count(was.not_finite),
            count(now.not_finite),
            0.0,
            0,
        );
        for now in &self.cost {
            let Some(was) = before.cost.iter().find(|was| was.copies == now.copies) else {
                continue;
            };
            let copies = now.copies;
            say(
                format!("% of real time for {copies} copies"),
                was.percent,
                now.percent,
                was.percent.unwrap_or(0.0) * 0.25,
                2,
            );
            say(
                format!("KB for {copies} copies"),
                Some(was.bytes as f64 / 1024.0),
                Some(now.bytes as f64 / 1024.0),
                0.5,
                0,
            );
        }
        out
    }
}

#[cfg(test)]
mod tests;
