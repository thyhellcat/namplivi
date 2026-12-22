//! The dialogs where the chords that act from any control of the main window act too, the volume's
//! and the output's: a dialog whose lists would take their characters as a first letter, and so move
//! the selection, and what is heard of it. In its text fields they type their characters.

use std::rc::Rc;

use wxdragon::prelude::*;

use crate::window_registry::{self, Registry};

/// Whether the focus is in a text field of the dialog, where a key types.
pub type Typing = Rc<dyn Fn() -> bool>;

thread_local! {
    static DIALOGS: Registry<Typing> = const { Registry::new() };
}

/// A dialog that lets the chords act while it is open; dropping it takes that away.
pub type Registered = window_registry::Registered<Typing>;

/// The chords act from `window`, except while `typing` says the focus is in one of its text fields.
pub fn register(window: Dialog, typing: impl Fn() -> bool + 'static) -> Registered {
    Registered::new(&DIALOGS, window.get_handle() as usize, Rc::new(typing))
}

/// Whether the focus is in one of these dialogs, its text fields included: not in a dialog opened
/// over one, such as the help window or a question, nor in another application.
pub fn in_front() -> bool {
    DIALOGS.with(|dialogs| {
        dialogs
            .roots()
            .into_iter()
            .any(|root| crate::platform::focus_within(root as *mut std::ffi::c_void))
    })
}

/// Whether the chords act from the focus of the window `root`.
pub fn reach(root: usize) -> bool {
    DIALOGS
        .with(|dialogs| dialogs.of(root))
        .is_some_and(|typing| !typing())
}
