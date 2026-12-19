//! Tests of the shared folder of recordings, with made-up files.

use super::*;
use crate::study::recordings;
use loom_analysis::review::read::digest_bytes;

/// Two made-up recordings whose listed hashes are those of `first` and
/// `second`.
fn list(first: &[u8], second: &[u8]) -> Vec<Recording> {
    let mut list = recordings();
    list.truncate(2);
    list[0].sha256 = digest_bytes(first);
    list[1].sha256 = digest_bytes(second);
    list
}

/// A folder that is given wins over the variable, the variable is used
/// when none is given, and with neither the error names the variable.
#[test]
fn the_folder_is_given_or_set_once() {
    let given = Path::new("/given");
    assert_eq!(folder(Some(given), Some("/set".into())).unwrap(), given);
    assert_eq!(folder(None, Some("/set".into())).unwrap(), Path::new("/set"));
    for variable in [None, Some(OsString::new())] {
        assert!(folder(None, variable).unwrap_err().to_string().contains(VARIABLE));
    }
}

/// A file is ready only when its bytes are the listed ones, and a missing
/// file is not an error.
#[test]
fn each_recording_is_ready_missing_or_changed() {
    let temp = tempfile::tempdir().unwrap();
    let list = list(b"one", b"two");
    assert_eq!(states(temp.path(), &list).unwrap(), [State::Missing, State::Missing]);
    let text = check(temp.path(), &list).unwrap();
    assert!(text.contains("0 ready, 2 missing, 0 changed"));
    assert!(text.contains(&list[0].source) && text.contains(&list[0].terms));

    std::fs::write(temp.path().join(&list[0].file), b"one").unwrap();
    assert_eq!(states(temp.path(), &list).unwrap(), [State::Ready, State::Missing]);
    let text = check(temp.path(), &list).unwrap();
    assert!(text.contains("1 ready, 1 missing, 0 changed"));
    assert!(!text.contains(&list[0].source));

    std::fs::write(temp.path().join(&list[1].file), b"not two").unwrap();
    assert_eq!(states(temp.path(), &list).unwrap(), [State::Ready, State::Changed]);
    let error = check(temp.path(), &list).unwrap_err().to_string();
    assert!(error.contains("CHANGED") && error.contains("not the listed recording"));
}
