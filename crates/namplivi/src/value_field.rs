//! The text field that shows a setting's value and takes a typed one, the same in the settings pane,
//! in the compact row and in the tuner. It tells the text the user typed from the value Namplivi shows: while a typed
//! text waits to be accepted, undo is the field's; otherwise it is the chain's.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use namplivi_core::platform::Platform;
use wxdragon::prelude::*;

use crate::platform;

/// Where the focus goes once a typed value is accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    Stay,
    Next,
    Previous,
}

/// What a key asks of the setting a field shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKey {
    /// Up or Down for the fine step, Page Up or Page Down for the coarse one; repeated while the
    /// key is held.
    Step { direction: i32, coarse: bool },
    /// The key was released: the gesture ends.
    StepReleased,
    /// Enter, Tab or Shift+Tab: the text typed, to accept before moving on.
    Accept(Then),
    /// Escape.
    Leave,
}

/// The step a key makes in a field: its direction, 1 up or -1 down, and whether it is the coarse
/// step. A posted key, or the keypad's without Num Lock, reads as the keypad's.
pub(crate) fn step_key(code: i32) -> Option<(i32, bool)> {
    match code {
        WXK_UP | WXK_NUMPAD_UP => Some((1, false)),
        WXK_DOWN | WXK_NUMPAD_DOWN => Some((-1, false)),
        WXK_PAGEUP | WXK_NUMPAD_PAGEUP => Some((1, true)),
        WXK_PAGEDOWN | WXK_NUMPAD_PAGEDOWN => Some((-1, true)),
        _ => None,
    }
}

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

    /// Calls `asked` with what each of the setting's own keys asks; the others stay the field's, and
    /// those `asked` answers `false` to go on to the window, as a dialog's Escape.
    pub fn on_key(&self, asked: impl Fn(FieldKey) -> bool + 'static) {
        let asked = Rc::new(asked);
        let down = asked.clone();
        self.control.on_key_down(move |event| {
            let WindowEventData::Keyboard(key) = &event else {
                return;
            };
            let raw = &key.event;
            let Some(code) = raw.get_key_code() else {
                return;
            };
            let plain = !raw.control_down() && !raw.alt_down() && !raw.shift_down();
            let key = if let Some((direction, coarse)) = step_key(code)
                && plain
            {
                FieldKey::Step { direction, coarse }
            } else if code == WXK_TAB && !raw.control_down() && !raw.alt_down() {
                FieldKey::Accept(if raw.shift_down() {
                    Then::Previous
                } else {
                    Then::Next
                })
            } else if code == WXK_ESCAPE {
                FieldKey::Leave
            } else {
                return;
            };
            event.skip(false);
            if !down(key) {
                event.skip(true);
            }
        });
        let up = asked.clone();
        self.control.on_key_up(move |event| {
            if let WindowEventData::Keyboard(key) = &event
                && key.get_key_code().and_then(step_key).is_some()
            {
                up(FieldKey::StepReleased);
            }
            event.skip(true);
        });
        self.control.on_text_enter(move |event| {
            event.skip(false);
            asked(FieldKey::Accept(Then::Stay));
        });
    }

    /// Moves to the next or the previous control, as Tab does; [`Then::Stay`] only selects the
    /// field's text.
    pub fn navigate(&self, then: Then) {
        match then {
            Then::Stay => self.control.select_all(),
            Then::Next => {
                self.control.navigate(true);
            }
            Then::Previous => {
                self.control.navigate(false);
            }
        }
    }

    /// Gives the focus to the field, its text selected.
    pub fn focus(&self) {
        self.control.set_focus();
        self.control.select_all();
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
