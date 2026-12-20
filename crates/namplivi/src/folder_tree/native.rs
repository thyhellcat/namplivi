//! The folders in wxWidgets' tree, the system's own on Windows.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use namplivi_core::chord::Chord;
use namplivi_core::folder_tree::{Change, FolderId, FolderTree};
use wxdragon::prelude::*;

pub struct View {
    pub control: TreeCtrl,
    tree: Rc<RefCell<FolderTree>>,
    root: TreeItemId,
    items: RefCell<HashMap<FolderId, TreeItemId>>,
    /// Whether the control follows the model: its events are not the user's then.
    following: Rc<Cell<bool>>,
}

impl View {
    /// The native tree takes its name from the label before it.
    pub fn new(parent: &Panel, tree: Rc<RefCell<FolderTree>>, _label: &str) -> View {
        let control = TreeCtrl::builder(parent)
            .with_style(
                TreeCtrlStyle::HasButtons
                    | TreeCtrlStyle::LinesAtRoot
                    | TreeCtrlStyle::HideRoot
                    | TreeCtrlStyle::Single,
            )
            .build();
        let root = control
            .add_root("", None, None)
            .expect("the tree's hidden root");
        View {
            control,
            tree,
            root,
            items: RefCell::default(),
            following: Rc::default(),
        }
    }

    /// The native tree moves the focus on with Tab itself.
    pub fn tab_away(&self, _chord: Chord) -> bool {
        false
    }

    pub fn on_selected(&self, selected: impl Fn(FolderId) + 'static) {
        let (control, following) = (self.control, self.following.clone());
        self.control.on_selection_changed(move |event| {
            if !following.get()
                && let Some(folder) = event.get_item().and_then(|item| folder_of(&control, &item))
            {
                selected(folder);
            }
        });
    }

    /// Calls `opens` when the user opens a folder; `false` leaves it closed.
    pub fn on_opening(&self, opens: impl Fn(FolderId) -> bool + 'static) {
        let (control, following) = (self.control, self.following.clone());
        self.control.on_item_expanding(move |event| {
            if !following.get()
                && let Some(folder) = event.get_item().and_then(|item| folder_of(&control, &item))
                && !opens(folder)
            {
                event.event.veto();
            }
        });
    }

    /// A folder found unreadable was never shown open.
    pub fn close(&self, _folder: FolderId) {}

    pub fn apply(&self, changes: &[Change]) {
        self.following.set(true);
        let tree = self.tree.borrow();
        for change in changes {
            match change {
                Change::Children { parent, gone, come } => {
                    for (_, folder) in gone {
                        self.delete(*folder);
                    }
                    for (at, folder) in come {
                        self.insert(&tree, *parent, *at, *folder);
                    }
                    // Windows asks once whether an item may open: emptied, the folder needs a new
                    // item to be opened again.
                    if let Some(emptied) = parent.filter(|p| tree.children(Some(*p)).is_empty()) {
                        let above = tree.parent(emptied);
                        let at = tree.children(above).iter().position(|id| *id == emptied);
                        self.delete(emptied);
                        self.insert(&tree, above, at.unwrap_or_default(), emptied);
                        if tree.selected() == Some(emptied) {
                            self.with(emptied, |item| self.control.select_item(item));
                        }
                    }
                }
                Change::Opens(folder) => self.with(*folder, |item| {
                    self.control
                        .set_item_has_children(item, tree.opens(*folder));
                }),
                Change::Open(folder) => self.with(*folder, |item| {
                    if !self.control.is_expanded(item) {
                        self.control.expand(item);
                    }
                }),
                Change::Select(folder) => self.with(*folder, |item| {
                    self.control.select_item(item);
                    self.control.ensure_visible(item);
                }),
            }
        }
        self.following.set(false);
    }

    fn delete(&self, folder: FolderId) {
        if let Some(item) = self.items.borrow_mut().remove(&folder) {
            self.control.delete(&item);
        }
    }

    /// Shows `folder` at the place `at` under `parent`, closed.
    fn insert(&self, tree: &FolderTree, parent: Option<FolderId>, at: usize, folder: FolderId) {
        let parent = match parent {
            Some(parent) => self.items.borrow().get(&parent).cloned(),
            None => Some(self.root.clone()),
        };
        let Some(parent) = parent else { return };
        let item = self
            .control
            .insert_item_before(&parent, at, tree.name(folder), None, None)
            .expect("a new tree item");
        self.control.set_custom_data_direct(&item, folder);
        self.control
            .set_item_has_children(&item, tree.opens(folder));
        self.items.borrow_mut().insert(folder, item);
    }

    fn with(&self, folder: FolderId, act: impl FnOnce(&TreeItemId)) {
        if let Some(item) = self.items.borrow().get(&folder) {
            act(item);
        }
    }
}

/// The folder `item` stands for; `None` for the hidden root.
fn folder_of(control: &TreeCtrl, item: &TreeItemId) -> Option<FolderId> {
    control
        .get_custom_data_direct(item)
        .and_then(|data| data.downcast_ref::<FolderId>().copied())
}
