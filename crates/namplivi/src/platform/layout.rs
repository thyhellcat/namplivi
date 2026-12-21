//! Windows: what the keyboard layout in use types on a key named by its place.
//!
//! The integration test of the manual includes this file by its path, to name the keys as the
//! application does: it uses nothing of the application's.

use namplivi_core::chord::{KeyboardLayout, PlacedKey};

#[link(name = "user32")]
unsafe extern "system" {
    fn GetKeyboardLayout(thread: u32) -> isize;
    pub(super) fn MapVirtualKeyExW(code: u32, map: u32, layout: isize) -> u32;
    pub(super) fn ToUnicodeEx(
        key: u32,
        scan: u32,
        state: *const u8,
        buffer: *mut u16,
        size: i32,
        flags: u32,
        layout: isize,
    ) -> i32;
}

/// From a scan code to the key the layout puts there.
pub(super) const MAPVK_VSC_TO_VK: u32 = 1;
/// `ToUnicodeEx` leaves the keyboard state as it was: a dead key read here does not wait to
/// accent the next letter typed (Windows 10, version 1607 and later).
const NO_STATE_CHANGE: u32 = 1 << 2;

/// The layout of the calling thread, read at each name: a layout changed while the application runs
/// is followed by the next text.
pub struct WindowsLayout;

impl KeyboardLayout for WindowsLayout {
    fn sign(&self, key: PlacedKey) -> Option<char> {
        // SAFETY: a plain query of this thread's layout.
        sign_on(unsafe { GetKeyboardLayout(0) }, key)
    }
}

/// The sign `key` types alone with `layout`, a dead key's own; `None` if it types none.
pub fn sign_on(layout: isize, key: PlacedKey) -> Option<char> {
    let scan = key.windows_scan_code();
    // SAFETY: a plain value conversion.
    let virtual_key = unsafe { MapVirtualKeyExW(scan, MAPVK_VSC_TO_VK, layout) };
    if virtual_key == 0 {
        return None;
    }
    let state = [0u8; 256];
    let mut buffer = [0u16; 8];
    // SAFETY: a key state of 256 bytes and a buffer of the size given.
    let count = unsafe {
        ToUnicodeEx(
            virtual_key,
            scan,
            state.as_ptr(),
            buffer.as_mut_ptr(),
            buffer.len() as i32,
            NO_STATE_CHANGE,
            layout,
        )
    };
    // A dead key answers -1, with its own sign in the buffer.
    if count != 1 && count != -1 {
        return None;
    }
    char::decode_utf16([buffer[0]]).next()?.ok()
}
