//! The tabs of the application's dialogs, for the chords that change them: on a Mac, AppKit and
//! wxWidgets keep Control-Tab from most controls, so that the watch of the keys
//! (`platform::KeyWatch`) answers it, as it does in the main window. On Windows, wxWidgets changes
//! the tab of a dialog itself.

use std::rc::Rc;

use wxdragon::prelude::*;

use crate::window_registry::{self, Registry};

/// Goes to the next tab, or to the previous one.
pub type Turn = Rc<dyn Fn(bool)>;

thread_local! {
    static TURNS: Registry<Turn> = const { Registry::new() };
}

/// A dialog's tabs while it is open; dropping it takes them away.
pub type Registered = window_registry::Registered<Turn>;

/// `turn` goes to the next tab of `window`, given `true`, or to the previous one.
pub fn register(window: Dialog, turn: impl Fn(bool) + 'static) -> Registered {
    Registered::new(&TURNS, window.get_handle() as usize, Rc::new(turn))
}

/// Whether the window `root` has tabs.
pub fn has(root: usize) -> bool {
    TURNS.with(|turns| turns.has(root))
}

/// Goes to the next tab of the window `root`, if it has tabs, or to the previous one.
pub fn turn(root: usize, forward: bool) {
    if let Some(turn) = TURNS.with(|turns| turns.of(root)) {
        turn(forward);
    }
}
