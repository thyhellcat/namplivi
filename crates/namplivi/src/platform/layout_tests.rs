//! Tests of `layout`, apart from it: an integration test includes that file by its path, and would
//! run them again.

use namplivi_core::chord::PlacedKey;

use super::layout::{MAPVK_VSC_TO_VK, MapVirtualKeyExW, ToUnicodeEx, sign_on};

#[link(name = "user32")]
unsafe extern "system" {
    fn LoadKeyboardLayoutW(id: *const u16, flags: u32) -> isize;
    fn UnloadKeyboardLayout(layout: isize) -> i32;
    fn GetKeyboardLayoutList(count: i32, list: *mut isize) -> i32;
}

/// Loading a layout is the session's: one test at a time.
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Runs `f` with the layout `id` ("0000080C" for Belgian French) loaded but not made active,
/// then unloads it if it was not loaded before.
fn with_layout<R>(id: &str, f: impl FnOnce(isize) -> R) -> R {
    const KLF_NOTELLSHELL: u32 = 0x80;
    let _turn = TURN.lock().unwrap_or_else(|p| p.into_inner());
    let loaded = || {
        // SAFETY: a count query, then a list of that size.
        unsafe {
            let count = GetKeyboardLayoutList(0, std::ptr::null_mut());
            let mut list = vec![0isize; count.max(0) as usize];
            GetKeyboardLayoutList(count, list.as_mut_ptr());
            list
        }
    };
    let before = loaded();
    let wide: Vec<u16> = id.encode_utf16().chain([0]).collect();
    // SAFETY: a NUL-terminated layout identifier.
    let layout = unsafe { LoadKeyboardLayoutW(wide.as_ptr(), KLF_NOTELLSHELL) };
    assert_ne!(layout, 0, "layout {id}");
    let result = f(layout);
    if !before.contains(&layout) {
        // SAFETY: a layout this test loaded.
        unsafe { UnloadKeyboardLayout(layout) };
    }
    result
}

fn signs(layout: isize) -> Vec<Option<char>> {
    PlacedKey::ALL
        .into_iter()
        .map(|key| sign_on(layout, key))
        .collect()
}

#[test]
fn the_belgian_french_and_american_layouts_give_their_signs_to_the_placed_keys() {
    for (id, expected) in [
        ("0000080C", ['^', '$', 'µ', 'ù']),
        ("0000040C", ['^', '$', '*', 'ù']),
        ("00000409", ['[', ']', '\\', '\'']),
    ] {
        let read = with_layout(id, signs);
        assert_eq!(read, expected.map(Some), "{id}");
    }
}

#[test]
fn reading_a_dead_key_leaves_no_accent_waiting_for_the_next_letter() {
    with_layout("0000080C", |belgian| {
        assert_eq!(sign_on(belgian, PlacedKey::LeftBracket), Some('^'));
        // E as a user types it next, the state changed this time.
        let mut buffer = [0u16; 8];
        let state = [0u8; 256];
        // SAFETY: as in `sign_on`.
        let count = unsafe {
            let e = MapVirtualKeyExW(0x12, MAPVK_VSC_TO_VK, belgian);
            ToUnicodeEx(e, 0x12, state.as_ptr(), buffer.as_mut_ptr(), 8, 0, belgian)
        };
        assert_eq!(
            String::from_utf16_lossy(&buffer[..count.max(0) as usize]),
            "e"
        );
    });
}
