//! The folders a tree shows, from the computer's drives down, as they are read one folder at a time.
//! A folder not read yet is shown as one that opens. The tree follows the [`Change`]s it is given,
//! one by one, and never shows a folder at another place than this model does.

use std::ffi::{OsStr, OsString};
use std::path::{Component, Path, PathBuf};

use crate::paths::same_name;

/// Names a folder of the tree; never given to another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FolderId(pub usize);

/// A folder found in another: its name, and whether it opens on folders of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subfolder {
    pub name: OsString,
    pub opens: bool,
}

#[derive(Debug)]
struct Folder {
    path: PathBuf,
    name: String,
    parent: Option<FolderId>,
    children: Vec<FolderId>,
    opens: bool,
    read: bool,
}

/// What the tree must show to follow the model, in this order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// The children of `parent`, `None` for the first level: those at the places `gone`, from the
    /// last to the first, leave; then `come` take the places given, from the first to the last.
    Children {
        parent: Option<FolderId>,
        gone: Vec<(usize, FolderId)>,
        come: Vec<(usize, FolderId)>,
    },
    /// Whether the folder opens changed.
    Opens(FolderId),
    /// The folder is to be shown open.
    Open(FolderId),
    Select(FolderId),
}

#[derive(Debug, Default)]
pub struct FolderTree {
    /// Every folder ever shown, at its identifier.
    folders: Vec<Folder>,
    roots: Vec<FolderId>,
    selected: Option<FolderId>,
}

impl FolderTree {
    /// The tree of `drives`, each a path and the name it is shown by, and what shows them.
    pub fn new(drives: Vec<(PathBuf, String)>) -> (FolderTree, Vec<Change>) {
        let mut tree = FolderTree::default();
        let come = drives
            .into_iter()
            .enumerate()
            .map(|(at, (path, name))| (at, tree.add(path, name, None, true)))
            .collect::<Vec<_>>();
        tree.roots = come.iter().map(|(_, id)| *id).collect();
        let shown = Change::Children {
            parent: None,
            gone: Vec::new(),
            come,
        };
        (tree, vec![shown])
    }

    pub fn path(&self, id: FolderId) -> &Path {
        &self.folders[id.0].path
    }

    pub fn name(&self, id: FolderId) -> &str {
        &self.folders[id.0].name
    }

    pub fn parent(&self, id: FolderId) -> Option<FolderId> {
        self.folders[id.0].parent
    }

    /// The folders shown under `id`, the drives for `None`.
    pub fn children(&self, id: Option<FolderId>) -> &[FolderId] {
        match id {
            Some(id) => &self.folders[id.0].children,
            None => &self.roots,
        }
    }

    pub fn opens(&self, id: FolderId) -> bool {
        self.folders[id.0].opens
    }

    /// Whether what the folder holds has been read.
    pub fn is_read(&self, id: FolderId) -> bool {
        self.folders[id.0].read
    }

    /// Whether the folder is at the first level: a whole drive.
    pub fn is_drive(&self, id: FolderId) -> bool {
        self.parent(id).is_none()
    }

    pub fn selected(&self) -> Option<FolderId> {
        self.selected
    }

    /// The user selected `id` in the tree.
    pub fn select(&mut self, id: FolderId) {
        self.selected = Some(id);
    }

    /// The folder `path`, an absolute one, shown and selected, its parents open: those the tree
    /// does not know yet come alone, the folders beside them once their parent is read. Gives what
    /// the tree must show, and the folders to read, from the drive down, each with the name of the
    /// one of them that `path` goes through.
    pub fn show(&mut self, path: &Path) -> (Vec<Change>, Vec<(FolderId, OsString)>) {
        let mut changes = Vec::new();
        let mut at = self.drive_of(path, &mut changes);
        let below: Vec<OsString> = path
            .components()
            .skip(self.path(at).components().count())
            .filter_map(|part| match part {
                Component::Normal(name) => Some(name.to_os_string()),
                _ => None,
            })
            .collect();
        let mut to_read = Vec::new();
        for name in below {
            let child = match self.child_named(at, &name) {
                Some(child) => child,
                None => self.insert(at, &name, &mut changes),
            };
            changes.push(Change::Open(at));
            to_read.push((at, name));
            at = child;
        }
        if self.selected != Some(at) {
            self.selected = Some(at);
            changes.push(Change::Select(at));
        }
        (changes, to_read)
    }

    /// What `id` holds, as it has just been read, in any order. A selection in a folder that is
    /// gone goes to `id`.
    pub fn read(&mut self, id: FolderId, mut found: Vec<Subfolder>) -> Vec<Change> {
        found.sort_by_key(|f| order(&f.name.to_string_lossy()));
        let mut changes = Vec::new();
        let gone: Vec<(usize, FolderId)> = self.folders[id.0]
            .children
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, child)| !found.iter().any(|f| self.is_named(**child, &f.name)))
            .map(|(at, child)| (at, *child))
            .collect();
        self.leave(id, &gone, &mut changes);
        let mut come = Vec::new();
        for Subfolder { name, opens } in found {
            match self.child_named(id, &name) {
                // Once read, a folder knows by itself whether it opens.
                Some(child) if self.is_read(child) || self.opens(child) == opens => {}
                // Shown open on the folder the user is in: it opens, whatever was seen of it.
                Some(child) if !self.folders[child.0].children.is_empty() => {}
                Some(child) => {
                    self.folders[child.0].opens = opens;
                    changes.push(Change::Opens(child));
                }
                None => come.push(self.add_child(id, &name, opens)),
            }
        }
        let opens = !self.folders[id.0].children.is_empty();
        if !gone.is_empty() || !come.is_empty() {
            changes.push(Change::Children {
                parent: Some(id),
                gone,
                come: self.places(id, &come),
            });
        }
        let folder = &mut self.folders[id.0];
        folder.read = true;
        if folder.opens != opens {
            folder.opens = opens;
            changes.push(Change::Opens(id));
        }
        changes
    }

    /// Nothing of `id` could be read and what was shown in it is not there: an absent drive. It can
    /// be opened again, once its disk is back.
    pub fn absent(&mut self, id: FolderId) -> Vec<Change> {
        let mut changes = Vec::new();
        let gone: Vec<(usize, FolderId)> = self.folders[id.0]
            .children
            .iter()
            .copied()
            .enumerate()
            .rev()
            .collect();
        self.folders[id.0].read = false;
        self.leave(id, &gone, &mut changes);
        if !gone.is_empty() {
            changes.push(Change::Children {
                parent: Some(id),
                gone,
                come: Vec::new(),
            });
        }
        if !self.folders[id.0].opens {
            self.folders[id.0].opens = true;
            changes.push(Change::Opens(id));
        }
        changes
    }

    fn add(
        &mut self,
        path: PathBuf,
        name: String,
        parent: Option<FolderId>,
        opens: bool,
    ) -> FolderId {
        self.folders.push(Folder {
            path,
            name,
            parent,
            children: Vec::new(),
            opens,
            read: false,
        });
        FolderId(self.folders.len() - 1)
    }

    /// Adds `name` to the children of `parent`, at its place in their order.
    fn add_child(&mut self, parent: FolderId, name: &OsStr, opens: bool) -> FolderId {
        let path = self.path(parent).join(name);
        let name = name.to_string_lossy().into_owned();
        let place = order(&name);
        let at = self.folders[parent.0]
            .children
            .partition_point(|child| order(self.name(*child)) < place);
        let id = self.add(path, name, Some(parent), opens);
        self.folders[parent.0].children.insert(at, id);
        id
    }

    /// The place of each of `children` among those of `parent`, from the first to the last.
    fn places(&self, parent: FolderId, children: &[FolderId]) -> Vec<(usize, FolderId)> {
        self.folders[parent.0]
            .children
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, child)| children.contains(child))
            .collect()
    }

    /// Takes `gone` out of the children of `id`, and the selection out of them.
    fn leave(&mut self, id: FolderId, gone: &[(usize, FolderId)], changes: &mut Vec<Change>) {
        let mut above = std::iter::successors(self.selected, |at| self.parent(*at));
        if above.any(|at| gone.iter().any(|(_, child)| *child == at)) {
            self.selected = Some(id);
            changes.push(Change::Select(id));
        }
        for (at, _) in gone {
            self.folders[id.0].children.remove(*at);
        }
    }

    /// Shows the folder `name` in `parent`, where it was not known.
    fn insert(&mut self, parent: FolderId, name: &OsStr, changes: &mut Vec<Change>) -> FolderId {
        let child = self.add_child(parent, name, true);
        changes.push(Change::Children {
            parent: Some(parent),
            gone: Vec::new(),
            come: self.places(parent, &[child]),
        });
        if !self.opens(parent) {
            self.folders[parent.0].opens = true;
            changes.push(Change::Opens(parent));
        }
        child
    }

    /// The drive `path` is on, the innermost when one is mounted in another. One the system did not
    /// list, such as a network folder without a letter, is added.
    fn drive_of(&mut self, path: &Path, changes: &mut Vec<Change>) -> FolderId {
        let holds = |id: &FolderId| {
            let mut parts = path.components();
            self.path(*id).components().all(|part| {
                parts
                    .next()
                    .is_some_and(|other| same_name(part.as_os_str(), other.as_os_str()))
            })
        };
        let depth = |id: &FolderId| self.path(*id).components().count();
        let known = self.roots.iter().copied().filter(holds).max_by_key(depth);
        if let Some(known) = known {
            return known;
        }
        let root: PathBuf = path
            .components()
            .take_while(|part| matches!(part, Component::Prefix(_) | Component::RootDir))
            .collect();
        let name = drive_name(&root);
        let id = self.add(root, name, None, true);
        changes.push(Change::Children {
            parent: None,
            gone: Vec::new(),
            come: vec![(self.roots.len(), id)],
        });
        self.roots.push(id);
        id
    }

    fn child_named(&self, parent: FolderId, name: &OsStr) -> Option<FolderId> {
        self.folders[parent.0]
            .children
            .iter()
            .copied()
            .find(|child| self.is_named(*child, name))
    }

    fn is_named(&self, id: FolderId, name: &OsStr) -> bool {
        same_name(OsStr::new(self.name(id)), name)
    }
}

/// How a drive is shown when the system gives it no name of its own: its path, without the
/// separator that ends it.
pub fn drive_name(root: &Path) -> String {
    let text = root.display().to_string();
    match text.trim_end_matches(std::path::MAIN_SEPARATOR) {
        "" => text,
        name => name.to_string(),
    }
}

/// The order of the folders of one parent, as a browser's list orders its files.
fn order(name: &str) -> String {
    name.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The system's first drive.
    fn drive() -> PathBuf {
        PathBuf::from(if cfg!(windows) { r"C:\" } else { "/" })
    }

    fn below(parts: &[&str]) -> PathBuf {
        parts.iter().fold(drive(), |path, part| path.join(part))
    }

    /// Each opens, unless its name ends with "leaf".
    fn folders(names: &[&str]) -> Vec<Subfolder> {
        names
            .iter()
            .map(|name| Subfolder {
                name: name.into(),
                opens: !name.ends_with("leaf"),
            })
            .collect()
    }

    /// A tree that shows what it is told, as a window's does.
    #[derive(Default)]
    struct Shown {
        children: std::collections::HashMap<Option<FolderId>, Vec<FolderId>>,
        selected: Option<FolderId>,
        open: Vec<FolderId>,
    }

    impl Shown {
        fn follow(&mut self, changes: &[Change]) {
            for change in changes {
                match change {
                    Change::Children { parent, gone, come } => {
                        let children = self.children.entry(*parent).or_default();
                        for (at, id) in gone {
                            assert_eq!(children.remove(*at), *id);
                            assert_ne!(self.selected, Some(*id), "gone while selected");
                        }
                        for (at, id) in come {
                            children.insert(*at, *id);
                        }
                    }
                    Change::Opens(_) => {}
                    Change::Open(id) => {
                        assert!(!self.children[&Some(*id)].is_empty(), "opened on nothing");
                        self.open.push(*id);
                    }
                    Change::Select(id) => self.selected = Some(*id),
                }
            }
        }

        /// Each folder under `of` by its name: `*` when selected, `+` when it opens on nothing
        /// shown yet, then the folders in it, in brackets.
        fn text(&self, tree: &FolderTree, of: Option<FolderId>) -> String {
            let children = self.children.get(&of).cloned().unwrap_or_default();
            assert_eq!(children, tree.children(of), "the tree and the model agree");
            let one = |id: &FolderId| {
                let mut text = tree.name(*id).to_string();
                if self.selected == Some(*id) {
                    text.push('*');
                }
                let inside = self.text(tree, Some(*id));
                if inside.is_empty() {
                    if tree.opens(*id) {
                        text.push('+');
                    }
                } else {
                    assert!(tree.opens(*id), "{text} holds folders and does not open");
                    text.push_str(&format!("({inside})"));
                }
                text
            };
            children.iter().map(one).collect::<Vec<_>>().join(" ")
        }
    }

    fn on_the_drive() -> (FolderTree, Shown) {
        let (tree, changes) = FolderTree::new(vec![(drive(), "Main".into())]);
        let mut shown = Shown::default();
        shown.follow(&changes);
        (tree, shown)
    }

    #[test]
    fn a_folder_is_shown_at_once_down_from_its_drive_and_those_beside_it_as_they_are_read() {
        let (mut tree, mut shown) = on_the_drive();
        assert_eq!(shown.text(&tree, None), "Main+");
        let (changes, to_read) = tree.show(&below(&["music", "tones"]));
        shown.follow(&changes);
        assert_eq!(shown.text(&tree, None), "Main(music(tones*+))");
        let paths: Vec<&Path> = to_read.iter().map(|(id, _)| tree.path(*id)).collect();
        assert_eq!(paths, [drive(), below(&["music"])]);
        assert_eq!(shown.open, [to_read[0].0, to_read[1].0]);

        shown.follow(&tree.read(to_read[0].0, folders(&["Zoom", "Music", "apps leaf"])));
        shown.follow(&tree.read(to_read[1].0, folders(&["tones leaf", "tones", "amps"])));
        assert_eq!(
            shown.text(&tree, None),
            "Main(apps leaf music(amps+ tones*+ tones leaf) Zoom+)"
        );
        let selected = tree.selected().expect("a selection");
        assert_eq!(tree.path(selected), below(&["music", "tones"]));
    }

    #[test]
    fn a_folder_that_is_not_there_gives_the_selection_to_the_nearest_one_that_is() {
        let (mut tree, mut shown) = on_the_drive();
        let (changes, to_read) = tree.show(&below(&["music", "gone", "deeper"]));
        shown.follow(&changes);
        shown.follow(&tree.read(to_read[0].0, folders(&["music"])));
        shown.follow(&tree.read(to_read[1].0, folders(&["tones"])));
        assert_eq!(shown.text(&tree, None), "Main(music*(tones+))");
        assert_eq!(tree.selected(), Some(to_read[1].0));
        // Read once more, it is the same: nothing to show.
        assert_eq!(tree.read(to_read[1].0, folders(&["tones"])), []);
    }

    #[test]
    fn a_folder_without_folders_no_longer_opens_and_an_absent_drive_can_be_tried_again() {
        let (mut tree, mut shown) = on_the_drive();
        let (changes, to_read) = tree.show(&below(&["music", "tones"]));
        shown.follow(&changes);
        let (main, music) = (to_read[0].0, to_read[1].0);
        shown.follow(&tree.read(music, vec![]));
        assert_eq!(shown.text(&tree, None), "Main(music*)");
        assert!(tree.is_read(music) && !tree.is_drive(music));
        shown.follow(&tree.absent(main));
        assert_eq!(shown.text(&tree, None), "Main*+");
        assert!(!tree.is_read(main) && tree.is_drive(main));
    }

    #[test]
    fn a_drive_is_itself_shown_and_one_the_system_does_not_list_is_added() {
        let (mut tree, mut shown) = on_the_drive();
        let (changes, to_read) = tree.show(&drive());
        shown.follow(&changes);
        assert_eq!(shown.text(&tree, None), "Main*+");
        assert_eq!(to_read, []);

        let (other, expected) = if cfg!(windows) {
            (r"\\studio\sounds\amps", r"Main+ \\studio\sounds(amps*+)")
        } else {
            ("/Volumes/amps", "Main(Volumes(amps*+))")
        };
        shown.follow(&tree.show(Path::new(other)).0);
        assert_eq!(shown.text(&tree, None), expected);
        assert_eq!(drive_name(&drive()), if cfg!(windows) { "C:" } else { "/" });
    }

    #[test]
    fn a_folder_is_under_the_innermost_drive_that_holds_it() {
        let inner = below(&["mount", "disk"]);
        let (mut tree, changes) = FolderTree::new(vec![
            (drive(), "Main".into()),
            (inner.clone(), "Disk".into()),
        ]);
        let mut shown = Shown::default();
        shown.follow(&changes);
        shown.follow(&tree.show(&inner.join("amps")).0);
        assert_eq!(shown.text(&tree, None), "Main+ Disk(amps*+)");
    }
}
