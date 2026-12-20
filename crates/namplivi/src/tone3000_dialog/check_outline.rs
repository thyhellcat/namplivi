//! macOS: a list of check boxes, as the dialog's lists of choices to check use it: the gears the
//! lists are filtered by, and the models of an opened tone.
//!
//! A check-and-label native outline with every row at the first level.

use std::cell::RefCell;
use std::rc::Rc;

use wxdragon::prelude::*;
use wxdragon::widgets::dataview::{
    CustomDataViewVirtualListModel, DataViewCtrl, DataViewItem, Variant,
};

use crate::platform;

/// What the model's callbacks read and the press writes: each row's text and state.
type Rows = Rc<RefCell<Vec<(String, bool)>>>;

/// What hears a row toggled.
type Toggled = Rc<RefCell<Option<Rc<dyn Fn(usize)>>>>;

/// What hears the new state of a row Space toggled.
type Spoken = Rc<RefCell<Option<Box<dyn Fn(bool)>>>>;

#[derive(Clone)]
pub(super) struct CheckList {
    list: DataViewCtrl,
    model: Rc<RefCell<CustomDataViewVirtualListModel>>,
    rows: Rows,
    toggled: Toggled,
    /// Hears the new state of a row Space toggled: VoiceOver says nothing of a box changed by a
    /// key it did not handle itself.
    spoken: Spoken,
}

impl CheckList {
    /// Made where it is read: windows read, and Tab goes, in the order they are made.
    pub(super) fn new(panel: &Panel) -> CheckList {
        let rows: Rows = Rc::new(RefCell::new(Vec::new()));
        let toggled: Toggled = Rc::new(RefCell::new(None));
        let model = CustomDataViewVirtualListModel::new(
            0,
            (rows.clone(), toggled.clone()),
            |(rows, _): &(Rows, Toggled), row, _column| match rows.borrow().get(row) {
                Some((text, checked)) => Variant::from_check_icon_text(text, *checked),
                None => Variant::from_check_icon_text("", false),
            },
            // A press on a box, by a click or VoiceOver: VoiceOver reads the box itself after
            // its own press, so nothing is said.
            Some(
                |(rows, toggled): &(Rows, Toggled), row: usize, _column, value: &Variant| {
                    let Some((_, state)) = value.get_check_icon_text() else {
                        return false;
                    };
                    let mut rows = rows.borrow_mut();
                    let Some(shown) = rows.get_mut(row) else {
                        return false;
                    };
                    shown.1 = state == 1;
                    drop(rows);
                    let heard = toggled.borrow().clone();
                    if let Some(toggled) = heard {
                        toggled(row);
                    }
                    // Not stored by wxWidgets: nothing is redrawn from inside the press, and the
                    // outline shows the state the rows now hold.
                    false
                },
            ),
            None::<fn(&(Rows, Toggled), usize, usize) -> Option<_>>,
            None::<fn(&(Rows, Toggled), usize, usize) -> bool>,
        );
        let list = crate::check_outline::check_outline(panel, |list| {
            list.associate_model(&model);
        });
        CheckList {
            list,
            model: Rc::new(RefCell::new(model)),
            rows,
            toggled,
            spoken: Rc::new(RefCell::new(None)),
        }
    }

    pub(super) fn control(&self) -> DataViewCtrl {
        self.list
    }

    /// Names the list for VoiceOver: the caption beside it in the dialog is not tied to it.
    pub(super) fn set_label(&self, label: &str) {
        platform::outline_set_label(self.list.get_handle(), label);
    }

    /// `spoken` hears the new state of each row Space toggles.
    pub(super) fn on_space_toggled(&self, spoken: impl Fn(bool) + 'static) {
        *self.spoken.borrow_mut() = Some(Box::new(spoken));
    }

    /// The rows in place of those shown, each checked or not; the focus stays on the same place,
    /// or the last row if there are fewer, otherwise the first.
    pub(super) fn set_rows(&self, rows: &[(String, bool)]) {
        let focused = self.focused();
        *self.rows.borrow_mut() = rows.to_vec();
        self.model.borrow_mut().reset(rows.len());
        if !rows.is_empty() {
            self.select(focused.unwrap_or(0).min(rows.len() - 1));
        }
    }

    /// No row: the next rows put the focus on their first.
    pub(super) fn clear(&self) {
        self.set_rows(&[]);
    }

    pub(super) fn checked(&self) -> Vec<bool> {
        self.rows
            .borrow()
            .iter()
            .map(|(_, checked)| *checked)
            .collect()
    }

    /// Checks row `item`, or clears it, unsaid.
    pub(super) fn check(&self, item: usize, checked: bool) {
        if let Some(row) = self.rows.borrow_mut().get_mut(item) {
            row.1 = checked;
        }
        self.model.borrow().row_value_changed(item, 0);
    }

    /// The row the focus is on, if any.
    pub(super) fn focused(&self) -> Option<usize> {
        self.list
            .get_selected_row()
            .filter(|row| *row < self.rows.borrow().len())
    }

    /// Selects row `item` and puts the list's focus on it.
    pub(super) fn select(&self, item: usize) {
        self.list.select_row(item);
        // SAFETY: a virtual list's item is its row plus one, a number wxWidgets never reads
        // through.
        let item = unsafe { DataViewItem::from_id_ptr((item + 1) as *const u8) };
        self.list.ensure_visible(&item);
    }

    /// Space on the focused row toggles it here, the native outline leaving Space to the
    /// application, then `spoken` hears its new state; a press on a box toggles it natively.
    /// `toggled` hears the row either way. `key_down` hears every other key pressed first, with
    /// its code, and says whether it took it.
    pub(super) fn bind(
        &self,
        toggled: impl Fn(usize) + 'static,
        key_down: impl Fn(i32) -> bool + 'static,
    ) {
        let toggled: Rc<dyn Fn(usize)> = Rc::new(toggled);
        *self.toggled.borrow_mut() = Some(toggled.clone());
        let me = self.clone();
        self.list.on_key_down(move |event| {
            if let WindowEventData::Keyboard(key) = &event {
                let plain =
                    !key.event.control_down() && !key.event.alt_down() && !key.event.shift_down();
                let code = key.get_key_code();
                if plain && code == Some(WXK_SPACE) {
                    event.skip(false);
                    if let Some(item) = me.focused() {
                        let now = me.toggle(item);
                        toggled(item);
                        if let Some(spoken) = me.spoken.borrow().as_ref() {
                            spoken(now);
                        }
                    }
                    return;
                }
                if code.is_some_and(&key_down) {
                    event.skip(false);
                    return;
                }
            }
            event.skip(true);
        });
    }

    /// Enter on the list: `entered` hears it, from the key and not from the row's activation,
    /// which a double click also sends.
    pub(super) fn on_enter(&self, entered: impl Fn() + 'static) {
        super::answer_enter_press(&self.list, entered);
    }

    /// Toggles row `item`: its new state.
    fn toggle(&self, item: usize) -> bool {
        let now = {
            let mut rows = self.rows.borrow_mut();
            let Some(row) = rows.get_mut(item) else {
                return false;
            };
            row.1 = !row.1;
            row.1
        };
        self.model.borrow().row_value_changed(item, 0);
        now
    }
}
