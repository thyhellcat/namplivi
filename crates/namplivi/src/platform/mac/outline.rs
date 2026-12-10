//! The native outline inside wxWidgets' data view control: on macOS that control's handle is an
//! `NSScrollView` whose document view is a cell-based `NSOutlineView`.

use std::ffi::c_void;

use super::{Id, is_kind_of, ns_string, send, send1};

/// The outline view of a data view control's handle, or the handle itself.
fn outline_view(handle: *mut c_void) -> Id {
    if is_kind_of(handle, c"NSScrollView") {
        // SAFETY: an NSScrollView answers `documentView` with its document view.
        unsafe { send(handle, c"documentView") }
    } else {
        handle
    }
}

/// Lets the check boxes the outline's columns draw take two states only, checked and unchecked.
/// wxWidgets builds the check-and-label cell allowing the mixed state, which a press would then
/// cycle through. Gives how many column cells it changed.
pub fn outline_two_state_boxes(handle: *mut c_void) -> usize {
    let outline = outline_view(handle);
    if !is_kind_of(outline, c"NSOutlineView") {
        return 0;
    }
    let mut changed = 0;
    // SAFETY: AppKit's documented methods on the outline of this process, on the UI thread: an
    // NSArray of NSTableColumn, each answering `dataCell`, an NSCell.
    unsafe {
        let columns: Id = send(outline, c"tableColumns");
        let count: usize = send(columns, c"count");
        for index in 0..count {
            let column: Id = send1(columns, c"objectAtIndex:", index);
            let cell: Id = send(column, c"dataCell");
            if is_kind_of(cell, c"NSButtonCell") {
                send1::<bool, ()>(cell, c"setAllowsMixedState:", false);
                changed += 1;
            }
        }
    }
    changed
}

/// Names the outline for VoiceOver: the label beside it in the window is not tied to it.
pub fn outline_set_label(handle: *mut c_void, label: &str) {
    let outline = outline_view(handle);
    let text = ns_string(label);
    if !is_kind_of(outline, c"NSOutlineView") || text.is_null() {
        return;
    }
    // SAFETY: `setAccessibilityLabel:` takes an NSString, on any NSView.
    unsafe { send1::<Id, ()>(outline, c"setAccessibilityLabel:", text) };
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NSPoint {
    x: f64,
    y: f64,
}

/// What wxWidgets names the item of the outline's row under the pointer by, the pointer its
/// model handed out; `None` off the rows.
pub fn outline_item_under_pointer(handle: *mut c_void) -> Option<*mut c_void> {
    let outline = outline_view(handle);
    if !is_kind_of(outline, c"NSOutlineView") {
        return None;
    }
    // SAFETY: AppKit's documented methods, on the UI thread: the pointer's location in screen
    // coordinates, the window's conversion of it, the view's from the window's, the row at a
    // point of the view (-1 off the rows) and the row's item. wxWidgets' items are its
    // wxPointerObject, whose `pointer` is the model's own pointer, as its own code reads it.
    unsafe {
        let window: Id = send(outline, c"window");
        if window.is_null() {
            return None;
        }
        let screen: NSPoint = send(super::class(c"NSEvent"), c"mouseLocation");
        let in_window: NSPoint = send1(window, c"convertPointFromScreen:", screen);
        let in_view: NSPoint = send2(
            outline,
            c"convertPoint:fromView:",
            in_window,
            std::ptr::null_mut::<c_void>(),
        );
        let row: isize = send1(outline, c"rowAtPoint:", in_view);
        if row < 0 {
            return None;
        }
        let item: Id = send1(outline, c"itemAtRow:", row);
        if item.is_null() {
            return None;
        }
        let pointer: *mut c_void = send(item, c"pointer");
        (!pointer.is_null()).then_some(pointer)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NSRect {
    origin: NSPoint,
    size: NSPoint,
}

/// The point on the screen, in wxWidgets' coordinates (from the top left of the main screen),
/// at the left of the selected row's cell, halfway down it: where a context menu opened from
/// the keys shows. `None` without a selected row or a window.
pub fn outline_beside_selected_row(handle: *mut c_void) -> Option<(i32, i32)> {
    let outline = outline_view(handle);
    if !is_kind_of(outline, c"NSOutlineView") {
        return None;
    }
    // SAFETY: AppKit's documented methods, on the UI thread: the selected row (-1 without one),
    // the frame of its first column's cell in the view, the view's conversion to its window's
    // coordinates, the window's to the screen's, and the main screen's frame, whose height
    // turns AppKit's bottom-left origin into wxWidgets' top-left one.
    unsafe {
        let row: isize = send(outline, c"selectedRow");
        let window: Id = send(outline, c"window");
        if row < 0 || window.is_null() {
            return None;
        }
        let cell: NSRect = rect2(outline, c"frameOfCellAtColumn:row:", 0isize, row);
        let in_window: NSRect = rect2(
            outline,
            c"convertRect:toView:",
            cell,
            std::ptr::null_mut::<c_void>(),
        );
        let on_screen: NSRect = rect1(window, c"convertRectToScreen:", in_window);
        let screens: Id = send(super::class(c"NSScreen"), c"screens");
        let count: usize = send(screens, c"count");
        if count == 0 {
            return None;
        }
        let main: Id = send1(screens, c"objectAtIndex:", 0usize);
        let main_frame: NSRect = rect0(main, c"frame");
        let x = on_screen.origin.x;
        // The cell's middle, its origin being its bottom edge on the screen.
        let y = main_frame.size.y - (on_screen.origin.y + on_screen.size.y / 2.0);
        Some((x.round() as i32, y.round() as i32))
    }
}

// An NSRect is returned through memory on x86_64, by `objc_msgSend_stret`; on arm64 in
// registers, by `objc_msgSend`. Rust's C ABI passes the hidden pointer the first one expects.
#[cfg(target_arch = "x86_64")]
#[link(name = "objc")]
unsafe extern "C" {
    fn objc_msgSend_stret();
}

fn rect_sender() -> unsafe extern "C" fn() {
    #[cfg(target_arch = "x86_64")]
    return objc_msgSend_stret;
    #[cfg(not(target_arch = "x86_64"))]
    return super::objc_msgSend;
}

/// `[receiver name]` returning an NSRect, under the same contract as `send`.
unsafe fn rect0(receiver: Id, name: &std::ffi::CStr) -> NSRect {
    // SAFETY: the sender of a struct return, called with the method's signature.
    let function: unsafe extern "C" fn(Id, super::Sel) -> NSRect =
        unsafe { std::mem::transmute(rect_sender()) };
    unsafe { function(receiver, super::selector(name)) }
}

/// `[receiver name:a]` returning an NSRect, under the same contract as `send`.
unsafe fn rect1<A>(receiver: Id, name: &std::ffi::CStr, a: A) -> NSRect {
    // SAFETY: as in `rect0`.
    let function: unsafe extern "C" fn(Id, super::Sel, A) -> NSRect =
        unsafe { std::mem::transmute(rect_sender()) };
    unsafe { function(receiver, super::selector(name), a) }
}

/// `[receiver name:a b:b]` returning an NSRect, under the same contract as `send`.
unsafe fn rect2<A, B>(receiver: Id, name: &std::ffi::CStr, a: A, b: B) -> NSRect {
    // SAFETY: as in `rect0`.
    let function: unsafe extern "C" fn(Id, super::Sel, A, B) -> NSRect =
        unsafe { std::mem::transmute(rect_sender()) };
    unsafe { function(receiver, super::selector(name), a, b) }
}

/// `[receiver name:a b:b]`, returning `R`, under the same contract as `send`.
unsafe fn send2<A, B, R>(receiver: Id, name: &std::ffi::CStr, a: A, b: B) -> R {
    // SAFETY: objc_msgSend is called with the signature of the method, as the runtime requires.
    let function: unsafe extern "C" fn(Id, super::Sel, A, B) -> R =
        unsafe { std::mem::transmute(super::objc_msgSend as unsafe extern "C" fn()) };
    unsafe { function(receiver, super::selector(name), a, b) }
}
