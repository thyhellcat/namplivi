//! The text field that shows a setting's value and takes a typed one, the same in the settings pane,
//! in the compact row and in the tuner. It tells the text the user typed from the value Namplivi shows: while a typed
//! text waits to be accepted, undo is the field's; otherwise it is the chain's.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use namplivi_core::platform::Platform;
use wxdragon::prelude::*;

use crate::platform;

/// More than any value with its unit.
const MAX_LENGTH: usize = 64;

#[derive(Clone)]
pub struct ValueField {
    pub control: TextCtrl,
    state: Rc<State>,
}

#[derive(Default)]
struct State {
    /// The value's text, as last shown.
    shown: RefCell<String>,
    /// The field holds a text the user typed, not yet accepted.
    typed: Cell<bool>,
    /// A value is being written: the field's change is not the user's.
    showing: Cell<bool>,
}

impl ValueField {
    /// An empty field in `parent`, which answers Enter and Tab through its own handlers.
    pub fn new(parent: &Panel) -> ValueField {
        let control = TextCtrl::builder(parent)
            .with_style(TextCtrlStyle::ProcessEnter | TextCtrlStyle::ProcessTab)
            .build();
        control.set_max_length(MAX_LENGTH);
        let state = Rc::new(State::default());
        let changed = state.clone();
        control.on_text_changed(move |_| {
            if !changed.showing.get() {
                changed
                    .typed
                    .set(is_typed(&control.get_value(), &changed.shown.borrow()));
            }
        });
        ValueField { control, state }
    }

    /// Shows `text`, the setting's value, in place of what the field holds. Undo in the field never
    /// brings back what it held before.
    pub fn show(&self, text: &str) {
        self.state.typed.set(false);
        *self.state.shown.borrow_mut() = text.to_string();
        if self.text() != text {
            platform::say_value_left_unsaid(self.control.get_handle());
            self.state.showing.set(true);
            self.control.change_value(text);
            self.state.showing.set(false);
        }
        platform::forget_typing(self.control.get_handle());
    }

    /// Shows `text` as [`ValueField::show`] does, selected if it changes while the field is `focused`:
    /// typing then replaces it.
    pub fn show_selected(&self, text: &str, focused: bool) {
        let changes = self.text() != text;
        self.show(text);
        if changes && focused {
            self.control.select_all();
        }
    }

    /// Whether the field holds a text the user typed and that waits to be accepted.
    pub fn has_typed(&self) -> bool {
        self.state.typed.get()
    }

    /// Gives up the text typed: the next value shown replaces it.
    pub fn give_up_typed(&self) {
        self.state.typed.set(false);
    }

    pub fn text(&self) -> String {
        self.control.get_value()
    }
}

/// Whether `text`, after an edit by the user, waits to be accepted in a field that shows the value
/// `shown`. A Mac's field undoes back to the value it showed, and nothing waits any more. A Windows
/// field undoes only its last edit, and the same chord brings it back: the chord stays its own.
fn is_typed(text: &str, shown: &str) -> bool {
    platform::current() == Platform::Windows || text != shown
}
