//! What Windows' COM objects are named by and made with.

use std::ffi::c_void;

/// Windows' `GUID`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Guid(pub u32, pub u16, pub u16, pub [u8; 8]);

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoCreateInstance(
        class: *const Guid,
        outer: *mut c_void,
        context: u32,
        interface: *const Guid,
        object: *mut *mut c_void,
    ) -> i32;
}

/// A new object of `class`, seen through `interface`, whose only reference the caller releases; the
/// system's code otherwise.
///
/// # Safety
///
/// COM is started on this thread.
pub(super) unsafe fn create(class: &Guid, interface: &Guid) -> Result<*mut c_void, i32> {
    /// In this process or another, on this computer or another.
    const CLSCTX_ALL: u32 = 0x17;
    let mut object = std::ptr::null_mut();
    // SAFETY: two identifiers and an out pointer that live through the call; no aggregation.
    let made = unsafe {
        CoCreateInstance(
            class,
            std::ptr::null_mut(),
            CLSCTX_ALL,
            interface,
            &mut object,
        )
    };
    if made < 0 || object.is_null() {
        return Err(made);
    }
    Ok(object)
}
