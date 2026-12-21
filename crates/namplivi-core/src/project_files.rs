//! The project files around the one open: the recent ones of this machine, kept in the settings,
//! and the next and previous ones of its folder.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use crate::model::fold;
use crate::paths::same_path;
use crate::project::EXTENSION;
use crate::settings::Settings;
use crate::text::{fill, t};

/// How many recent projects are kept: one per digit, its letter in the menu.
pub const RECENT: usize = 9;

/// A recent project's key in the settings, by its place from 1.
fn key(place: usize) -> String {
    format!("recent_project_{place}")
}

/// The projects last opened or saved, the latest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentProjects {
    paths: Vec<PathBuf>,
}

impl RecentProjects {
    pub fn read(settings: &Settings) -> RecentProjects {
        RecentProjects {
            paths: (1..=RECENT)
                .filter_map(|place| settings.value(&key(place)))
                .filter(|path| !path.is_empty())
                .map(PathBuf::from)
                .collect(),
        }
    }

    pub fn write_to(&self, settings: &mut Settings) {
        for place in 1..=RECENT {
            match self.get(place).and_then(Path::to_str) {
                Some(path) => settings.set_value(&key(place), path),
                None => settings.remove_value(&key(place)),
            }
        }
    }

    /// Puts `path` first, where it is already in the list too. A path the settings file cannot hold
    /// on one line as it is, is left out.
    pub fn used(&mut self, path: &Path) {
        let kept = path
            .to_str()
            .is_some_and(|text| text.trim() == text && !text.contains(['\n', '\r']));
        if !kept {
            return;
        }
        self.remove(path);
        self.paths.insert(0, path.to_path_buf());
        self.paths.truncate(RECENT);
    }

    pub fn remove(&mut self, path: &Path) {
        self.paths.retain(|known| !same_path(known, path));
    }

    /// The project at `place`, from 1.
    pub fn get(&self, place: usize) -> Option<&Path> {
        self.paths.get(place.checked_sub(1)?).map(PathBuf::as_path)
    }

    /// The projects' labels in the menu and the palette, in order.
    pub fn labels(&self) -> Vec<String> {
        self.paths.iter().map(|path| label_of(path)).collect()
    }
}

/// A recent project's label: its name, then the folder that holds its file, so that two projects
/// of the same name in two folders read apart. A file at the root of a drive has its name alone.
fn label_of(path: &Path) -> String {
    let name = name_of(path);
    match path.parent().and_then(Path::file_name) {
        Some(folder) => format!("{name} ({})", folder.to_string_lossy()),
        None => name,
    }
}

/// A project's name: its file's, without the extension.
pub fn name_of(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The projects before and after one in its folder, in alphabetical order; `None` at an end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Neighbours {
    pub previous: Option<PathBuf>,
    pub next: Option<PathBuf>,
}

/// The neighbours of the project at `path`, whether its file is still there or not. A folder that
/// cannot be read gives none.
pub fn neighbours(path: &Path) -> Neighbours {
    let Some((folder, own)) = path.parent().zip(path.file_name()) else {
        return Neighbours::default();
    };
    let own = order_key(&own.to_string_lossy());
    // The name read back may be written otherwise than the one opened, its case or its accents.
    let opened = path.canonicalize().ok();
    let mut others: Vec<((String, String), PathBuf)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_project(path))
        .filter(|path| !same_file(path, opened.as_deref()))
        .filter_map(|path| Some((order_key(&path.file_name()?.to_string_lossy()), path)))
        .collect();
    others.sort();
    let after = others.partition_point(|(key, _)| key.cmp(&own) == Ordering::Less);
    Neighbours {
        previous: after.checked_sub(1).map(|at| others[at].1.clone()),
        next: others.get(after).map(|(_, path)| path.clone()),
    }
}

/// Whether `path` is a project's file, hidden ones apart: macOS writes one beside each file of a
/// share that keeps no attributes.
fn is_project(path: &Path) -> bool {
    let hidden = path
        .file_name()
        .is_none_or(|name| name.to_string_lossy().starts_with('.'));
    !hidden
        && path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
        && path.is_file()
}

fn same_file(path: &Path, opened: Option<&Path>) -> bool {
    opened.is_some_and(|opened| path.canonicalize().is_ok_and(|path| path == opened))
}

/// What orders a file name: its stem without case or accents, then the name itself, which tells
/// two alike apart.
fn order_key(name: &str) -> (String, String) {
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let folded = fold(stem)
        .chars()
        // Accents written apart from their letter, as macOS may give them.
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect();
    (folded, name.to_string())
}

/// What the application says once the next or previous project of the folder is open.
pub fn named_opened_text(path: &Path) -> String {
    fill(&t("Chain opened: {0}."), &[&name_of(path)])
}

/// What it says of a recent project whose file is gone, taken off the list.
pub fn recent_gone_text(path: &Path) -> String {
    fill(
        &t("{0} no longer exists: removed from the recent projects."),
        &[&name_of(path)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty folder for one test.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("namplivi-neighbours-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn recent(names: &[&str]) -> RecentProjects {
        let mut recent = RecentProjects::default();
        for name in names.iter().rev() {
            recent.used(Path::new(name));
        }
        recent
    }

    #[test]
    fn the_latest_project_is_first_once_and_nine_are_kept() {
        let mut recent = RecentProjects::default();
        for number in 1..=10 {
            recent.used(Path::new(&format!("songs/Song {number}.namplivi")));
        }
        assert_eq!(recent.labels().len(), 9);
        assert_eq!(recent.labels()[0], "Song 10 (songs)");
        assert_eq!(recent.labels()[8], "Song 2 (songs)");

        recent.used(Path::new("songs/Song 5.namplivi"));
        assert_eq!(
            recent.labels()[..3],
            ["Song 5 (songs)", "Song 10 (songs)", "Song 9 (songs)"]
        );
        assert_eq!(recent.labels().len(), 9);
        assert_eq!(recent.get(1), Some(Path::new("songs/Song 5.namplivi")));
        assert_eq!(recent.get(0), None);
        assert_eq!(recent.get(10), None);
    }

    #[test]
    fn one_file_written_in_another_case_is_one_recent_project() {
        let mut recent = recent(&["/Songs/Blues.namplivi"]);
        recent.used(Path::new("/songs/BLUES.namplivi"));
        assert_eq!(recent.labels(), ["BLUES (songs)"]);
    }

    #[test]
    fn the_settings_keep_the_recent_projects_and_forget_one_removed() {
        let mut settings = Settings::parse("language=fr\nfuture=1\n");
        let mut kept = recent(&["a/Été = 1.namplivi", "b/Blues.namplivi"]);
        kept.write_to(&mut settings);
        let read = RecentProjects::read(&Settings::parse(&settings.to_text()));
        assert_eq!(read, kept);

        kept.remove(Path::new("a/Été = 1.namplivi"));
        kept.write_to(&mut settings);
        assert_eq!(RecentProjects::read(&settings).labels(), ["Blues (b)"]);
        assert_eq!(settings.value("future"), Some("1"));
        assert_eq!(settings.value("recent_project_2"), None);
    }

    #[test]
    fn a_recent_project_is_labelled_with_its_folder_and_one_at_a_root_without() {
        let recent = recent(&[
            "/Groupe A/Live.namplivi",
            "/Groupe B/Live.namplivi",
            "/Songs/Rock & roll/Doom.namplivi",
            "/Root.namplivi",
            "Bare.namplivi",
        ]);
        assert_eq!(
            recent.labels(),
            [
                "Live (Groupe A)",
                "Live (Groupe B)",
                "Doom (Rock & roll)",
                "Root",
                "Bare"
            ]
        );
        assert_eq!(name_of(Path::new("/Groupe A/Live.namplivi")), "Live");
        crate::text::with_locale("fr", || {
            let live = Path::new("/Groupe A/Live.namplivi");
            assert_eq!(
                crate::text::plain(&recent_gone_text(live)),
                "Live n’existe plus : retiré des projets récents."
            );
            assert_eq!(
                crate::text::plain(&named_opened_text(live)),
                "Chaîne ouverte : Live."
            );
        });
    }

    #[cfg(windows)]
    #[test]
    fn a_recent_project_at_the_root_of_a_drive_is_labelled_with_its_name_alone() {
        assert_eq!(recent(&[r"C:\Live.namplivi"]).labels(), ["Live"]);
    }

    #[test]
    fn a_path_the_settings_cannot_hold_is_not_kept() {
        assert_eq!(
            recent(&["a/two\nlines.namplivi", "a/space.namplivi "]),
            RecentProjects::default()
        );
    }

    #[test]
    fn the_next_and_previous_projects_follow_the_alphabet_and_stop_at_the_ends() {
        let folder = scratch("order");
        for name in [
            "blues.namplivi",
            "Été.namplivi",
            "Fado.NAMPLIVI",
            "Arpeggio.namplivi",
            "Arpeggio.namplivi.bak",
            "._Crunch.namplivi",
            "Doom.txt",
        ] {
            std::fs::write(folder.join(name), "").unwrap();
        }
        std::fs::create_dir(folder.join("Dub.namplivi")).unwrap();
        let names = |of: &str| {
            let found = neighbours(&folder.join(of));
            (found.previous, found.next)
        };
        let at = |name: &str| Some(folder.join(name));
        assert_eq!(names("Arpeggio.namplivi"), (None, at("blues.namplivi")));
        assert_eq!(
            names("blues.namplivi"),
            (at("Arpeggio.namplivi"), at("Été.namplivi"))
        );
        assert_eq!(names("Fado.NAMPLIVI"), (at("Été.namplivi"), None));
        // A file deleted since keeps its place.
        assert_eq!(
            names("Country.namplivi"),
            (at("blues.namplivi"), at("Été.namplivi"))
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_folder_that_is_gone_has_no_neighbour() {
        let gone = scratch("gone").join("gone").join("Song.namplivi");
        assert_eq!(neighbours(&gone), Neighbours::default());
    }
}
