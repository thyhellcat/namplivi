//! The folders on a Mac: the native outline of wxWidgets' data view control, whose rows VoiceOver
//! reads, with their level and whether they are open, from AppKit itself. It is told of each row that
//! comes or goes, and of nothing else, as the chain's is.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use namplivi_core::chord::{Chord, Key};
use namplivi_core::folder_tree::{Change, FolderId, FolderTree};
use wxdragon::prelude::*;
use wxdragon::widgets::dataview::{
    CustomDataViewTreeModel, DataViewAlign, DataViewCellMode, DataViewColumn, DataViewColumnFlags,
    DataViewCtrl, DataViewItem, DataViewStyle, DataViewTextRenderer, DataViewTreeEventHandler,
    Variant, VariantType,
};

use crate::platform::{self, RowEdit};

/// What wxWidgets names a folder's item by.
struct Handle(FolderId);

/// What the model's callbacks read. The handles are freed with the model: wxWidgets keeps the
/// pointer of a folder that left the tree.
struct Shown {
    tree: Rc<RefCell<FolderTree>>,
    /// The handle of each folder, at its identifier.
    handles: RefCell<Vec<*mut Handle>>,
}

impl Shown {
    fn handle(&self, folder: FolderId) -> *mut Handle {
        let mut handles = self.handles.borrow_mut();
        while handles.len() <= folder.0 {
            let next = FolderId(handles.len());
            handles.push(Box::into_raw(Box::new(Handle(next))));
        }
        handles[folder.0]
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        for handle in self.handles.borrow_mut().drain(..) {
            // SAFETY: made by `Box::into_raw` in `handle`, and freed here alone, with the model.
            drop(unsafe { Box::from_raw(handle) });
        }
    }
}

pub struct View {
    pub control: DataViewCtrl,
    model: CustomDataViewTreeModel,
    shown: Rc<Shown>,
    /// Whether the control follows the model: its events are not the user's then.
    following: Rc<Cell<bool>>,
}

impl View {
    pub fn new(parent: &Panel, tree: Rc<RefCell<FolderTree>>, label: &str) -> View {
        let shown = Rc::new(Shown {
            tree,
            handles: RefCell::default(),
        });
        // SAFETY: every pointer handed to wxWidgets is a `Handle` that lives as long as the model.
        let model = unsafe {
            CustomDataViewTreeModel::new(
                shown.clone(),
                |s: &Rc<Shown>, item: Option<&Handle>| {
                    let parent = s.tree.borrow().parent(item?.0)?;
                    Some(s.handle(parent))
                },
                |s: &Rc<Shown>, item: Option<&Handle>| {
                    item.is_none_or(|h| s.tree.borrow().opens(h.0))
                },
                |s: &Rc<Shown>, item: Option<&Handle>| {
                    let children = s.tree.borrow().children(item.map(|h| h.0)).to_vec();
                    children.into_iter().map(|id| s.handle(id)).collect()
                },
                |s: &Rc<Shown>, item: Option<&Handle>, _column: u32| {
                    let tree = s.tree.borrow();
                    Variant::from_string(item.map_or("", |h| tree.name(h.0)))
                },
                None::<fn(&Rc<Shown>, Option<&Handle>, u32, &Variant) -> bool>,
                None::<fn(&Rc<Shown>, Option<&Handle>, u32) -> bool>,
                None::<fn(&Rc<Shown>, &Handle, &Handle, u32, bool) -> i32>,
            )
        };
        let control = DataViewCtrl::builder(parent)
            .with_style(DataViewStyle::Single | DataViewStyle::NoHeader)
            .build();
        control.append_column(DataViewColumn::new(
            "",
            DataViewTextRenderer::new(
                VariantType::String,
                DataViewCellMode::Inert,
                DataViewAlign::Left,
            ),
            0,
            300,
            DataViewAlign::Left,
            DataViewColumnFlags::Resizable,
        ));
        if let Some(column) = control.get_column(0) {
            control.set_expander_column(&column);
        }
        // A folder that opens shows its name like any other.
        model.set_container_columns(true);
        control.associate_model(&model);
        // Tab and Shift+Tab pass over the native outline otherwise.
        control.enable_focus_from_keyboard();
        platform::outline_set_label(control.get_handle(), label);
        View {
            control,
            model,
            shown,
            following: Rc::default(),
        }
    }

    /// The native outline does not move the focus on by itself.
    pub fn tab_away(&self, chord: Chord) -> bool {
        let tab = chord.key == Key::Tab && !chord.ctrl && !chord.mac_control && !chord.alt;
        if tab {
            self.control.navigate(!chord.shift);
        }
        tab
    }

    pub fn on_selected(&self, selected: impl Fn(FolderId) + 'static) {
        let (control, following) = (self.control, self.following.clone());
        self.control.on_selection_changed(move |_| {
            let item = control.get_selection();
            if !following.get()
                && let Some(folder) = item.and_then(|item| folder_of(&item))
            {
                selected(folder);
            }
        });
    }

    /// Calls `opens` when the user opened a folder, shown open on nothing until it is read. macOS
    /// asks whether a folder may open each time it shows or describes one, nobody opening it: that
    /// question is no sign of the user's.
    pub fn on_opening(&self, opens: impl Fn(FolderId) -> bool + 'static) {
        let following = self.following.clone();
        self.control.on_item_expanded(move |event| {
            if !following.get()
                && let Some(folder) = event.get_item().and_then(|item| folder_of(&item))
            {
                opens(folder);
            }
        });
    }

    /// Closes `folder`, opened and found unreadable.
    pub fn close(&self, folder: FolderId) {
        platform::outline_close(self.control.get_handle(), self.shown.handle(folder).cast());
    }

    pub fn apply(&self, changes: &[Change]) {
        self.following.set(true);
        for change in changes {
            match change {
                Change::Children { parent, gone, come } => self.children(*parent, gone, come),
                Change::Opens(folder) => {
                    // SAFETY: a handle of this model, alive as long as it.
                    unsafe {
                        self.model
                            .item_changed(self.shown.handle(*folder).cast_const())
                    };
                }
                Change::Open(folder) => {
                    if !self.is_open(Some(*folder)) {
                        self.control.expand(&self.item(*folder));
                    }
                }
                Change::Select(folder) => {
                    let item = self.item(*folder);
                    self.control.select(&item);
                    self.control.ensure_visible(&item);
                }
            }
        }
        self.following.set(false);
    }

    /// The rows under `parent` follow the model: one by one where it shows them, by a reload nobody
    /// sees where it is closed.
    fn children(
        &self,
        parent: Option<FolderId>,
        gone: &[(usize, FolderId)],
        come: &[(usize, FolderId)],
    ) {
        if self.is_open(parent) {
            let pointer = parent.map(|id| self.shown.handle(id).cast::<std::ffi::c_void>());
            let gone = gone.iter().map(|(at, _)| (pointer, RowEdit::Remove(*at)));
            let come = come.iter().map(|(at, _)| (pointer, RowEdit::Insert(*at)));
            let edits: Vec<_> = gone.chain(come).collect();
            platform::outline_edit_rows(self.control.get_handle(), &edits);
            // Still open once its last folder has left, it would not ask to be opened again.
            if let Some(emptied) = parent
                && self.shown.tree.borrow().children(parent).is_empty()
            {
                self.close(emptied);
            }
        } else if let Some((_, named)) = come.first().or(gone.first()) {
            let parent = parent.map(|id| self.shown.handle(id).cast_const());
            let child = self.shown.handle(*named).cast_const();
            // SAFETY: handles of this model, alive as long as it. wxWidgets wants a child named, and
            // reloads the parent's children whichever it is.
            unsafe { self.model.item_added(parent, child) };
        }
    }

    /// Whether the rows under `folder` are there: the first level's always are.
    fn is_open(&self, folder: Option<FolderId>) -> bool {
        folder.is_none_or(|id| {
            platform::outline_is_open(self.control.get_handle(), self.shown.handle(id).cast())
        })
    }

    fn item(&self, folder: FolderId) -> DataViewItem {
        // SAFETY: a handle of this model, alive as long as it.
        unsafe { DataViewItem::from_id_ptr(self.shown.handle(folder).cast_const()) }
    }
}

fn folder_of(item: &DataViewItem) -> Option<FolderId> {
    let handle: *const Handle = item.get_id::<Handle>()?;
    // SAFETY: wxWidgets gives back the pointers this model handed out, alive as long as it.
    Some(unsafe { (*handle).0 })
}
