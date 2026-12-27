//! Keeping the file of an older Kudelma.

use super::*;
use kudelma_test::TempDir;
use std::fs;

/// The names of the files in `folder`, sorted.
fn names(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).unwrap();
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// An older file is kept as it is, beside the patch, and a kept one is never
/// written over.
#[test]
fn an_older_file_is_kept_beside_the_new_one() {
    let dir = TempDir::new("older-copy");
    let path = dir.path().join("Song.ron");
    let text = "Patch(version: 1, metadata: (name: \"First\"))";
    fs::write(&path, text).unwrap();
    let kept = keep_when(&path, |_| true).unwrap().expect("it is kept");
    assert_eq!(fs::read_to_string(&kept).unwrap(), text);
    fs::write(&path, "Patch(version: 1)").unwrap();
    keep_when(&path, |_| true).unwrap();
    assert_eq!(fs::read_to_string(&kept).unwrap(), text, "the first one stays");
    assert_eq!(
        names(dir.path()),
        ["Song (before update 2).ron", "Song (before update).ron", "Song.ron"]
    );
    fs::write(dir.path().join("Song (before update) mine.ron"), "").unwrap();
    fs::write(dir.path().join("Song 2.ron"), "").unwrap();
    assert_eq!(beside(&path).unwrap().len(), 2);
}

/// A patch in the present form, a file that is no patch, and a new file keep
/// nothing.
#[test]
fn what_is_not_older_is_not_kept() {
    let dir = TempDir::new("older-copy");
    let path = dir.path().join("Song.ron");
    assert_eq!(keep_when(&path, |_| true).unwrap(), None);
    fs::write(&path, "not a patch").unwrap();
    assert_eq!(keep_when(&path, |_| true).unwrap(), None);
    fs::write(&path, "Patch(version: 1)").unwrap();
    assert_eq!(keep(&path).unwrap(), None);
    assert_eq!(names(dir.path()), ["Song.ron"]);
}
