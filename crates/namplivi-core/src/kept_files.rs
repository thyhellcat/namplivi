//! The files that came inside a project and are nowhere else on this computer: Namplivi copies
//! them into a folder of its own, since the engine, the browsers and the plugin's packages all take
//! a file by its path.
//!
//! Each content has a folder named after its fingerprint, so that it is copied once, whatever the
//! projects that bring it, and so that nothing else is beside it. The file keeps the name its
//! project gives it. None is ever removed: a chain, the rescue, a preset or a plugin instance may
//! name it. The uninstaller knows the folder.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::chain::NodeId;

/// The folder, in the data folder; `installer/namplivi.iss` erases it by this name.
pub const FOLDER_NAME: &str = "project-files";

/// The longest name a copy gets, its extension aside: the whole path stays below Windows's limit.
const MAX_NAME: usize = 80;

/// `bytes` in lower-case hexadecimal.
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The SHA-256 of `bytes`, by which a chain knows its files.
pub fn fingerprint(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// The content of the file at `path`, if it still is the one whose fingerprint is `sha256`.
pub fn read_unchanged(path: &Path, sha256: &str) -> Option<Vec<u8>> {
    std::fs::read(path)
        .ok()
        .filter(|bytes| fingerprint(bytes).eq_ignore_ascii_case(sha256))
}

#[derive(Clone, Debug)]
pub struct KeptFiles {
    folder: PathBuf,
    /// Where a content is also looked for, and nothing is ever copied.
    others: Option<PathBuf>,
}

impl KeptFiles {
    /// The files kept in `folder`, which is made when the first one comes.
    pub fn new(folder: PathBuf) -> KeptFiles {
        KeptFiles {
            folder,
            others: None,
        }
    }

    /// The same, a content `others` already have being taken there rather than copied.
    pub fn beside(folder: PathBuf, others: &KeptFiles) -> KeptFiles {
        KeptFiles {
            folder,
            others: Some(others.folder.clone()),
        }
    }

    /// The folder copies are made in.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// `sha256` is one a project was read with: hexadecimal digits alone.
    fn folder_of(&self, sha256: &str) -> PathBuf {
        self.folder.join(sha256.to_ascii_lowercase())
    }

    /// The copy of the content of fingerprint `sha256`, and that content.
    fn find(&self, sha256: &str) -> Option<(PathBuf, Vec<u8>)> {
        [Some(&self.folder), self.others.as_ref()]
            .into_iter()
            .flatten()
            .filter_map(|folder| std::fs::read_dir(folder.join(sha256.to_ascii_lowercase())).ok())
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .find_map(|path| {
                let bytes = read_unchanged(&path, sha256)?;
                Some((path, bytes))
            })
    }

    /// Where the content of fingerprint `sha256` is, if it is kept.
    pub fn place(&self, sha256: &str) -> Option<PathBuf> {
        self.find(sha256).map(|(path, _)| path)
    }

    /// The content of fingerprint `sha256`, if it is kept.
    pub fn content(&self, sha256: &str) -> Option<Vec<u8>> {
        self.find(sha256).map(|(_, bytes)| bytes)
    }

    /// Where the content of fingerprint `sha256` is, copied from `content` the first time. `named`:
    /// the path its project gives it, of any system, whose file name the copy takes with
    /// `extension`.
    pub fn keep(
        &self,
        sha256: &str,
        named: &str,
        extension: &str,
        content: impl FnOnce() -> Option<Vec<u8>>,
    ) -> std::io::Result<PathBuf> {
        if let Some((path, _)) = self.find(sha256) {
            return Ok(path);
        }
        let bytes = content()
            .ok_or_else(|| std::io::Error::other("the copy in the project cannot be read"))?;
        let folder = self.folder_of(sha256);
        std::fs::create_dir_all(&folder)?;
        let path = folder.join(safe_name(named, extension));
        let temporary = folder.join(format!(".{}.tmp", NodeId::new()));
        crate::project::write_through(&temporary, &bytes, |temporary| {
            std::fs::rename(temporary, &path)
        })?;
        Ok(path)
    }
}

/// The file name of `path`, written by any system, made one every system takes, with `extension`:
/// a project comes from anywhere.
pub(crate) fn safe_name(path: &str, extension: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = match name.rsplit_once('.') {
        Some((stem, end)) if end.eq_ignore_ascii_case(extension) => stem,
        _ => name,
    };
    let stem: String = stem
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .take(MAX_NAME)
        .collect();
    let stem = stem.trim_start().trim_end_matches(['.', ' ']);
    // Windows's device names, whatever follows their first point.
    let device = stem.split('.').next().unwrap_or("").trim_end();
    let device = device.to_ascii_lowercase();
    let reserved = matches!(device.as_str(), "con" | "prn" | "aux" | "nul")
        || ["com", "lpt"]
            .iter()
            .filter_map(|port| device.strip_prefix(port))
            .any(|number| number.chars().count() == 1);
    let guard = if stem.is_empty() || reserved { "_" } else { "" };
    format!("{guard}{stem}.{extension}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is copied goes in its own folder; what the others have is found there, and not copied.
    #[test]
    fn a_content_the_others_have_is_found_there_and_not_copied() {
        let root = std::env::temp_dir().join(format!("namplivi-beside-{}", NodeId::new()));
        let kept = KeptFiles::new(root.join("kept"));
        let sha256 = fingerprint(b"model");
        let there = kept
            .keep(&sha256, "a.nam", "nam", || Some(b"model".to_vec()))
            .unwrap();
        let listened = KeptFiles::beside(root.join("listened"), &kept);
        assert_eq!(listened.place(&sha256), Some(there.clone()));
        let again = listened.keep(&sha256, "a.nam", "nam", || unreachable!("already there"));
        assert_eq!(again.unwrap(), there);
        let other = fingerprint(b"other");
        let copy = listened
            .keep(&other, "b.nam", "nam", || Some(b"other".to_vec()))
            .unwrap();
        assert!(copy.starts_with(listened.folder()));
        assert_eq!(kept.place(&other), None);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_copy_takes_the_name_its_project_gives_made_safe_for_every_system() {
        for (path, name) in [
            (r"D:\Tones\Lead.nam", "Lead.nam"),
            ("../models/Clean amp.NAM", "Clean amp.nam"),
            ("a/v1.2 crunch", "v1.2 crunch.nam"),
            ("a/run.exe", "run.exe.nam"),
            ("a/what? a:b.nam", "what_ a_b.nam"),
            ("a/NUL.nam", "_NUL.nam"),
            ("a/com1.x.nam", "_com1.x.nam"),
            ("a/été...nam", "été.nam"),
            ("", "_.nam"),
        ] {
            assert_eq!(safe_name(path, "nam"), name, "{path:?}");
        }
        assert_eq!(safe_name(&"é".repeat(300), "nam").chars().count(), 84);
    }
}
