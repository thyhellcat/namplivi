//! A drop-down list's own menu, opened by the application, and what VoiceOver says of the value
//! chosen there.

use std::ffi::c_void;
use std::sync::OnceLock;

use super::runtime::{objc_getAssociatedObject, objc_setAssociatedObject, replace_method};
use super::{Id, Sel, class, is_kind_of, send, send1};

/// The key, by its address, of the mark [`say_the_choice_once`] leaves on a list's cell.
static SAID_ONCE: u8 = 0;

fn said_once() -> *const c_void {
    (&raw const SAID_ONCE).cast()
}

/// Opens the menu of the drop-down list `handle`, as a press on it does; returns once it closed.
pub fn press_drop_down(handle: *mut c_void) {
    if is_kind_of(handle, c"NSPopUpButton") {
        // SAFETY: `performClick:` takes the sender, which may be null.
        unsafe { send1::<Id, ()>(handle, c"performClick:", std::ptr::null_mut()) };
    }
}

/// Has VoiceOver say the value chosen in the menu of the drop-down list `handle` once. As the menu
/// closes it reads the list, its new value included; the list's own notice of the change would have
/// it say the value a second time. The list takes the value while it is out of the accessibility
/// tree, which keeps that notice in.
pub fn say_the_choice_once(handle: *mut c_void) {
    type Select = unsafe extern "C" fn(Id, Sel, Id);
    static SELECT: OnceLock<Select> = OnceLock::new();
    /// The menu calls this on the list's cell before it sends the list's action.
    unsafe extern "C" fn select(cell: Id, name: Sel, item: Id) {
        let Some(former) = SELECT.get() else {
            return;
        };
        // SAFETY: the method replaced, with its own arguments; the view of a live cell, or null,
        // and the documented `setAccessibilityElement:` of both.
        unsafe {
            if objc_getAssociatedObject(cell, said_once()).is_null() {
                return former(cell, name, item);
            }
            let view: Id = send(cell, c"controlView");
            let in_the_tree = |whether: bool| {
                for element in [view, cell] {
                    send1::<bool, ()>(element, c"setAccessibilityElement:", whether);
                }
            };
            in_the_tree(false);
            former(cell, name, item);
            in_the_tree(true);
        }
    }
    if !is_kind_of(handle, c"NSPopUpButton") {
        return;
    }
    // SAFETY: `selectItem:` takes an object and returns nothing. The mark is the cell itself, not
    // retained (policy 0), and lives as long as it.
    unsafe {
        if SELECT.get().is_none() {
            let with = select as *const c_void;
            if let Some(former) = replace_method(class(c"NSPopUpButtonCell"), c"selectItem:", with)
            {
                let _ = SELECT.set(std::mem::transmute::<*const c_void, Select>(former));
            }
        }
        let cell: Id = send(handle, c"cell");
        objc_setAssociatedObject(cell, said_once(), cell, 0);
    }
}
