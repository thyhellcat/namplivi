//! Methods given to the classes of AppKit and wxWidgets, or put in place of theirs, and what is kept
//! on their objects, through the Objective-C runtime.

use std::ffi::{CStr, c_char, c_void};

use super::{Id, Sel, selector};

#[link(name = "objc")]
unsafe extern "C" {
    fn object_getClass(object: Id) -> Id;
    fn class_getSuperclass(class: Id) -> Id;
    fn class_getInstanceMethod(class: Id, name: Sel) -> *mut c_void;
    fn class_getMethodImplementation(class: Id, name: Sel) -> *const c_void;
    fn class_addMethod(class: Id, name: Sel, with: *const c_void, types: *const c_char) -> bool;
    fn class_replaceMethod(
        class: Id,
        name: Sel,
        with: *const c_void,
        types: *const c_char,
    ) -> *const c_void;
    fn method_getTypeEncoding(method: *mut c_void) -> *const c_char;
    pub fn objc_setAssociatedObject(object: Id, key: *const c_void, value: Id, policy: usize);
    pub fn objc_getAssociatedObject(object: Id, key: *const c_void) -> Id;
}

/// The class of `object`, which is not null.
pub fn class_of(object: Id) -> Id {
    // SAFETY: the caller gives a live object.
    unsafe { object_getClass(object) }
}

/// Puts `with` in place of the method `name` of `class`, its own or one it inherits, which the class
/// above keeps. Gives the method replaced; `None`, with nothing changed, when the class is null or
/// has no such method.
///
/// # Safety
///
/// `with` is a C function of the method's own signature.
pub unsafe fn replace_method(class: Id, name: &CStr, with: *const c_void) -> Option<*const c_void> {
    if class.is_null() {
        return None;
    }
    let name = selector(name);
    // SAFETY: a class of the runtime; the method is put in that class alone, with the types it has.
    unsafe {
        let method = class_getInstanceMethod(class, name);
        if method.is_null() {
            return None;
        }
        let former = class_getMethodImplementation(class, name);
        class_replaceMethod(class, name, with, method_getTypeEncoding(method));
        Some(former)
    }
}

/// Gives `class` the method `name`; a class that has it of its own keeps it.
///
/// # Safety
///
/// `class` is a class of the runtime, and `with` a C function of the signature `types` encodes.
pub unsafe fn add_method(class: Id, name: &CStr, with: *const c_void, types: &CStr) {
    // SAFETY: the caller's contract.
    unsafe { class_addMethod(class, selector(name), with, types.as_ptr()) };
}

/// The method `name` that `class`, a class of the runtime that has one above it, inherits.
pub fn inherited_method(class: Id, name: Sel) -> *const c_void {
    // SAFETY: the caller gives such a class.
    unsafe { class_getMethodImplementation(class_getSuperclass(class), name) }
}
