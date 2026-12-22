//! A drop-down list's own menu, opened by the application.

use std::ffi::c_void;

use super::{Id, is_kind_of, send1};

/// Opens the menu of the drop-down list `handle`, as a press on it does; returns once it closed.
pub fn press_drop_down(handle: *mut c_void) {
    if is_kind_of(handle, c"NSPopUpButton") {
        // SAFETY: `performClick:` takes the sender, which may be null.
        unsafe { send1::<Id, ()>(handle, c"performClick:", std::ptr::null_mut()) };
    }
}
