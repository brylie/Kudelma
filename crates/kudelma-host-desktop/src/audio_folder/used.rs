//! Which audio files of a folder a patch file still names, so a clean-up
//! leaves them.

use super::{as_spelled, folder_of};
use crate::{older_copy, patch_file};
use kudelma_patch::Patch;
use kudelma_patch::data::name;
use std::collections::BTreeSet;
use std::path::Path;

/// The names, in lower case, of the files in `folder` that `patch`, the patch
/// file at `target`, names, and those that the older files kept beside it
/// name (`docs/design/patch-upgrades.md`, The older file). `None` when one of
/// those cannot be read, as it may name any.
pub(super) fn used(target: &Path, patch: &mut Patch, folder: &Path) -> Option<BTreeSet<String>> {
    let parent = folder_of(target);
    let mut used = BTreeSet::new();
    add(patch, &parent, folder, &mut used);
    for older in older_copy::beside(target).ok()? {
        add(&mut patch_file::load(older).ok()?, &parent, folder, &mut used);
    }
    Some(used)
}

/// Adds the files in `folder` that `patch`, in the folder `parent`, names.
fn add(patch: &mut Patch, parent: &Path, folder: &Path, used: &mut BTreeSet<String>) {
    patch.each_data(|_, _, entry| {
        let file = entry.file().map(|(file, _)| file);
        if let Some((of, name)) = file.as_deref().and_then(|file| name::split(file).ok())
            && as_spelled(&parent.join(of)) == folder
        {
            used.insert(name.to_ascii_lowercase());
        }
    });
}
