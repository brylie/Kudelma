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

/// Keeps any patch at `path`, for a save that works.
fn keep(path: &Path) -> Result<Option<PathBuf>, PatchFileError> {
    keep_when(path, |_| true, || Ok(()))
}

/// A save that fails.
fn failing() -> Result<(), PatchFileError> {
    Err(PatchFileError::TooLargeToSave)
}

/// An older file is kept as it is, beside the patch, and a kept one is never
/// written over.
#[test]
fn an_older_file_is_kept_beside_the_new_one() {
    let dir = TempDir::new("older-copy");
    let path = dir.path().join("Song.ron");
    let text = "Patch(version: 1, metadata: (name: \"First\"))";
    fs::write(&path, text).unwrap();
    let kept = keep(&path).unwrap().expect("it is kept");
    assert_eq!(fs::read_to_string(&kept).unwrap(), text);
    fs::write(&path, "Patch(version: 1)").unwrap();
    keep(&path).unwrap();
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
    assert_eq!(keep(&path).unwrap(), None);
    fs::write(&path, "not a patch").unwrap();
    assert_eq!(keep(&path).unwrap(), None);
    fs::write(&path, [0xff, 0xfe]).unwrap();
    assert_eq!(keep(&path).unwrap(), None);
    fs::write(&path, "Patch(version: 1)").unwrap();
    assert_eq!(keep_and_save(&path, || Ok(())).unwrap(), None);
    assert_eq!(names(dir.path()), ["Song.ron"]);
}

/// A save that fails takes its copy back, so tries do not add up. A copy from
/// before stays, and so does the only older one when the file was replaced.
#[test]
fn a_save_that_fails_leaves_no_new_copy() {
    let dir = TempDir::new("older-copy");
    let path = dir.path().join("Song.ron");
    fs::write(&path, "Patch(version: 1)").unwrap();
    for _ in 0..2 {
        assert!(keep_when(&path, |_| true, failing).is_err());
        assert_eq!(names(dir.path()), ["Song.ron"]);
    }
    let kept = keep(&path).unwrap().expect("it is kept");
    assert!(keep_when(&path, |_| true, failing).is_err());
    assert_eq!(names(dir.path()), ["Song (before update).ron", "Song.ron"]);

    fs::remove_file(&kept).unwrap();
    let replaces = || {
        fs::write(&path, "Patch(version: 1, metadata: (name: \"New\"))").unwrap();
        failing()
    };
    assert!(keep_when(&path, |_| true, replaces).is_err());
    assert_eq!(fs::read_to_string(&kept).unwrap(), "Patch(version: 1)");
}

/// A file that is there and cannot be read stops the save, as it may be older.
#[test]
fn a_file_that_cannot_be_read_stops_the_save() {
    let dir = TempDir::new("older-copy");
    let path = dir.path().join("Song.ron");
    // A folder is there, and no user can read it as a file.
    fs::create_dir(&path).unwrap();
    let mut saved = false;
    let save = || {
        saved = true;
        Ok(())
    };
    assert!(keep_and_save(&path, save).is_err());
    assert!(!saved);
}

/// The kept file can be read by those who could read the older one, and by
/// nobody else.
#[cfg(unix)]
#[test]
fn a_kept_file_has_the_same_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("older-copy");
    let path = dir.path().join("Song.ron");
    fs::write(&path, "Patch(version: 1)").unwrap();
    for mode in [0o600, 0o666] {
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        let kept = keep(&path).unwrap().expect("it is kept");
        assert_eq!(fs::metadata(&kept).unwrap().permissions().mode() & 0o777, mode);
    }
}
