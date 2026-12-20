//! A tree of the computer's folders, down from its drives, to choose one in a window. Moving in it
//! reads no file, only the names of the folders, off the UI thread: a slow disk or an absent drive
//! never holds the window. The folders the system hides are left out, except those the folder
//! shown is in.
//!
//! The window calls [`FolderPicker::pulse`] from its timer, and reads what the user chose when they
//! leave the tree.

use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use namplivi_core::chord::Chord;
use namplivi_core::folder_tree::{Change, FolderId, FolderTree, Subfolder};
use namplivi_core::paths::same_name;
use namplivi_core::text::{fill, t};
use wxdragon::prelude::*;

use crate::platform;

#[cfg(not(target_os = "macos"))]
mod native;
#[cfg(not(target_os = "macos"))]
use native::View;
#[cfg(target_os = "macos")]
mod outline;
#[cfg(target_os = "macos")]
use outline::View;

/// How long a folder is read before the user is told: a shorter reading says nothing of itself.
pub const READING_SAID_AFTER: Duration = Duration::from_millis(1000);

/// How long the folders found in one are looked into, all together, to tell which of them hold
/// folders. Past it, the others are shown as opening, which is known once the user opens them.
const LOOKED_INTO_FOR: Duration = Duration::from_millis(300);

/// What was found in a folder.
enum Found {
    Folders(Vec<Subfolder>),
    /// Neither the folder nor the one shown in it is there.
    Absent,
    /// Why the folder cannot be read.
    Unreadable(String),
}

struct Listing {
    folder: FolderId,
    found: Found,
}

/// A folder the user opens, being read.
struct Opening {
    folder: FolderId,
    since: Instant,
    said: bool,
}

pub struct FolderPicker {
    tree: Rc<RefCell<FolderTree>>,
    view: View,
    listings: Receiver<Listing>,
    lister: Sender<Listing>,
    opening: RefCell<Vec<Opening>>,
    /// The folder the window read last, as far as the tree knows.
    settled: Cell<Option<FolderId>>,
}

impl FolderPicker {
    /// The tree in `parent`, on the drives, nothing selected. `label` names it.
    pub fn new(parent: &Panel, label: &str) -> Rc<FolderPicker> {
        let (tree, drives) = FolderTree::new(platform::drives());
        // The control starts on nothing, then is told of the drives, as of any change.
        let shown = Rc::new(RefCell::new(FolderTree::default()));
        let view = View::new(parent, shown.clone(), label);
        *shown.borrow_mut() = tree;
        view.apply(&drives);
        let (lister, listings) = mpsc::channel();
        let picker = Rc::new(FolderPicker {
            tree: shown,
            view,
            listings,
            lister,
            opening: RefCell::default(),
            settled: Cell::new(None),
        });
        let opens = Rc::downgrade(&picker);
        picker
            .view
            .on_opening(move |folder| opens.upgrade().is_none_or(|picker| picker.opens(folder)));
        picker
    }

    /// The control, for the window's layout and its help.
    pub fn control(&self) -> &(impl WxWidget + WindowEvents + use<>) {
        &self.view.control
    }

    /// Calls `moved` when the user selects another folder, with its path.
    pub fn on_moved(&self, moved: impl Fn(&Path) + 'static) {
        let tree = self.tree.clone();
        self.view.on_selected(move |folder| {
            tree.borrow_mut().select(folder);
            let path = tree.borrow().path(folder).to_path_buf();
            moved(&path);
        });
    }

    pub fn has_focus(&self) -> bool {
        self.view.control.has_focus()
    }

    /// Tab or Shift+Tab, without another modifier, moves the focus on where the native control does
    /// not do it: whether `chord` was one.
    pub fn tab_away(&self, chord: Chord) -> bool {
        self.view.tab_away(chord)
    }

    /// The folder selected.
    pub fn selected(&self) -> Option<PathBuf> {
        let tree = self.tree.borrow();
        tree.selected()
            .map(|folder| tree.path(folder).to_path_buf())
    }

    /// The folder the user went to and the window has not read, unless it is a whole drive: reading
    /// one takes so long that it is never done without being asked for.
    pub fn left_on(&self) -> Option<PathBuf> {
        let tree = self.tree.borrow();
        let folder = tree.selected()?;
        (self.settled.get() != Some(folder) && !tree.is_drive(folder))
            .then(|| tree.path(folder).to_path_buf())
    }

    /// Brings the tree to `folder`, which the window reads, its parents open. Nothing waits for the
    /// disk: the folders beside it come as they are read.
    pub fn show(&self, folder: &Path) {
        let (changes, to_read) = self.tree.borrow_mut().show(folder);
        self.view.apply(&changes);
        self.settled.set(self.tree.borrow().selected());
        let to_read: Vec<_> = to_read
            .into_iter()
            .map(|(id, through)| (id, self.tree.borrow().path(id).to_path_buf(), through))
            .collect();
        let lister = self.lister.clone();
        std::thread::spawn(move || {
            for (folder, path, through) in to_read {
                let found = match subfolders(&path, Some(&through)) {
                    Ok(found) => Found::Folders(found),
                    // A folder the user may go through and not list.
                    Err(_) if path.join(&through).is_dir() => continue,
                    Err(_) => Found::Absent,
                };
                let ends = matches!(found, Found::Absent);
                if lister.send(Listing { folder, found }).is_err() || ends {
                    return;
                }
            }
        });
    }

    /// Shows the folders read since the last call. Gives what the user must be told: that the folder
    /// they open takes long to read, or why it cannot be read.
    pub fn pulse(&self) -> Option<String> {
        let mut told = None;
        while let Ok(Listing { folder, found }) = self.listings.try_recv() {
            let asked = {
                let mut opening = self.opening.borrow_mut();
                let at = opening.iter().position(|o| o.folder == folder);
                at.map(|at| opening.remove(at)).is_some()
            };
            let before = self.tree.borrow().selected();
            let mut changes = match found {
                Found::Folders(found) => self.tree.borrow_mut().read(folder, found),
                Found::Absent => self.tree.borrow_mut().absent(folder),
                Found::Unreadable(reason) => {
                    self.view.close(folder);
                    told = Some(reason);
                    continue;
                }
            };
            let tree = self.tree.borrow();
            if tree.selected() != before && self.settled.get() == before {
                self.settled.set(tree.selected());
            }
            // Opened behind a user who went on, it would say so from elsewhere.
            if asked && tree.selected() == Some(folder) && !tree.children(Some(folder)).is_empty() {
                changes.push(Change::Open(folder));
            }
            drop(tree);
            self.view.apply(&changes);
        }
        if let Some(slow) = (self.opening.borrow_mut().iter_mut())
            .find(|o| !o.said && o.since.elapsed() >= READING_SAID_AFTER)
        {
            slow.said = true;
            told = told.or_else(|| Some(t("Reading the folder…")));
        }
        told
    }

    /// The user opens `folder`: whether it holds what it was read to hold. One not read yet is read,
    /// and shown open then.
    fn opens(&self, folder: FolderId) -> bool {
        let read = self.tree.borrow().is_read(folder);
        if self.opening.borrow().iter().any(|o| o.folder == folder) {
            return read;
        }
        if !read {
            self.opening.borrow_mut().push(Opening {
                folder,
                since: Instant::now(),
                said: false,
            });
        }
        let path = self.tree.borrow().path(folder).to_path_buf();
        let lister = self.lister.clone();
        std::thread::spawn(move || {
            let found = match subfolders(&path, None) {
                Ok(found) => Found::Folders(found),
                // What it held stays shown: the user is not waiting for it.
                Err(_) if read => return,
                Err(error) => Found::Unreadable(unreadable(&path, &error)),
            };
            let _ = lister.send(Listing { folder, found });
        });
        read
    }
}

/// Why the folder `path` cannot be read, for the user.
pub fn unreadable(path: &Path, error: &std::io::Error) -> String {
    let path = path.display().to_string();
    match error.kind() {
        std::io::ErrorKind::NotFound => fill(&t("Folder not found: {0}"), &[&path]),
        std::io::ErrorKind::PermissionDenied => {
            fill(&t("Access to this folder is denied: {0}"), &[&path])
        }
        _ => fill(
            &t("This folder cannot be read: {0}. {1}"),
            &[&path, &error.to_string()],
        ),
    }
}

/// The folders of `path` that the system shows, and `through` even when it hides it.
fn subfolders(path: &Path, through: Option<&OsStr>) -> std::io::Result<Vec<Subfolder>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        if is_shown_folder(&entry) {
            names.push(entry.file_name());
        }
    }
    if let Some(through) = through
        && !names.iter().any(|name| same_name(name, through))
        && path.join(through).is_dir()
    {
        names.push(through.to_os_string());
    }
    let until = Instant::now() + LOOKED_INTO_FOR;
    Ok(names
        .into_iter()
        .map(|name| Subfolder {
            opens: holds_folders(&path.join(&name), until),
            name,
        })
        .collect())
}

/// Whether `path` holds a folder the system shows; taken to when it is not known by `until`, or
/// cannot be read: opening it then says why.
fn holds_folders(path: &Path, until: Instant) -> bool {
    if Instant::now() >= until {
        return true;
    }
    let Ok(mut entries) = std::fs::read_dir(path) else {
        return true;
    };
    entries.any(|entry| Instant::now() >= until || entry.is_ok_and(|entry| is_shown_folder(&entry)))
}

/// Whether `entry` is a folder, or a link to one, that the system shows.
fn is_shown_folder(entry: &std::fs::DirEntry) -> bool {
    let folder = match entry.file_type() {
        Ok(kind) if kind.is_symlink() => entry.path().is_dir(),
        Ok(kind) => kind.is_dir(),
        Err(_) => false,
    };
    folder && !platform::is_hidden(entry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use namplivi_core::text::with_locale;

    fn fresh(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("namplivi-folders-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("a folder of the test");
        root
    }

    /// Hides `folder` as the system's file manager would not show it.
    fn hide(folder: &Path) {
        let (program, flag) = if cfg!(windows) {
            ("attrib", "+h")
        } else {
            ("chflags", "hidden")
        };
        let hidden = std::process::Command::new(program)
            .arg(flag)
            .arg(folder)
            .status()
            .expect("the system's own command");
        assert!(hidden.success(), "{program}: {hidden}");
    }

    #[test]
    fn the_folders_listed_are_those_the_system_shows_each_told_whether_it_opens() {
        let root = fresh("listed");
        for folder in ["amps/clean", "rooms", "secret", "cabs/secret"] {
            std::fs::create_dir_all(root.join(folder)).expect("a folder");
        }
        std::fs::write(root.join("crunch.nam"), "{}").expect("a file");
        std::fs::write(root.join("rooms").join("hall.wav"), "").expect("a file");
        hide(&root.join("secret"));
        hide(&root.join("cabs").join("secret"));
        let listed = |through: Option<&str>| {
            let mut found: Vec<(String, bool)> = subfolders(&root, through.map(OsStr::new))
                .expect("a folder that can be read")
                .into_iter()
                .map(|f| (f.name.to_string_lossy().into_owned(), f.opens))
                .collect();
            found.sort();
            found
        };
        let shown = [
            ("amps".to_string(), true),
            ("cabs".to_string(), false),
            ("rooms".to_string(), false),
        ];
        assert_eq!(listed(None), shown);
        assert_eq!(listed(Some("gone")), shown);
        // The folder in force may be in a hidden one.
        assert_eq!(
            listed(Some("secret")),
            [&shown[..], &[("secret".to_string(), false)]].concat()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_folder_that_cannot_be_read_says_why() {
        with_locale("en", || {
            let path = Path::new("gone");
            let error = subfolders(path, None).expect_err("no such folder");
            assert_eq!(unreadable(path, &error), "Folder not found: gone");
            let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
            assert_eq!(
                unreadable(path, &denied),
                "Access to this folder is denied: gone"
            );
        });
    }

    #[test]
    fn the_drives_hold_the_temporary_folder() {
        let drives = platform::drives();
        let temporary = std::env::temp_dir();
        assert!(
            drives.iter().any(|(root, _)| temporary.starts_with(root)),
            "{drives:?}"
        );
        assert!(
            drives.iter().all(|(_, name)| !name.is_empty()),
            "{drives:?}"
        );
    }
}
