//! Tests of the recordings against their voices, with a made-up recording.

use super::*;
use loom_analysis::review::notebook::Report;
use loom_analysis::review::read::{digest, write_float};
use loom_analysis::review::references::recordings;
use loom_test::TempDir;

/// A run in a new folder under `temp`.
fn report(temp: &TempDir) -> Report {
    let folder = temp.path().join("run");
    std::fs::create_dir(&folder).unwrap();
    Report::new(folder, "tour", json!({ "commit": "test" }))
}

/// A made-up recording of a marimba's C4: a decaying tone in a WAV file in
/// `folder`, listed with its true hash.
fn made_up(folder: &Path) -> Recording {
    let x: Vec<f64> = (0..RATE)
        .map(|i| {
            let t = i as f64 / RATE as f64;
            0.5 * (-4.0 * t).exp() * (std::f64::consts::TAU * 261.63 * t).sin()
        })
        .collect();
    let mut item = recordings().remove(0);
    item.file = "made-up.wav".into();
    write_float(&folder.join(&item.file), &x).unwrap();
    item.sha256 = digest(&folder.join(&item.file)).unwrap();
    item
}

/// With no folder the tour reads no recording, writes no table, adds no
/// case, and says so in the page's heading.
#[test]
fn no_folder_reads_no_recording() {
    let temp = TempDir::new("cli-review-no-references");
    let mut report = report(&temp);
    let mut tour = Tour::new(&mut report, None).unwrap();
    tour.recordings(None, &recordings()).unwrap();
    assert!(tour.report.cases.is_empty());
    assert!(!tour.report.out.join("references.csv").exists());
    assert!(tour.report.info["skipped"][0].as_str().unwrap().contains("no folder"));
}

/// A recording that is there is measured against its voice at every
/// velocity. A missing one is named and passed over. The kept sounds of
/// the tour gain nothing, so a recording is never taken for our own sound.
#[test]
fn a_recording_is_measured_against_its_voice() {
    let temp = TempDir::new("cli-review-references");
    let shared = temp.path().join("shared");
    std::fs::create_dir(&shared).unwrap();
    let mut missing = made_up(&shared);
    let item = made_up(&shared);
    missing.file = "absent.wav".into();
    let mut report = report(&temp);
    let mut tour = Tour::new(&mut report, None).unwrap();
    tour.recordings(Some(&shared), &[item.clone(), missing]).unwrap();
    let text = std::fs::read_to_string(tour.report.out.join("references.csv")).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2 + LADDER.len());
    assert!(lines[0].starts_with("recording,instrument,key,source,velocity,dynamic,attack_ms"));
    assert!(lines[1].contains(",recording,,ff,") && lines[7].contains(",voice,127,,"));
    let x = read_audio(&shared.join(&item.file), false, false).unwrap().0.left;
    let reference = texture(&tour.report.spectra, &x[bounds(&x).0..]);
    let line = row(&item, "recording", None, &reference).unwrap();
    assert!(line[8].as_f64().is_some_and(|hz| (hz - 261.63).abs() < 5.0));
    let case = &tour.report.cases[0];
    assert_eq!(case["group"], "Against a recording");
    assert_eq!(case["tracks"].as_array().unwrap().len(), 1 + HEARD.len());
    assert!(case["note"].as_str().unwrap().contains(&item.credit));
    assert_eq!(tour.report.info["references"]["missing"], json!(["absent.wav"]));
    assert!(tour.report.info["skipped"][0].as_str().unwrap().contains("1 of 2"));
    assert_eq!(tour.report.info["references"]["used"], json!(["made-up.wav"]));
    assert!(tour.index.is_empty() && tour.report.cases.len() == 1);
}

/// A file that is not the listed one stops the tour.
#[test]
fn a_changed_recording_stops_the_tour() {
    let temp = TempDir::new("cli-review-changed");
    let shared = temp.path().join("shared");
    std::fs::create_dir(&shared).unwrap();
    let mut item = made_up(&shared);
    item.sha256 = "0".repeat(64);
    let mut report = report(&temp);
    let mut tour = Tour::new(&mut report, None).unwrap();
    let error = tour.recordings(Some(&shared), &[item]).unwrap_err().to_string();
    assert!(error.contains("not the listed recording"));
}

/// A recording is placed below, inside, or above the voice's own range,
/// and not at all when either was not measured.
#[test]
fn a_recording_is_placed_against_the_range_of_the_voice() {
    let voice = [Some(100.0), None, Some(300.0)];
    assert!(placed(Some(50.0), &voice).contains("below"));
    assert!(placed(Some(200.0), &voice).contains("inside"));
    assert!(placed(Some(400.0), &voice).contains("above"));
    assert_eq!(placed(None, &voice), "cannot be placed");
    assert_eq!(placed(Some(1.0), &[None]), "cannot be placed");
}
