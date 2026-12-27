//! A clean-up beside the file of an older Kudelma that a save kept
//! (patch-upgrades.md, The older file).

use super::*;

/// Audio that only the older file beside a patch names stays, so that file
/// still opens. When that file cannot be read, nothing is deleted.
#[test]
fn a_clean_up_leaves_the_audio_of_an_older_file() {
    let (dir, path) = home("Song.ron");
    let folder = dir.path().join("Song.audio");
    let mut store = AudioStore::default();
    save(&mut store, &song(&audio(0.1)), &path);
    let first = names(&folder);
    let older = dir.path().join("Song (before update).ron");
    fs::copy(&path, &older).unwrap();
    save(&mut store, &song(&audio(0.5)), &path);
    assert_eq!(names(&folder).len(), 2, "the older file names one");
    fs::write(&older, "not a patch").unwrap();
    save(&mut store, &song(&audio(0.7)), &path);
    assert_eq!(names(&folder).len(), 3, "it may name any");
    fs::remove_file(&older).unwrap();
    save(&mut store, &song(&audio(0.9)), &path);
    assert_eq!(names(&folder).len(), 1);
    assert_ne!(names(&folder), first);
}
