//! Tests of the E5 comparison.

use super::super::{grid, render};
use super::*;
use serde_json::json;

/// The gesture is the lab's own render of the note, the two cases are
/// added, and the table holds five windows for each of the three settings.
#[test]
fn the_gesture_is_the_labs_own_note() {
    let folder = tempfile::tempdir().unwrap();
    let mut report = Report::new(folder.path().to_path_buf(), "drive", json!({ "commit": "test" }));
    let stock = render(folder.path(), "violin", "E5", 76, 0, &grid("violin", None)[0], 1.125).unwrap();
    assert_eq!(stock.x.len(), FRAMES);
    add(&mut report, &stock.x).unwrap();
    assert_eq!(report.cases.len(), 2);
    let stages = report.cases[0]["tracks"].as_array().unwrap();
    assert_eq!(
        stages.iter().map(|t| t["label"].as_str().unwrap()).collect::<Vec<_>>(),
        vec!["Body 0%", "Stock 80%", "Body 100%"]
    );
    assert_eq!(stages[1]["source"]["unfiltered_windows"].as_array().unwrap().len(), 5);
    // Every onset is put at 160 ms of the preview: 2640 samples of silence
    // before the note that starts at 5040.
    assert_eq!(report.cases[0]["origin"], json!(0.16));
    assert_eq!(stages[0]["onset"], json!(ONSET));
    assert_eq!(stages[0]["preview_pad"], json!(2640));
    assert_eq!(report.cases[1]["tracks"][1]["label"], "Shaped");
    assert_eq!(report.info["e5"]["stock_exact"], true);
    let table = std::fs::read_to_string(folder.path().join("drive.csv")).unwrap();
    assert_eq!(table.lines().count(), 16);
    assert!(table.starts_with("stage,window,start_ms,end_ms,mean,ac_db,upper_db,h2_db,h3_db,h6_db\r\n"));
    assert!(folder.path().join("shaped.wav").is_file());
}

/// A sound that is not the gesture stops the comparison.
#[test]
fn another_sound_is_not_taken_for_the_gesture() {
    let folder = tempfile::tempdir().unwrap();
    let mut report = Report::new(folder.path().to_path_buf(), "drive", json!({}));
    let error = add(&mut report, &vec![0.0; FRAMES]).unwrap_err();
    assert!(error.to_string().contains("stock mismatch"), "{error}");
    assert!(report.cases.is_empty());
}

/// The stroke that leans in is a different sound from the stock one, and
/// the same on every run.
#[test]
fn the_leaning_stroke_differs_and_repeats() {
    assert_ne!(stroke(0.8, true), stroke(0.8, false));
    assert_eq!(stroke(0.8, true), stroke(0.8, true));
}
