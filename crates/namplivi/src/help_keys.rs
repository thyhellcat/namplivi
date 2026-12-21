//! What F1 says in each of the application's own windows other than the main one: each window,
//! while it is open, gives the help of what has the focus in it. The key itself is watched for
//! the whole thread (`platform::KeyWatch`), before the focused control sees it, so that one place
//! answers it in every window, a posted key included.

use std::rc::Rc;

use wxdragon::prelude::*;

use crate::window_registry::{self, Registry};

type Help = Rc<dyn Fn() -> String>;

#[derive(Clone)]
pub struct Source {
    window: Dialog,
    help: Help,
    opens: bool,
    /// What the window that F1 pressed twice opens holds before the help of the focused element.
    preface: Option<fn() -> String>,
}

thread_local! {
    static SOURCES: Registry<Source> = const { Registry::new() };
}

/// A window's help while it is open; dropping it takes the help away.
pub type Registered = window_registry::Registered<Source>;

/// F1 in `window` says `help()`, the help of what has the focus in it, and F1 pressed twice opens
/// it followed by the list of commands.
pub fn register(window: Dialog, help: impl Fn() -> String + 'static) -> Registered {
    add(window, Rc::new(help), true, None)
}

/// As [`register`], the window that F1 pressed twice opens starting with `preface()`, what the
/// window is for, before the help of the focused element.
pub fn register_with_preface(
    window: Dialog,
    preface: fn() -> String,
    help: impl Fn() -> String + 'static,
) -> Registered {
    add(window, Rc::new(help), true, Some(preface))
}

/// F1 in `window` says `help()`, however often it is pressed: the window that F1 pressed twice
/// opens, which opens no second one over it.
pub fn register_said_only(window: Dialog, help: impl Fn() -> String + 'static) -> Registered {
    add(window, Rc::new(help), false, None)
}

fn add(window: Dialog, help: Help, opens: bool, preface: Option<fn() -> String>) -> Registered {
    let source = Source {
        window,
        help,
        opens,
        preface,
    };
    Registered::new(&SOURCES, window.get_handle() as usize, source)
}

/// The help of a window, as F1 finds it.
pub struct Found {
    pub window: Dialog,
    /// The help of its focused element, which one press says.
    pub help: String,
    /// Whether a second press opens it.
    pub opens: bool,
    preface: Option<String>,
}

impl Found {
    /// What the window that F1 pressed twice opens holds before the list of commands.
    pub fn opened(&self, help: &str) -> String {
        match &self.preface {
            Some(preface) => format!("{preface}\n\n{help}"),
            None => help.to_string(),
        }
    }
}

/// The help of the window `root`, if it has one.
pub fn of(root: usize) -> Option<Found> {
    let Source {
        window,
        help,
        opens,
        preface,
    } = SOURCES.with(|sources| sources.of(root))?;
    Some(Found {
        window,
        help: help(),
        opens,
        preface: preface.map(|preface| preface()),
    })
}

/// A control of a window, and its own help.
pub type ControlHelp<'a> = (&'a dyn WxWidget, fn() -> String);

/// The help of whichever of `controls` has the focus, each with its own; `window`'s, the help of
/// the window, when none of them has it.
pub fn of_focused(controls: &[ControlHelp], window: fn() -> String) -> String {
    controls
        .iter()
        .find(|(control, _)| control.has_focus())
        .map_or_else(window, |(_, help)| help())
}

/// Whether the window `root` has a help.
pub fn has(root: usize) -> bool {
    SOURCES.with(|sources| sources.has(root))
}
