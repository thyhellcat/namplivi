//! A button that stands for a link.

use std::ffi::c_void;

use super::{Id, class, is_kind_of, ns_string, send, send1};

/// Shows the button `handle` as a link, with no border and in the links' colour, and gives it a
/// link's role. It keeps a button's keys, its press and its place in the order of Tab.
pub fn show_as_a_link(handle: *mut c_void) {
    if !is_kind_of(handle, c"NSButton") {
        return;
    }
    // SAFETY: AppKit's documented methods, on a button of this process, on the UI thread; a role
    // is the NSString of its name.
    unsafe {
        send1::<bool, ()>(handle, c"setBordered:", false);
        let colour: Id = send(class(c"NSColor"), c"linkColor");
        send1::<Id, ()>(handle, c"setContentTintColor:", colour);
        let cell: Id = send(handle, c"cell");
        send1::<Id, ()>(cell, c"setAccessibilityRole:", ns_string("AXLink"));
    }
}
