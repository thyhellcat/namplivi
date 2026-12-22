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
/// From a key to the sign it types alone, in the low half; a dead key's own, with the top bit set.
const MAPVK_VK_TO_CHAR: u32 = 2;
/// What stands for a sign where the key types none (0xF000) or several characters (0xF002).
const NO_SINGLE_SIGN: std::ops::RangeInclusive<u32> = 0xF000..=0xF002;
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
///
/// Read from the layout's table, not from what the key would type now: measured, just after a
/// layout is first used, a dead key that nobody typed can be waiting, and `ToUnicodeEx` then gives
/// "^µ" for the Belgian µ.
pub fn sign_on(layout: isize, key: PlacedKey) -> Option<char> {
    let scan = key.windows_scan_code();
    // SAFETY: plain value conversions.
    let (virtual_key, sign) = unsafe {
        let virtual_key = MapVirtualKeyExW(scan, MAPVK_VSC_TO_VK, layout);
        let sign = MapVirtualKeyExW(virtual_key, MAPVK_VK_TO_CHAR, layout);
        (virtual_key, sign & 0xFFFF)
    };
    if sign == 0 || NO_SINGLE_SIGN.contains(&sign) {
        return None;
    }
    match char::from_u32(sign)? {
        // For these keys the table gives the key's own letter, whatever it types: Y for the
        // Latvian ž.
        'A'..='Z' => letter_on(layout, virtual_key, scan),
        sign => Some(sign),
    }
}

/// The character the letter key `virtual_key` types with `layout`.
fn letter_on(layout: isize, virtual_key: u32, scan: u32) -> Option<char> {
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
    let typed = match count {
        1 | -1 => buffer[0],
        // The sign of a dead key that waited comes first.
        2 => buffer[1],
        _ => return None,
    };
    char::decode_utf16([typed]).next()?.ok()
}
