//! Tests of the listening page's writer.

use super::*;

/// One second of a rising ramp from 0 to 1.
fn ramp() -> Vec<f64> {
    (0..RATE).map(|i| i as f64 / RATE as f64).collect()
}

/// A report that writes into `out`.
fn report(out: &Path) -> Report {
    Report::new(out.to_path_buf(), "tour", json!({ "commit": "test" }))
}

/// Base64 follows the standard's own examples, with padding.
#[test]
fn base64_follows_the_standard() {
    for (plain, coded) in [
        ("", ""),
        ("f", "Zg=="),
        ("ab", "YWI="),
        ("foo", "Zm9v"),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(base64(plain.as_bytes()), coded);
    }
    assert_eq!(base64(&[0xfb, 0xff]), "+/8=");
}

/// A preview is a 16-bit WAV file: a header of 44 bytes, the silence, then
/// each frame with its channels in turn.
#[test]
fn a_preview_is_a_16_bit_wav_file() {
    let sound = Sound {
        left: vec![1.0, -1.0],
        right: Some(vec![0.5, 2.0]),
    };
    let text = listen(&sound, 0.5, 1);
    // 44 + 3 frames of 4 bytes is 56 bytes, so 76 characters.
    assert_eq!(text.len(), 76);
    assert!(text.starts_with("UklGR"));
    // Half of full scale is 16,383.5, which goes to the even 16,384. A sample
    // past full scale is held there and does not wrap.
    // The file is 56 bytes, so its last 14 start a group of three.
    let end = base64(&[0, 0, 0, 0, 0, 0, 0x00, 0x40, 0x00, 0x20, 0x00, 0xc0, 0xff, 0x7f]);
    assert!(text.ends_with(&end), "{text}");
}

/// A run's folder is new, private, and outside any Git checkout.
#[test]
fn a_run_needs_a_new_folder_outside_git() {
    let folder = tempfile::tempdir().unwrap();
    let out = fresh_folder(&folder.path().join("a/run")).unwrap();
    assert!(out.is_dir());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&out).unwrap().permissions().mode() & 0o777, 0o700);
    }
    assert!(fresh_folder(&out).unwrap_err().0.contains("exists"));
    std::fs::create_dir(folder.path().join("a/.git")).unwrap();
    assert!(
        fresh_folder(&folder.path().join("a/other"))
            .unwrap_err()
            .0
            .contains("Git")
    );
    assert!(fresh_folder(&folder.path().join("a/deep/er/still")).is_err());
    // A `..` through a folder that is not there would hide the checkout.
    let hidden = folder.path().join("missing/../a/run2");
    assert!(fresh_folder(&hidden).is_err());
    // Windows takes the `..` out of the path first, and then the checkout
    // is seen: the refusal is the same, with another message.
    #[cfg(unix)]
    assert!(fresh_folder(&hidden).unwrap_err().0.contains(".."));
    assert!(!folder.path().join("missing").exists());
}

/// Text a spreadsheet could run gets a quote mark, and a comma or a quote
/// is quoted the usual way.
#[test]
fn a_table_cannot_carry_a_formula() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("t.csv");
    let rows = vec![vec![
        json!(" =sum()"),
        json!("a,\"b\""),
        json!(null),
        json!(true),
        json!(1.5),
        json!("@x"),
        json!("-1"),
    ]];
    csv_rows(&path, &rows).unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "' =sum(),\"a,\"\"b\"\"\",,True,1.5,'@x,'-1\r\n"
    );
}

/// The page holds only the bundled markup: a title that is markup stays
/// data, and nothing points at a network.
#[test]
fn a_title_never_becomes_markup() {
    let folder = tempfile::tempdir().unwrap();
    let mut report = report(folder.path());
    let title = "</script><img src=x>";
    report
        .case(&Case {
            title: title.to_owned(),
            tracks: vec![Track::mono("a", ramp(), json!({}))],
            ..Case::default()
        })
        .unwrap();
    let page = std::fs::read_to_string(report.finish().unwrap()).unwrap();
    assert!(!page.contains(title));
    assert!(page.contains("\\u003c/script>\\u003cimg src=x>"));
    assert!(!page.contains("https://") && !page.contains("http://"));
    assert!(page.contains("default-src 'none'"));
    assert_eq!(page.matches("data:audio/wav;base64,").count(), 1);
    assert!(!page.contains("map.html\">Explore"));
    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(folder.path().join("report.json")).unwrap()).unwrap();
    assert_eq!(saved["cases"][0]["title"], title);
    assert_eq!(saved["run"]["command"], "tour");
    assert_eq!(saved["run"]["tools"].as_object().unwrap().len(), 4);
}

/// With no matching, every track of a case gets one gain, the levels cover
/// the whole sound, and nothing is moved.
#[test]
fn an_unmatched_case_keeps_one_gain_and_its_timing() {
    let folder = tempfile::tempdir().unwrap();
    let mut report = report(folder.path());
    let stereo = |scale: f64| Sound {
        left: ramp().iter().map(|v| v * scale).collect(),
        right: Some(ramp().iter().map(|v| -v * scale).collect()),
    };
    let tracks = vec![
        Track {
            label: "New".into(),
            sound: stereo(1.0),
            meta: json!({}),
        },
        Track {
            label: "Old".into(),
            sound: stereo(0.5),
            meta: json!({}),
        },
    ];
    report
        .case(&Case {
            title: "Mix".into(),
            group: "Library".into(),
            tracks,
            ..Case::default()
        })
        .unwrap();
    let tracks = &report.cases[0]["tracks"];
    assert_eq!(tracks[0]["gain_db"], tracks[1]["gain_db"]);
    assert_eq!(tracks[1]["level_db"].as_array().unwrap().len(), 100);
    assert_eq!(tracks[1]["preview_pad"], 0);
    assert_eq!(tracks[1]["playback_channels"], 2);
    assert!(tracks[1].get("attack").is_none() && tracks[1].get("motion").is_none());
    assert_eq!(report.cases[0]["match"], Value::Null);
    assert_eq!(report.rows[2][1], "Old");
}

/// The link to the map is there only when the map is.
#[test]
fn the_page_links_to_a_map_that_is_there() {
    let folder = tempfile::tempdir().unwrap();
    let mut report = report(folder.path());
    report
        .case(&Case {
            title: "a".into(),
            tracks: vec![Track::mono("a", ramp(), json!({}))],
            ..Case::default()
        })
        .unwrap();
    std::fs::write(folder.path().join("map.html"), "").unwrap();
    assert!(
        std::fs::read_to_string(report.finish().unwrap())
            .unwrap()
            .contains("href=\"map.html\"")
    );
}

/// A report with no case, a case with no track or with seven, and a sample
/// that is not a number are all errors.
#[test]
fn an_empty_or_broken_case_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let mut report = report(folder.path());
    assert!(report.finish().is_err());
    assert!(report.case(&Case::default()).is_err());
    let seven = (0..7).map(|_| Track::mono("a", ramp(), json!({}))).collect();
    assert!(
        report
            .case(&Case {
                tracks: seven,
                ..Case::default()
            })
            .is_err()
    );
    let broken = vec![Track::mono("a", vec![f64::NAN; 4800], json!({}))];
    assert!(
        report
            .case(&Case {
                tracks: broken,
                ..Case::default()
            })
            .is_err()
    );
}
