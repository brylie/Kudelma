//! What a reference file does: written, compared, reported, and refused.

use super::*;
use std::path::PathBuf;

/// A reference file in a folder of its own in the temp folder. The folder
/// is removed when the test ends, also when it panics.
pub(super) struct TempReference {
    /// The reference file's path, inside `_folder`.
    path: PathBuf,
    /// Owns the folder and removes it on drop.
    _folder: TempDir,
}

impl std::ops::Deref for TempReference {
    type Target = PathBuf;

    fn deref(&self) -> &PathBuf {
        &self.path
    }
}

/// A reference file named `name` that does not exist yet.
pub(super) fn temp_reference(name: &str) -> TempReference {
    let folder = TempDir::new("test");
    TempReference {
        path: folder.join(format!("{name}.wav")),
        _folder: folder,
    }
}

#[test]
fn a_written_reference_matches() {
    let file = temp_reference("matches");
    let harness = ramp(0.0);
    let render = harness.render();
    harness.compare_or_update(&render, &file, true);
    harness.compare_or_update(&render, &file, false);

    // One channel per output, at the render's sample rate.
    let spec = hound::WavReader::open(&*file).expect("written").spec();
    assert_eq!(usize::from(spec.channels), ECHO.outputs.len());
    assert_eq!(spec.sample_rate, 1_000);
    assert_eq!(spec.sample_format, hound::SampleFormat::Float);
}

/// A reference in any other format than 32-bit float fails.
#[test]
#[should_panic(expected = "not a 32-bit float WAV file (16-bit Int)")]
fn an_integer_reference_fails() {
    let file = temp_reference("integer");
    let render = ramp(0.0).render();
    let spec = hound::WavSpec {
        channels: render.outputs().len() as u16,
        sample_rate: 1_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&*file, spec).expect("created");
    for _ in 0..render.frames() * render.outputs().len() {
        writer.write_sample(0i16).expect("written");
    }
    writer.finalize().expect("finished");
    ramp(0.0).compare_or_update(&render, &file, false);
}

#[test]
fn differences_within_the_tolerance_pass() {
    let file = temp_reference("within");
    let harness = ramp(0.0);
    harness.compare_or_update(&harness.render(), &file, true);
    let close = ramp(5e-6);
    close.compare_or_update(&close.render(), &file, false);
}

/// The report line of `harness` against the reference `file`, or `None` if the
/// comparison never reached it. Also returns whether the comparison passed.
fn reported(harness: &Harness, file: &Path) -> (Option<String>, bool) {
    let render = harness.render();
    let mut line = None;
    let passed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let channels = reference::Channels::of(&render);
        reference::compare_reporting(&channels, file, DEFAULT_TOLERANCE, |text| line = Some(text.to_string()));
    }));
    (line, passed.is_ok())
}

/// A report says a bit-identical reference is the same, and writes nothing.
#[test]
fn the_report_says_an_identical_reference_is_the_same() {
    let file = temp_reference("report-same");
    let harness = ramp(0.0);
    harness.compare_or_update(&harness.render(), &file, true);
    let before = std::fs::read(&*file).unwrap();
    let (line, passed) = reported(&harness, &file);
    assert!(passed);
    assert_eq!(line.unwrap(), format!("kudelma-reference | same | {}", file.display()));
    assert_eq!(std::fs::read(&*file).unwrap(), before, "the report writes nothing");
}

/// A report names a difference the tolerance allows, with the number of samples
/// and the largest difference, so a stale file shows. -0 and 0 differ too.
#[test]
fn the_report_names_a_difference_inside_the_tolerance() {
    let file = temp_reference("report-within");
    let harness = ramp(0.0);
    harness.compare_or_update(&harness.render(), &file, true);
    let (line, passed) = reported(&ramp(5e-6), &file);
    assert!(passed, "5e-6 is inside the tolerance");
    let line = line.unwrap();
    let fields: Vec<&str> = line.split(" | ").collect();
    assert_eq!(fields[1], "differs", "{line}");
    let (differ, total): (usize, usize) = (fields[3].parse().unwrap(), fields[4].parse().unwrap());
    assert!(differ > 0 && differ <= total, "{line}");
    let largest: f32 = fields[5].parse().unwrap();
    assert!(largest > 1e-6 && largest < 1e-5, "{line}");

    let zeros = |value: f32| {
        Harness::new(&ECHO)
            .sample_rate(1_000.0)
            .frames(8)
            .input(input!(ECHO, "a"), Signal::constant(value))
    };
    let file = temp_reference("report-zero");
    zeros(0.0).compare_or_update(&zeros(0.0).render(), &file, true);
    let (line, passed) = reported(&zeros(-0.0), &file);
    assert!(passed, "-0 equals 0 in the comparison");
    assert!(line.unwrap().contains(" | differs | "), "the report compares bits");
}

/// The report line comes before a difference beyond the tolerance panics.
#[test]
fn the_report_comes_before_a_failure() {
    let file = temp_reference("report-beyond");
    let harness = ramp(0.0);
    harness.compare_or_update(&harness.render(), &file, true);
    let (line, passed) = reported(&ramp(1e-3), &file);
    assert!(!passed, "1e-3 is beyond the tolerance");
    assert!(line.unwrap().contains(" | differs | "));
}

#[test]
#[should_panic(expected = "test.echo: output `a` differs from")]
fn differences_beyond_the_tolerance_fail() {
    let file = temp_reference("beyond");
    let harness = ramp(0.0);
    harness.compare_or_update(&harness.render(), &file, true);
    let changed = ramp(1e-3);
    changed.compare_or_update(&changed.render(), &file, false);
}

#[test]
fn the_tolerance_can_be_set() {
    let file = temp_reference("tolerance");
    let harness = ramp(0.0);
    harness.compare_or_update(&harness.render(), &file, true);
    let changed = ramp(1e-3).tolerance(1e-2);
    changed.compare_or_update(&changed.render(), &file, false);
}

#[test]
fn updating_overwrites_a_different_reference() {
    let file = temp_reference("update");
    let harness = ramp(0.0);
    harness.compare_or_update(&harness.render(), &file, true);
    let changed = ramp(1.0);
    let render = changed.render();
    changed.compare_or_update(&render, &file, true);
    changed.compare_or_update(&render, &file, false);
}

#[test]
#[should_panic(expected = "Create it with `KUDELMA_UPDATE_REFERENCES=1 cargo test`")]
fn a_missing_reference_fails() {
    let file = temp_reference("missing");
    let harness = ramp(0.0);
    harness.compare_or_update(&harness.render(), &file, false);
}

#[test]
#[should_panic(expected = "300 frames long; the render has 8 outputs at 1000 Hz, 200 frames long")]
fn a_reference_of_another_length_fails() {
    let file = temp_reference("length");
    let harness = ramp(0.0);
    harness.compare_or_update(&harness.render(), &file, true);
    let shorter = ramp(0.0).frames(200);
    shorter.compare_or_update(&shorter.render(), &file, false);
}

#[test]
#[should_panic(expected = "at 1000 Hz, 300 frames long; the render has 8 outputs at 2000 Hz")]
fn a_reference_at_another_sample_rate_fails() {
    let file = temp_reference("rate");
    let harness = ramp(0.0);
    harness.compare_or_update(&harness.render(), &file, true);
    let faster = ramp(0.0).sample_rate(2_000.0);
    faster.compare_or_update(&faster.render(), &file, false);
}

/// Two channels named for a patch's output, for the `check_channels` tests.
fn stereo(offset: f32) -> Vec<Vec<f32>> {
    vec![vec![0.25; 100], (0..100).map(|i| i as f32 * 0.01 + offset).collect()]
}

/// `check_channels` passes against the file `write` made from the same
/// samples (#93).
#[test]
fn check_channels_matches_its_own_file() {
    let file = temp_reference("stereo");
    let samples = stereo(0.0);
    let channels = reference::Channels {
        id: "test.ron",
        names: vec!["left", "right"],
        samples: &samples,
        sample_rate: 1_000.0,
    };
    reference::write(&channels, &file);
    check_channels(
        "test.ron",
        &["left", "right"],
        &samples,
        1_000.0,
        &file,
        DEFAULT_TOLERANCE,
    );
}

/// A difference names the patch and the channel by the names given.
#[test]
#[should_panic(expected = "test.ron: output `right` differs from")]
fn a_channel_that_differs_is_named() {
    let file = temp_reference("stereo-differs");
    let (before, after) = (stereo(0.0), stereo(0.5));
    let channels = |samples| reference::Channels {
        id: "test.ron",
        names: vec!["left", "right"],
        samples,
        sample_rate: 1_000.0,
    };
    reference::write(&channels(&before), &file);
    reference::compare(&channels(&after), &file, DEFAULT_TOLERANCE);
}
