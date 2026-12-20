//! The user's folders as Namplivi starts: the chains' folder, which earlier versions named
//! `Projects`, takes its present name with all it holds. Nothing is ever written over, and what
//! cannot be moved stays where it is for the next start. Then the folders that are missing are made.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{IN_DOCUMENTS, Kind, SET_FOLDERS, UserFolders};
use crate::settings::Settings;

/// The name the chains' folder had in earlier versions.
const FORMER_CHAINS: &str = "Projects";

/// What a start did with the user's folders.
#[derive(Debug, Default)]
pub struct AtStart {
    /// Where the files and the folders this start moved are now.
    pub moves: Moves,
    /// What the diagnostic log says of it, one line each.
    pub log: Vec<String>,
    /// Whether a folder the settings name was followed: they are to be saved.
    pub settings_changed: bool,
}

/// Settles the user's folders in `documents`. The folders `settings` name follow a move.
pub fn at_start(settings: &mut Settings, documents: &Path) -> AtStart {
    let mut done = AtStart::default();
    done.rename_the_former_folder(documents);
    let last = [Kind::Model, Kind::ImpulseResponse, Kind::Project].map(Kind::last_setting);
    for key in last.into_iter().chain(SET_FOLDERS) {
        let Some(folder) = settings.value(key).filter(|v| !v.is_empty()) else {
            continue;
        };
        let folder = PathBuf::from(folder);
        let followed = done.moves.follow(&folder);
        if followed != folder {
            settings.set_value(key, &followed.display().to_string());
            done.settings_changed = true;
        }
    }
    done.make_the_missing(settings, documents);
    done
}

/// The moves of one start, each from a path to another.
#[derive(Debug, Default)]
pub struct Moves(Vec<(PathBuf, PathBuf)>);

impl Moves {
    /// Where `path` is now: moved itself, or with the nearest folder above it that moved; `path`
    /// itself otherwise.
    pub fn follow(&self, path: &Path) -> PathBuf {
        self.0
            .iter()
            .filter_map(|(from, to)| {
                let rest = below(path, from)?;
                let now = if rest.as_os_str().is_empty() {
                    to.clone()
                } else {
                    to.join(rest)
                };
                Some((from.components().count(), now))
            })
            .max_by_key(|(depth, _)| *depth)
            .map_or_else(|| path.to_path_buf(), |(_, now)| now)
    }

    fn add(&mut self, from: &Path, to: &Path) {
        self.0.push((from.to_path_buf(), to.to_path_buf()));
    }
}

/// What follows `folder` in `path`, empty for `folder` itself; `None` when `path` is elsewhere.
/// The case is ignored, as the file systems of Windows and the Mac do.
fn below(path: &Path, folder: &Path) -> Option<PathBuf> {
    let lower = |part: &OsStr| part.to_string_lossy().to_lowercase();
    let mut parts = path.components();
    for expected in folder.components() {
        if lower(parts.next()?.as_os_str()) != lower(expected.as_os_str()) {
            return None;
        }
    }
    Some(parts.as_path().to_path_buf())
}

impl AtStart {
    fn failed(&mut self, what: &str, path: &Path, error: &io::Error) {
        self.log
            .push(format!("folders: {} {what}: {error}", path.display()));
    }

    fn rename_the_former_folder(&mut self, documents: &Path) {
        let former = documents.join(IN_DOCUMENTS).join(FORMER_CHAINS);
        let chains = UserFolders::in_documents(documents).chains;
        if !former.is_dir() {
            return;
        }
        if !present(&chains) {
            match fs::rename(&former, &chains) {
                Ok(()) => {
                    self.moves.add(&former, &chains);
                    self.log.push(format!(
                        "folders: {} renamed {}",
                        former.display(),
                        chains.display()
                    ));
                    return;
                }
                // One file open in another program holds the whole folder: the others still move.
                Err(error) => self.failed("not renamed as a whole", &former, &error),
            }
            if let Err(error) = fs::create_dir(&chains) {
                return self.failed("not made", &chains, &error);
            }
        }
        // A link from one to the other would make each file its own double, and lose it.
        let apart = fs::canonicalize(&former).and_then(|former| {
            let chains = fs::canonicalize(&chains)?;
            Ok(!former.starts_with(&chains) && !chains.starts_with(&former))
        });
        match apart {
            Ok(true) if chains.is_dir() => self.merge(&former, &chains),
            Ok(_) => self.log.push(format!(
                "folders: {} left as it is: {} is not another folder",
                former.display(),
                chains.display()
            )),
            Err(error) => self.failed("left as it is", &former, &error),
        }
    }

    /// A folder the user set is never made: it may be on a disk that is not plugged in.
    fn make_the_missing(&mut self, settings: &Settings, documents: &Path) {
        let ours = UserFolders::in_documents(documents);
        let used = UserFolders::read(settings, documents);
        for (folder, used) in [
            (ours.models, used.models),
            (ours.impulse_responses, used.impulse_responses),
            (ours.chains, used.chains),
            (ours.presets, used.presets),
        ] {
            if used == folder
                && let Err(error) = fs::create_dir_all(&folder)
            {
                self.failed("not made", &folder, &error);
            }
        }
    }

    /// Moves all that `from` holds into `to`, then removes `from` if nothing is left in it.
    fn merge(&mut self, from: &Path, to: &Path) {
        self.moves.add(from, to);
        let names = fs::read_dir(from).and_then(|entries| {
            entries
                .map(|entry| entry.map(|e| e.file_name()))
                .collect::<io::Result<Vec<OsString>>>()
        });
        let mut names = match names {
            Ok(names) => names,
            Err(error) => return self.failed("not read", from, &error),
        };
        // A chain comes before its previous save, whose name continues its own.
        names.sort();
        for name in names {
            let source = from.join(&name);
            // Gone with the chain it is the previous save of.
            if !present(&source) {
                continue;
            }
            if let Err(error) = self.settle(&source, &to.join(&name)) {
                self.moves.add(&source, &source);
                self.failed("not moved", &source, &error);
            }
        }
        let empty = fs::read_dir(from).is_ok_and(|mut left| left.next().is_none());
        if !empty {
            self.log.push(format!(
                "folders: {} is not empty, it stays",
                from.display()
            ));
        } else if let Err(error) = fs::remove_dir(from) {
            self.failed("not removed", from, &error);
        } else {
            self.log.push(format!(
                "folders: {} merged into {}",
                from.display(),
                to.display()
            ));
        }
    }

    /// Moves `source` to `wanted`. What is already there stays: two folders are merged, a file of
    /// the same content is the same file, anything else arrives under a numbered name.
    fn settle(&mut self, source: &Path, wanted: &Path) -> io::Result<()> {
        if !present(wanted) {
            return self.shift(source, wanted);
        }
        // Neither follows a link: a link is moved as it is.
        let (ours, theirs) = (fs::symlink_metadata(source)?, fs::symlink_metadata(wanted)?);
        if ours.is_dir() && theirs.is_dir() {
            self.merge(source, wanted);
            return Ok(());
        }
        if ours.is_file() && theirs.is_file() && same_content(source, wanted)? {
            fs::remove_file(source)?;
            self.moves.add(source, wanted);
            return Ok(());
        }
        let previous_save = previous_save_of(source);
        let has_previous_save = ours.is_file() && previous_save.is_file();
        let free = (2..)
            .map(|number| numbered(wanted, number, ours.is_dir()))
            .find(|free| !present(free) && !(has_previous_save && present(&previous_save_of(free))))
            .expect("the numbers do not end");
        self.shift(source, &free)?;
        self.log.push(format!(
            "folders: {} moved to {}, its name being taken",
            source.display(),
            free.display()
        ));
        if has_previous_save
            && let Err(error) = self.shift(&previous_save, &previous_save_of(&free))
        {
            self.failed("not moved", &previous_save, &error);
        }
        Ok(())
    }

    fn shift(&mut self, source: &Path, to: &Path) -> io::Result<()> {
        fs::rename(source, to)?;
        self.moves.add(source, to);
        Ok(())
    }
}

/// Whether something has the name `path`, a broken link included. What cannot be looked at counts
/// as there: nothing is moved onto it.
fn present(path: &Path) -> bool {
    !matches!(fs::symlink_metadata(path), Err(e) if e.kind() == io::ErrorKind::NotFound)
}

/// The name a save gives the chain it replaces (`project::save`).
fn previous_save_of(chain: &Path) -> PathBuf {
    let mut name = chain.as_os_str().to_os_string();
    name.push(".bak");
    PathBuf::from(name)
}

/// `path` with ` (number)` after its name, before a file's extension.
fn numbered(path: &Path, number: u32, folder: bool) -> PathBuf {
    let (stem, extension) = if folder {
        (path.file_name(), None)
    } else {
        (path.file_stem(), path.extension())
    };
    let mut name = stem.unwrap_or_default().to_os_string();
    name.push(format!(" ({number})"));
    if let Some(extension) = extension {
        name.push(".");
        name.push(extension);
    }
    path.with_file_name(name)
}

fn same_content(a: &Path, b: &Path) -> io::Result<bool> {
    if fs::metadata(a)?.len() != fs::metadata(b)?.len() {
        return Ok(false);
    }
    Ok(fs::read(a)? == fs::read(b)?)
}

#[cfg(test)]
mod tests;
