//! The native outline inside wxWidgets' data view control: on macOS that control's handle is an
//! `NSScrollView` whose document view is a cell-based `NSOutlineView`.

use std::ffi::c_void;

use super::runtime::{
    add_method, inherited_method, objc_getAssociatedObject, objc_setAssociatedObject,
};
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

/// A child of one parent that comes, goes or moves, by its place among its siblings as the edits
/// before it left them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowEdit {
    Insert(usize),
    Remove(usize),
    Move { from: usize, to: usize },
}

/// Whether `outline` is wxWidgets' own, whose items and data source are what [`item_of`] takes.
fn is_wx_outline(outline: Id) -> bool {
    is_kind_of(outline, c"wxCocoaOutlineView")
}

/// The outline's own item for `pointer`, a pointer its model handed out; null when the outline
/// never asked for it.
unsafe fn item_of(outline: Id, pointer: *mut c_void) -> Id {
    // SAFETY: the caller gives wxWidgets' outline, on the UI thread. Its items are wxPointerObject,
    // equal when they hold the same pointer; its data source keeps the ones the outline knows,
    // which AppKit tells apart by their address.
    unsafe {
        let key: Id = send(super::class(c"wxPointerObject"), c"alloc");
        let key: Id = send1(key, c"initWithPointer:", pointer);
        let source: Id = send(outline, c"dataSource");
        let item: Id = send1(source, c"getItemFromBuffer:", key);
        send::<()>(key, c"release");
        item
    }
}

/// Whether the row of the item its model names by `pointer` is there and open.
pub fn outline_is_open(handle: *mut c_void, pointer: *mut c_void) -> bool {
    let outline = outline_view(handle);
    if !is_wx_outline(outline) {
        return false;
    }
    // SAFETY: AppKit's documented methods, on the UI thread, with an item of this outline.
    unsafe {
        let item = item_of(outline, pointer);
        !item.is_null()
            && send1::<Id, isize>(outline, c"rowForItem:", item) >= 0
            && send1::<Id, bool>(outline, c"isItemExpanded:", item)
    }
}

/// Closes the item its model names by `pointer`, as the user would.
pub fn outline_close(handle: *mut c_void, pointer: *mut c_void) {
    let outline = outline_view(handle);
    if !is_wx_outline(outline) {
        return;
    }
    // SAFETY: AppKit's documented method, on the UI thread, with an item of this outline.
    unsafe {
        let item = item_of(outline, pointer);
        if !item.is_null() {
            send1::<Id, ()>(outline, c"collapseItem:", item);
        }
    }
}

/// Makes the rows of the outline follow its model, already changed, by `edits`: each names its
/// parent, open, by its model's pointer, `None` for the first level; an edit under a parent the
/// outline does not know is left out. No other row is read again, opened or closed.
pub fn outline_edit_rows(handle: *mut c_void, edits: &[(Option<*mut c_void>, RowEdit)]) {
    let outline = outline_view(handle);
    if edits.is_empty() || !is_wx_outline(outline) {
        return;
    }
    let index_set = |at: usize| -> Id {
        // SAFETY: an autoreleased NSIndexSet of one index.
        unsafe { send1(super::class(c"NSIndexSet"), c"indexSetWithIndex:", at) }
    };
    const NO_ANIMATION: usize = 0;
    // SAFETY: AppKit's documented methods, on the UI thread, each called with its signature; an
    // outline of cells takes these edits between `beginUpdates` and `endUpdates` only. The data
    // source is wxWidgets', which answers for a child from the children it last read when the
    // parent is the same: asking it their number makes it read the model again.
    unsafe {
        let source: Id = send(outline, c"dataSource");
        send::<()>(outline, c"beginUpdates");
        for (parent, edit) in edits {
            let item = parent.map(|pointer| item_of(outline, pointer));
            // To AppKit, null is the first level.
            if item.is_some_and(|item| item.is_null()) {
                continue;
            }
            let parent = item.unwrap_or(std::ptr::null_mut());
            let _: isize = send2(
                source,
                c"outlineView:numberOfChildrenOfItem:",
                outline,
                parent,
            );
            match *edit {
                RowEdit::Insert(at) => send3::<_, _, _, ()>(
                    outline,
                    c"insertItemsAtIndexes:inParent:withAnimation:",
                    index_set(at),
                    parent,
                    NO_ANIMATION,
                ),
                RowEdit::Remove(at) => send3::<_, _, _, ()>(
                    outline,
                    c"removeItemsAtIndexes:inParent:withAnimation:",
                    index_set(at),
                    parent,
                    NO_ANIMATION,
                ),
                RowEdit::Move { from, to } => send4::<_, _, _, _, ()>(
                    outline,
                    c"moveItemAtIndex:inParent:toIndex:inParent:",
                    from,
                    parent,
                    to,
                    parent,
                ),
            }
        }
        send::<()>(outline, c"endUpdates");
    }
}

/// Keeps VoiceOver from hearing of the outline's changes while it is set: AppKit tells it nothing of
/// a view that is not an accessibility element. Dropped, VoiceOver finds the outline again: to be
/// done before the event loop turns.
pub struct OutlineQuiet {
    outline: Id,
}

impl OutlineQuiet {
    /// Over the outline of `handle`, not quiet yet. It is dropped while the outline lives.
    pub fn new(handle: *mut c_void) -> OutlineQuiet {
        OutlineQuiet {
            outline: outline_view(handle),
        }
    }

    pub fn set(&self, quiet: bool) {
        if is_kind_of(self.outline, c"NSOutlineView") {
            // SAFETY: `setAccessibilityElement:` takes a BOOL, on any NSView.
            unsafe { send1::<bool, ()>(self.outline, c"setAccessibilityElement:", !quiet) };
        }
    }
}

impl Drop for OutlineQuiet {
    fn drop(&mut self) {
        self.set(false);
    }
}

/// Has VoiceOver say `text` if the outline has the keys, as it would say a row it reads itself.
pub fn outline_say(handle: *mut c_void, text: &str) {
    let text = ns_string(text);
    if text.is_null() || !super::focus_within(handle) {
        return;
    }
    // SAFETY: the window of a live view and a string, on the UI thread.
    unsafe { super::announce(send(handle, c"window"), text) };
}

/// Its address is the key under which an outline keeps what a press on it calls.
static PRESSED: u8 = 0;

/// What a press on `outline` calls; `None` for an outline that takes none.
fn pressed_of(outline: Id) -> Option<fn()> {
    // SAFETY: the object under `PRESSED`, when there is one, is the NSValue `outline_on_press`
    // made of a `fn()`.
    unsafe {
        let value = objc_getAssociatedObject(outline, (&raw const PRESSED).cast());
        (!value.is_null()).then(|| {
            std::mem::transmute::<*mut c_void, fn()>(send::<*mut c_void>(value, c"pointerValue"))
        })
    }
}

/// Gives the outline the press action and calls `pressed` when it is asked for: when VoiceOver's
/// cursor is on the outline as a whole, VO-Space presses it. Without the action VoiceOver clicks
/// the middle of the outline instead, where there is often no row, which unselects everything.
/// Called from inside the press.
pub fn outline_on_press(handle: *mut c_void, pressed: fn()) {
    extern "C" fn press(outline: Id, _: super::Sel) -> bool {
        let pressed = pressed_of(outline);
        if let Some(pressed) = pressed {
            pressed();
        }
        pressed.is_some()
    }
    /// The other outlines of the same class do not offer the action.
    extern "C" fn allowed(outline: Id, name: super::Sel, asked: super::Sel) -> bool {
        if asked == super::selector(c"accessibilityPerformPress") {
            return pressed_of(outline).is_some();
        }
        // SAFETY: the method of the class above wxWidgets', called with its signature.
        unsafe {
            let inherited: extern "C" fn(Id, super::Sel, super::Sel) -> bool =
                std::mem::transmute(inherited_method(super::class(c"wxCocoaOutlineView"), name));
            inherited(outline, name, asked)
        }
    }
    let outline = outline_view(handle);
    if !is_wx_outline(outline) {
        return;
    }
    const RETAIN_NONATOMIC: usize = 1;
    // SAFETY: the Objective-C runtime's documented functions, on the UI thread: two methods added
    // once to wxWidgets' class (a second time changes nothing), with the signatures of
    // NSAccessibility's, and an NSValue kept by the outline for as long as it lives.
    unsafe {
        let class = super::class(c"wxCocoaOutlineView");
        let press = press as *const c_void;
        add_method(class, c"accessibilityPerformPress", press, c"B@:");
        let allowed = allowed as *const c_void;
        add_method(class, c"isAccessibilitySelectorAllowed:", allowed, c"B@::");
        let value: Id = send1(
            super::class(c"NSValue"),
            c"valueWithPointer:",
            pressed as *mut c_void,
        );
        objc_setAssociatedObject(
            outline,
            (&raw const PRESSED).cast(),
            value,
            RETAIN_NONATOMIC,
        );
    }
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
    let row = row_under_pointer(outline)?;
    // SAFETY: AppKit's documented method, on the UI thread, and a row of the view. wxWidgets' items
    // are its wxPointerObject, whose `pointer` is the model's own pointer, as its own code reads it.
    unsafe {
        let item: Id = send1(outline, c"itemAtRow:", row);
        if item.is_null() {
            return None;
        }
        let pointer: *mut c_void = send(item, c"pointer");
        (!pointer.is_null()).then_some(pointer)
    }
}

/// The row under the pointer of the list whose wxWidgets handle is `handle`, if there is one.
pub fn list_row_under_pointer(handle: *mut c_void) -> Option<u32> {
    let table = outline_view(handle);
    if !is_kind_of(table, c"NSTableView") {
        return None;
    }
    u32::try_from(row_under_pointer(table)?).ok()
}

/// The row of `table`, an `NSTableView`, under the pointer.
fn row_under_pointer(table: Id) -> Option<isize> {
    // SAFETY: AppKit's documented methods, on the UI thread: the pointer's location in screen
    // coordinates, the window's conversion of it, the view's from the window's, and the row at a
    // point of the view (-1 off the rows).
    unsafe {
        let window: Id = send(table, c"window");
        if window.is_null() {
            return None;
        }
        let screen: NSPoint = send(super::class(c"NSEvent"), c"mouseLocation");
        let in_window: NSPoint = send1(window, c"convertPointFromScreen:", screen);
        let in_view: NSPoint = send2(
            table,
            c"convertPoint:fromView:",
            in_window,
            std::ptr::null_mut::<c_void>(),
        );
        let row: isize = send1(table, c"rowAtPoint:", in_view);
        (row >= 0).then_some(row)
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

/// `[receiver name:a b:b c:c]`, returning `R`, under the same contract as `send`.
unsafe fn send3<A, B, C, R>(receiver: Id, name: &std::ffi::CStr, a: A, b: B, c: C) -> R {
    // SAFETY: as in `send2`.
    let function: unsafe extern "C" fn(Id, super::Sel, A, B, C) -> R =
        unsafe { std::mem::transmute(super::objc_msgSend as unsafe extern "C" fn()) };
    unsafe { function(receiver, super::selector(name), a, b, c) }
}

/// `[receiver name:a b:b c:c d:d]`, returning `R`, under the same contract as `send`.
unsafe fn send4<A, B, C, D, R>(receiver: Id, name: &std::ffi::CStr, a: A, b: B, c: C, d: D) -> R {
    // SAFETY: as in `send2`.
    let function: unsafe extern "C" fn(Id, super::Sel, A, B, C, D) -> R =
        unsafe { std::mem::transmute(super::objc_msgSend as unsafe extern "C" fn()) };
    unsafe { function(receiver, super::selector(name), a, b, c, d) }
}
