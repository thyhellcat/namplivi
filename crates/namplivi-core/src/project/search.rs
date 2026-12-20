//! The search for the files a project plays that are no longer where it says: beside it, then in the
//! user's folder for their kind. A file is known by its fingerprint, never by its name alone.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use super::{AssetKind, Opened, file_name};
use crate::folders::UserFolders;
use crate::kept_files::fingerprint;
use crate::text::{fill, t};

/// How deep the user's folders are searched, as deep as the file browsers read them.
const MAX_DEPTH: usize = 8;
/// A larger file is no model and no impulse response: the size limit of a `.nam` file.
const MAX_FILE: u64 = 128 * 1024 * 1024;

/// A file the chain plays, found neither in its place nor in the project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing {
    /// Where the project says it is.
    pub path: String,
    pub sha256: String,
    pub(super) kind: AssetKind,
    /// The names of the blocks that play it, in the chain's order, two of one name told apart by
    /// their lane's.
    pub blocks: Vec<String>,
}

/// Looks for `missing`: first beside the project, in `beside` alone, then in the user's folder for
/// each kind of file and its subfolders. Where each content found is, by fingerprint. What was found
/// before `cancelled` was set is given too.
pub fn find(
    missing: &[Missing],
    beside: &Path,
    folders: &UserFolders,
    cancelled: &AtomicBool,
) -> HashMap<String, PathBuf> {
    let mut found = HashMap::new();
    for (kind, folder) in [
        (AssetKind::Model, &folders.models),
        (AssetKind::Response, &folders.impulse_responses),
    ] {
        let mut wanted: HashSet<&str> = missing
            .iter()
            .filter(|m| m.kind == kind)
            .map(|m| m.sha256.as_str())
            .collect();
        let names: HashSet<String> = missing
            .iter()
            .filter(|m| m.kind == kind)
            .map(|m| file_name(&m.path).to_lowercase())
            .collect();
        for (folder, depth) in [(beside, 0), (folder.as_path(), MAX_DEPTH)] {
            if wanted.is_empty() {
                break;
            }
            let mut files = files_of(folder, kind.extension(), depth, cancelled);
            // Most files keep their name when they move: reading those first mostly ends there.
            files.sort_by_key(|file| {
                let name = file.file_name().unwrap_or_default().to_string_lossy();
                (!names.contains(&name.to_lowercase()), file.clone())
            });
            for file in files {
                if wanted.is_empty() || cancelled.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(content) = std::fs::read(&file) else {
                    continue;
                };
                let sha256 = fingerprint(&content);
                if wanted.remove(sha256.as_str()) {
                    found.insert(sha256, file);
                }
            }
        }
    }
    found
}

/// The files of `folder` of that `extension`, whatever its case, `depth` subfolders down. A folder
/// that cannot be read is passed over, and a link is not followed: it could lead back up.
fn files_of(folder: &Path, extension: &str, depth: usize, cancelled: &AtomicBool) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut pending = vec![(folder.to_path_buf(), depth)];
    while let Some((folder, depth)) = pending.pop() {
        if cancelled.load(Ordering::Relaxed) {
            break;
        }
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() && depth > 0 {
                pending.push((path, depth - 1));
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(extension))
                && entry.metadata().is_ok_and(|m| m.len() <= MAX_FILE)
            {
                files.push(path);
            }
        }
    }
    files
}

impl Missing {
    /// Names every file of `missing` ([`missing_text`]).
    pub fn text(missing: &[Missing]) -> String {
        missing_text(missing.iter().map(|m| (&*m.path, &*m.blocks)))
    }
}

impl Opened {
    /// The same project, the files in `found` played from there ([`find`]) and no longer missing.
    pub fn with_found(mut self, found: &HashMap<String, PathBuf>) -> Opened {
        self.missing.retain(|m| !found.contains_key(&m.sha256));
        self.project = self
            .project
            .placed(&mut |_, sha256, _| Some(found.get(sha256)?.display().to_string()));
        self
    }
}

/// Names every file that is nowhere, given its path and the names of the blocks that play it.
pub fn missing_text<'a>(missing: impl Iterator<Item = (&'a str, &'a [String])>) -> String {
    let files = crate::text::list(missing.map(|(path, blocks)| {
        let blocks = blocks.iter().cloned();
        // TRANSLATORS: Two blocks, each by its name.
        let blocks = blocks.reduce(|all, block| fill(&t("{0} and {1}"), &[&all, &block]));
        fill(
            // TRANSLATORS: {0} is a file name, {1} the names of the blocks that play it.
            &t("{0}, in {1}"),
            &[file_name(path), &blocks.unwrap_or_default()],
        )
    }));
    fill(
        // TRANSLATORS: {0} is a list of "file name, in block names".
        &t("Models or impulse responses not found: {0}."),
        &[&files],
    )
}
