//! The audio status's window (Ctrl+I): a list with one information per row, kept up to date while
//! the window is open. What it shows, and which row waits, is decided by [`StatusList`]; the main
//! window reads the measurements and hands them over.

use std::cell::RefCell;
use std::rc::Rc;

use namplivi_core::meter::{RowChange, StatusLine, StatusList, status_help, status_list_label};
use namplivi_core::platform::Platform;
use namplivi_core::text::t;
use wxdragon::prelude::*;

use crate::window::{answer_audio_chord, answer_emergency_mute, chord_of};

pub fn title() -> String {
    t("Audio and model status")
}

pub struct AudioStatusWindow {
    dialog: Dialog,
    list: ListBox,
    rows: RefCell<StatusList>,
    _help: crate::help_keys::Registered,
}

impl AudioStatusWindow {
    /// Builds the window over `parent`, the focus on the first of `lines`.
    pub fn new(parent: &dyn WxWidget, lines: Vec<StatusLine>) -> Rc<Self> {
        let dialog = Dialog::builder(parent, &title())
            .with_size(700, 500)
            .build();
        answer_emergency_mute(&dialog);
        let panel = Panel::builder(&dialog).build();
        panel.set_label("");
        let caption = StaticText::builder(&panel)
            .with_label(&status_list_label(crate::platform::current()))
            .build();
        let list = ListBox::builder(&panel).build();
        let close = Button::builder(&panel)
            .with_id(ID_CANCEL)
            .with_label(&t("&Close"))
            .build();
        dialog.set_escape_id(ID_CANCEL);

        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        sizer.add(&caption, 0, SizerFlag::All, 8);
        sizer.add(
            &list,
            1,
            SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right,
            8,
        );
        sizer.add(&close, 0, SizerFlag::AlignRight | SizerFlag::All, 8);
        panel.set_sizer(sizer, true);
        let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
        dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
        dialog.set_sizer(dialog_sizer, true);

        let window = Rc::new(AudioStatusWindow {
            dialog,
            list,
            rows: RefCell::new(StatusList::default()),
            _help: crate::help_keys::register(dialog, status_help),
        });
        window.update(lines);

        list.on_key_down(|event| {
            let answered = match &event {
                WindowEventData::Keyboard(key) => {
                    chord_of(&key.event).is_some_and(answer_audio_chord)
                }
                _ => false,
            };
            event.skip(!answered);
        });
        let weak = Rc::downgrade(&window);
        list.on_selection_changed(move |_| {
            if let Some(window) = weak.upgrade() {
                window.moved();
            }
        });

        dialog.centre();
        list.set_selection(0, true);
        list.set_focus();
        window
    }

    /// Shows the window until the user closes it.
    pub fn run(&self) {
        self.dialog.show_modal();
        self.dialog.destroy();
    }

    /// Shows the latest lines, the row the user is on as it was.
    pub fn update(&self, lines: Vec<StatusLine>) {
        let changes = self.rows.borrow_mut().update(lines, self.selected());
        self.apply(changes);
    }

    /// The user has gone to another row.
    fn moved(&self) {
        let Some(row) = self.selected() else { return };
        let (changes, renumbered) = self.rows.borrow_mut().moved(row);
        self.apply(changes);
        if let Some(row) = renumbered {
            // The rows inserted above moved the selection and not the row the next key starts from.
            self.list.set_selection(row_number(row), true);
        }
    }

    fn selected(&self) -> Option<usize> {
        self.list
            .get_selection()
            .and_then(|row| usize::try_from(row).ok())
    }

    fn apply(&self, changes: Vec<RowChange>) {
        for change in changes {
            match change {
                RowChange::Insert(row, text) => self.list.insert(&text, row),
                RowChange::Rewrite(row, text) => self.rewrite(row, &text),
                RowChange::Remove(row) => self.list.delete(row_number(row)),
            }
        }
    }

    fn rewrite(&self, row: usize, text: &str) {
        if crate::platform::current() == Platform::Mac {
            self.list.set_string(row_number(row), text);
            return;
        }
        // On Windows, `set_string` deletes the row and inserts it again: with the user on the last
        // row, the list then puts its focus, which a screen reader reads as the window comes back,
        // on the row before, and leaves the selection. Inserted first, the list never gets shorter.
        self.list.insert(text, row);
        self.list.delete(row_number(row + 1));
    }

    /// Whether `root` is the handle of this window, as `platform::KeyWatch` gives it.
    pub fn is(&self, root: usize) -> bool {
        self.dialog.get_handle() as usize == root
    }

    /// Puts the whole list in the clipboard: whether the clipboard took it.
    pub fn copy(&self) -> bool {
        let text = self.rows.borrow().text(self.selected());
        Clipboard::get().set_text(&text)
    }
}

fn row_number(row: usize) -> u32 {
    u32::try_from(row).expect("few rows")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_letters_are_unique_in_every_language() {
        crate::mnemonics::assert_unique_in_every_language(|| {
            vec![status_list_label(crate::platform::current()), t("&Close")]
        });
    }
}
