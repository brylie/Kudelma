//! The file of an older Kudelma, kept beside the patch that a save writes in
//! its place (`docs/design/patch-upgrades.md`, The older file).

use crate::audio_folder::folder_of;
use crate::patch_file;
use kudelma_patch::Patch;
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// What the name of a kept file has after the patch's own.
const KEPT: &str = " (before update";

/// Keeps the file at `target` beside it, when it is a patch that an upgrade
/// changes, and gives the kept file. No file that is there is written over.
/// To call before a save writes `target`.
///
/// # Errors
///
/// When the file cannot be written. Then the save must not go on, as it would
/// lose the only older one.
pub fn keep(target: &Path) -> io::Result<Option<PathBuf>> {
    keep_when(target, |patch| patch.upgraded.is_some())
}

/// [`keep`], for a patch that `is_older` picks.
fn keep_when(target: &Path, is_older: impl Fn(&Patch) -> bool) -> io::Result<Option<PathBuf>> {
    // A file that is not there, or is no patch, holds no older patch.
    let Some(text) = patch_file::text(target) else {
        return Ok(None);
    };
    if !Patch::from_ron(&text).is_ok_and(|patch| is_older(&patch)) {
        return Ok(None);
    }
    let mut number = 1;
    let (path, mut file) = loop {
        let path = target.with_file_name(name(target, number));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => break (path, file),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error),
        }
    };
    let written = file
        .write_all(text.as_bytes())
        .and_then(|()| crate::durable::sync(&file));
    drop(file);
    if let Err(error) = written {
        // This call made it, and it is not whole.
        let _ = std::fs::remove_file(&path);
        return Err(error);
    }
    Ok(Some(path))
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
