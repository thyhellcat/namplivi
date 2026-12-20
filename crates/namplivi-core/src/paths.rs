//! Paths compared as the file systems of Windows and, by default, of the Mac do: the case of a name
//! does not tell two files apart.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Whether two names are one file's, in one folder.
pub fn same_name(a: &OsStr, b: &OsStr) -> bool {
    a == b || a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// Whether two paths are written for one file.
pub fn same_path(a: &Path, b: &Path) -> bool {
    below(a, b).is_some_and(|rest| rest.as_os_str().is_empty())
}

/// What follows `folder` in `path`, empty for `folder` itself; `None` when `path` is elsewhere.
pub fn below(path: &Path, folder: &Path) -> Option<PathBuf> {
    let mut parts = path.components();
    for expected in folder.components() {
        if !same_name(parts.next()?.as_os_str(), expected.as_os_str()) {
            return None;
        }
    }
    Some(parts.as_path().to_path_buf())
}
