//! Which native controls Tab stops on, and which keep the focus, where AppKit or wxWidgets decides
//! otherwise.

use std::ffi::c_void;
use std::sync::OnceLock;

use super::keys::KEY_DOWN;
use super::runtime::{class_of, replace_method};
use super::{Id, Sel, application, class, is_kind_of, send, send1};

/// Has Return, in a text that is only read, press the default button of the window, or do nothing
/// without one. AppKit ends there an edit that never began, and leaves the focus on no control.
pub fn keep_the_focus_in_read_only_texts() {
    type Action = unsafe extern "C" fn(Id, Sel, Id);
    static INSERT_NEWLINE: OnceLock<Action> = OnceLock::new();
    unsafe extern "C" fn insert_newline(text: Id, name: Sel, sender: Id) {
        // SAFETY: AppKit's documented methods, on the text view AppKit calls this on and its window.
        unsafe {
            if !send::<bool>(text, c"isEditable") {
                let window: Id = send(text, c"window");
                // Null, or another event, when no key brought this here: AppKit raises an exception
                // for a key asked of it.
                let event: Id = send(application(), c"currentEvent");
                if !event.is_null() && send::<u64>(event, c"type") == KEY_DOWN {
                    send1::<Id, bool>(window, c"performKeyEquivalent:", event);
                }
            } else if let Some(former) = INSERT_NEWLINE.get() {
                former(text, name, sender);
            }
        }
    }
    if INSERT_NEWLINE.get().is_some() {
        return;
    }
    // SAFETY: `insertNewline:` takes an object and returns nothing.
    unsafe {
        let with = insert_newline as *const c_void;
        if let Some(former) = replace_method(class(c"wxNSTextView"), c"insertNewline:", with) {
            let _ = INSERT_NEWLINE.set(std::mem::transmute::<*const c_void, Action>(former));
        }
    }
}

/// Lets the tab strip `handle` take the focus whatever its number of tabs: AppKit's refuses it
/// while it has one tab only, and wxWidgets then passes over the page too.
pub fn tab_strip_takes_the_focus(handle: *mut c_void) {
    unsafe extern "C" fn accepts(_strip: Id, _name: Sel) -> bool {
        true
    }
    if is_kind_of(handle, c"NSTabView") {
        // SAFETY: `acceptsFirstResponder` takes no argument and returns a BOOL.
        unsafe {
            let with = accepts as *const c_void;
            replace_method(class_of(handle), c"acceptsFirstResponder", with);
        }
    }
}

/// Gives the focus to the tab strip `handle`, not to its page: whether it has it. It refuses when
/// the user has not asked macOS for the keyboard to reach every control.
pub fn focus_tab_strip(handle: *mut c_void) -> bool {
    if !is_kind_of(handle, c"NSTabView") {
        return false;
    }
    // SAFETY: AppKit's documented methods, on a view of this process, on the UI thread.
    unsafe {
        let window: Id = send(handle, c"window");
        !window.is_null()
            && send::<bool>(handle, c"canBecomeKeyView")
            && send1::<Id, bool>(window, c"makeFirstResponder:", handle)
    }
}

/// Keeps Tab off the scroll bars of the scrolled window `handle`, which wxWidgets makes controls
/// like any other, with no name to say; the mouse still moves them.
pub fn keep_tab_off_the_scroll_bars(handle: *mut c_void) {
    if !is_kind_of(handle, c"NSView") {
        return;
    }
    // SAFETY: an NSView answers `subviews`, an NSArray read within its count; an NSScroller is an
    // NSControl, which takes `setRefusesFirstResponder:`.
    unsafe {
        let views: Id = send(handle, c"subviews");
        for index in 0..send::<usize>(views, c"count") {
            let view: Id = send1(views, c"objectAtIndex:", index);
            if is_kind_of(view, c"NSScroller") {
                send1::<bool, ()>(view, c"setRefusesFirstResponder:", true);
            }
        }
    }
}
