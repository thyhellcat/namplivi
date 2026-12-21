//! What the keyboard layout in use types on a key named by its place, read with Text Input Sources
//! and `UCKeyTranslate`.

use std::ffi::c_void;

use namplivi_core::chord::{KeyboardLayout, PlacedKey};

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    static kTISPropertyUnicodeKeyLayoutData: *const c_void;
    fn TISCopyCurrentKeyboardLayoutInputSource() -> *const c_void;
    fn TISGetInputSourceProperty(source: *const c_void, key: *const c_void) -> *const c_void;
    fn LMGetKbdType() -> u8;
    fn UCKeyTranslate(
        layout: *const c_void,
        code: u16,
        action: u16,
        modifiers: u32,
        keyboard: u32,
        options: u32,
        dead_key_state: *mut u32,
        size: usize,
        length: *mut usize,
        text: *mut u16,
    ) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFDataGetBytePtr(data: *const c_void) -> *const u8;
    fn CFRelease(object: *const c_void);
}

/// `kUCKeyActionDisplay`: what the key shows, not a press.
const DISPLAY: u16 = 3;
/// `kUCKeyTranslateNoDeadKeysMask`: a dead key gives its own sign and nothing waits for the next key.
const NO_DEAD_KEYS: u32 = 1;

/// The layout of the session, read at each name: a layout changed while the application runs is
/// followed by the next text.
pub struct MacLayout;

impl KeyboardLayout for MacLayout {
    fn sign(&self, key: PlacedKey) -> Option<char> {
        // SAFETY: a source the call copies, released once read.
        unsafe {
            let source = TISCopyCurrentKeyboardLayoutInputSource();
            if source.is_null() {
                return None;
            }
            let sign = sign_on(source, key);
            CFRelease(source);
            sign
        }
    }
}

/// Names the keys recognised by their place after the layout in use, from now on.
pub fn use_keyboard_layout() {
    namplivi_core::chord::use_layout(Box::new(MacLayout));
}

/// The sign `key` types alone with the keyboard layout input source `source`; `None` if it types
/// none or the source has no layout data.
///
/// # Safety
///
/// `source` is a valid `TISInputSourceRef`.
pub unsafe fn sign_on(source: *const c_void, key: PlacedKey) -> Option<char> {
    // SAFETY: the caller's source; the data it holds lives as long as it does.
    unsafe {
        let data = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
        if data.is_null() {
            return None;
        }
        let layout = CFDataGetBytePtr(data).cast::<c_void>();
        let mut dead_key_state = 0u32;
        let mut text = [0u16; 8];
        let mut length = 0usize;
        let status = UCKeyTranslate(
            layout,
            key.mac_key_code(),
            DISPLAY,
            0,
            u32::from(LMGetKbdType()),
            NO_DEAD_KEYS,
            &mut dead_key_state,
            text.len(),
            &mut length,
            text.as_mut_ptr(),
        );
        if status != 0 || length != 1 {
            return None;
        }
        char::decode_utf16([text[0]]).next()?.ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        static kTISPropertyInputSourceID: *const c_void;
        fn TISCreateInputSourceList(properties: *const c_void, all: u8) -> *const c_void;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFTypeDictionaryKeyCallBacks: u8;
        static kCFTypeDictionaryValueCallBacks: u8;
        fn CFDictionaryCreate(
            allocator: *const c_void,
            keys: *const *const c_void,
            values: *const *const c_void,
            count: isize,
            key_callbacks: *const u8,
            value_callbacks: *const u8,
        ) -> *const c_void;
        fn CFArrayGetCount(array: *const c_void) -> isize;
        fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
    }

    /// The signs of the placed keys in the installed layout `id`, which need not be enabled.
    fn signs_of(id: &str) -> Vec<Option<char>> {
        let name = super::super::new_cf_string(id);
        // SAFETY: a dictionary of one CFString pair, a list the call copies, each released.
        unsafe {
            let keys = [kTISPropertyInputSourceID];
            let values = [name];
            let filter = CFDictionaryCreate(
                std::ptr::null(),
                keys.as_ptr(),
                values.as_ptr(),
                1,
                &raw const kCFTypeDictionaryKeyCallBacks,
                &raw const kCFTypeDictionaryValueCallBacks,
            );
            let list = TISCreateInputSourceList(filter, 1);
            CFRelease(filter);
            CFRelease(name);
            assert!(!list.is_null() && CFArrayGetCount(list) > 0, "{id}");
            let source = CFArrayGetValueAtIndex(list, 0);
            let signs = PlacedKey::ALL
                .into_iter()
                .map(|key| sign_on(source, key))
                .collect();
            CFRelease(list);
            signs
        }
    }

    #[test]
    fn the_belgian_french_and_american_layouts_give_their_signs_to_the_placed_keys() {
        for (id, expected) in [
            ("com.apple.keylayout.Belgian", ['^', '$', '`', 'ù']),
            ("com.apple.keylayout.French", ['^', '$', '`', 'ù']),
            ("com.apple.keylayout.US", ['[', ']', '\\', '\'']),
        ] {
            assert_eq!(signs_of(id), expected.map(Some), "{id}");
        }
    }
}
