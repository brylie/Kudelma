//! The file of an older Kudelma, kept beside the patch that a save writes in
//! its place (`docs/design/patch-upgrades.md`, The older file).

use crate::audio_folder::folder_of;
use crate::patch_file::{self, PatchFileError};
use kudelma_patch::Patch;
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// What the name of a kept file has after the patch's own.
const KEPT: &str = " (before update";

/// Runs `save`, which writes `target`. When the file there is a patch that an
/// upgrade changes, it is kept beside it first, and this gives the kept file.
/// No file that is there is written over. When `save` fails and leaves the
/// older file in its place, the copy goes again, so tries add up to none.
///
/// # Errors
///
/// What `save` gives, or why the older file cannot be read or kept. Then
/// `save` does not run, as it would lose the only older one.
pub fn keep_and_save(
    target: &Path,
    save: impl FnOnce() -> Result<(), PatchFileError>,
) -> Result<Option<PathBuf>, PatchFileError> {
    keep_when(target, |patch| patch.upgraded.is_some(), save)
}

/// [`keep_and_save`], for a patch that `is_older` picks.
fn keep_when(
    target: &Path,
    is_older: impl Fn(&Patch) -> bool,
    save: impl FnOnce() -> Result<(), PatchFileError>,
) -> Result<Option<PathBuf>, PatchFileError> {
    // A file that is not there, or is no patch, holds no older patch.
    let older = patch_file::bytes(target)?.filter(|bytes| {
        let patch = std::str::from_utf8(bytes).ok().map(Patch::from_ron);
        patch.is_some_and(|patch| patch.is_ok_and(|patch| is_older(&patch)))
    });
    let Some(older) = older else {
        return save().map(|()| None);
    };
    let kept = copy(target, &older).map_err(|error| patch_file::io_error(target, error))?;
    if let Err(error) = save() {
        // A save can fail once it has replaced the file. Then the copy is the
        // only older one.
        if patch_file::bytes(target).is_ok_and(|now| now.as_ref() == Some(&older)) {
            let _ = std::fs::remove_file(&kept);
        }
        return Err(error);
    }
    Ok(Some(kept))
}

/// Writes `bytes`, which the file at `target` holds, to a new file beside it,
/// with the same permissions.
fn copy(target: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
    let permissions = std::fs::metadata(target)?.permissions();
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        // From the start, so nobody else can read it for a moment.
        options.mode(permissions.mode() & 0o777);
    }
    let mut number = 1;
    let (path, mut file) = loop {
        let path = target.with_file_name(name(target, number));
        match options.open(&path) {
            Ok(file) => break (path, file),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error),
        }
    };
    let written = file
        .write_all(bytes)
        // The system may have taken some away as the file was made.
        .and_then(|()| file.set_permissions(permissions))
        .and_then(|()| crate::durable::sync(&file));
    drop(file);
    if let Err(error) = written {
        // This call made it, and it is not whole.
        let _ = std::fs::remove_file(&path);
        return Err(error);
    }
    Ok(path)
}

/// The name of the kept file with the number `number`: `Song (before
/// update).ron`, then `Song (before update 2).ron`.
fn name(target: &Path, number: u32) -> OsString {
    let mut name = target.file_stem().unwrap_or_default().to_os_string();
    name.push(KEPT);
    if number > 1 {
        name.push(format!(" {number}"));
    }
    name.push(").ron");
    name
}

/// The older files that are kept beside `target`. They name audio in the
/// same folder, so a clean-up must leave that.
pub(crate) fn beside(target: &Path) -> io::Result<Vec<PathBuf>> {
    let Some(stem) = target.file_stem().and_then(|stem| stem.to_str()) else {
        return Ok(Vec::new());
    };
    let start = format!("{stem}{KEPT}");
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder_of(target))? {
        let path = entry?.path();
        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        let is_kept = name.strip_prefix(&start).and_then(|rest| rest.strip_suffix(").ron"));
        if is_kept.is_some_and(|number| number.chars().all(|c| c == ' ' || c.is_ascii_digit())) {
            found.push(path);
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests;
