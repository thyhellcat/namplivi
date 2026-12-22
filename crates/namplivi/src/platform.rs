//! What the application asks of the operating system directly. Code above the engine assumes
//! Windows only here, which keeps a macOS version possible.

use namplivi_core::audio::first::{self, Preference};
#[cfg(not(target_os = "macos"))]
use namplivi_core::audio::start::InputAccess;
use namplivi_core::audio::start::{DeviceFacts, INTERNAL_MICROPHONE};

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::{
    OutlineQuiet, RowEdit, SystemChords, activate, alert, alert_escaped,
    another_application_in_front, ask_for_the_input, bring_to_front, device_arrivals,
    double_click_time, drives, focus_tab_strip, focus_within, forget_typing, in_menu_mode,
    input_access, is_hidden, keep_the_focus_in_read_only_texts, local_time,
    log_voiceover_permission, outline_beside_selected_row, outline_close, outline_edit_rows,
    outline_is_open, outline_item_under_pointer, outline_on_press, outline_say, outline_set_label,
    outline_two_state_boxes, register_system_chords, say_behind_another_application,
    say_value_left_unsaid, show_refusal, tab_strip_takes_the_focus, wait_for_process_end,
    withdraw_what_is_behind,
};

/// Writes to the log whether macOS lets Namplivi control VoiceOver.
#[cfg(not(target_os = "macos"))]
pub fn log_voiceover_permission() {}

/// Has VoiceOver, or else a system voice, say a text while another application is in front, then tells
/// how. `false` where Prism's voice is heard from there: nothing is said then.
#[cfg(not(target_os = "macos"))]
pub fn say_behind_another_application(
    _text: &str,
    _language: &str,
    _tell: impl FnOnce(Result<String, namplivi_core::voiceover::Unsaid>) + Send + 'static,
) -> bool {
    false
}

/// Takes back what `say_behind_another_application` has not had said yet.
#[cfg(not(target_os = "macos"))]
pub fn withdraw_what_is_behind() {}

#[cfg(windows)]
mod com;
#[cfg(windows)]
mod layout;
#[cfg(all(test, windows))]
mod layout_tests;
pub mod plugins;
#[cfg(windows)]
mod recycle_bin;
mod updates;
pub use updates::update_port;

/// The chords registered with the system; dropping them gives them back.
#[cfg(not(target_os = "macos"))]
pub type SystemChords = wx_utils::global_hotkeys::GlobalHotkeys;

/// Registers each chord of `bindings` system-wide, through `RegisterHotKey` on Windows; `post`
/// gets its command when it is pressed, on the hot keys' own thread. Returns the handle, `None`
/// when nothing was registered, and the chords that could not be.
#[cfg(not(target_os = "macos"))]
pub fn register_system_chords(
    bindings: Vec<(
        namplivi_core::chord::Chord,
        namplivi_core::commands::CommandId,
    )>,
    post: impl Fn(namplivi_core::commands::CommandId) + Send + 'static,
) -> (Option<SystemChords>, Vec<namplivi_core::chord::Chord>) {
    let keys = bindings
        .iter()
        .map(|&(chord, id)| (key_chord(chord), id))
        .collect();
    let (registered, failed) = SystemChords::register(keys, post);
    let failed = bindings
        .into_iter()
        .map(|(chord, _)| chord)
        .filter(|&chord| failed.contains(&key_chord(chord)))
        .collect();
    (registered, failed)
}

#[cfg(not(target_os = "macos"))]
fn key_chord(chord: namplivi_core::chord::Chord) -> key_chord::KeyChord {
    let accelerator = chord.accelerator();
    let key = accelerator.rsplit('+').next().unwrap_or_default();
    key_chord::KeyChord::new(chord.ctrl, chord.alt, chord.shift, key)
}

/// The system this build runs on, which the core's decisions take as an argument.
pub fn current() -> namplivi_core::platform::Platform {
    if cfg!(target_os = "macos") {
        namplivi_core::platform::Platform::Mac
    } else {
        namplivi_core::platform::Platform::Windows
    }
}

/// Whether the user let Namplivi use the audio input: macOS alone asks.
#[cfg(not(target_os = "macos"))]
pub fn input_access() -> InputAccess {
    InputAccess::Allowed
}

/// Has the system ask the user for the access to the input: only macOS does.
#[cfg(not(target_os = "macos"))]
pub fn ask_for_the_input(answered: impl FnOnce() + Send + 'static) {
    answered();
}

/// One of the buttons of an [`alert`], in the order they are given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertButton {
    First,
    Second,
    Third,
}

/// What the user answered an [`alert`].
#[derive(Clone, Copy, Debug)]
pub struct AlertAnswer {
    pub pressed: AlertButton,
    /// Whether the check box is ticked.
    pub ticked: bool,
}

/// An alert of two or three `buttons`: macOS alone has one to show. Elsewhere, the `safe` one.
#[cfg(not(target_os = "macos"))]
pub fn alert(
    _text: &str,
    _buttons: &[&str],
    safe: AlertButton,
    _check_box: Option<&str>,
) -> AlertAnswer {
    AlertAnswer {
        pressed: safe,
        ticked: false,
    }
}

/// An alert of two or three `buttons` whose `focused` one has the focus while `escaped` answers
/// Escape: macOS alone has one to show. Elsewhere, the `escaped` one.
#[cfg(not(target_os = "macos"))]
pub fn alert_escaped(
    _text: &str,
    _buttons: &[&str],
    _focused: AlertButton,
    escaped: AlertButton,
) -> AlertButton {
    escaped
}

static BUILT_IN_MICROPHONE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// From now on, `input_facts` gives the facts of a MacBook's microphone, measured on one, for any
/// device (`--built-in-microphone`).
pub fn use_built_in_microphone() {
    BUILT_IN_MICROPHONE.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// What is known of the input device `name`, as [`recording_devices`] names it.
pub fn input_facts(name: &str) -> DeviceFacts {
    if BUILT_IN_MICROPHONE.load(std::sync::atomic::Ordering::SeqCst) {
        return DeviceFacts {
            built_in: true,
            external: false,
            source: Some(INTERNAL_MICROPHONE),
        };
    }
    #[cfg(target_os = "macos")]
    return device_facts(name, core_audio::SCOPE_INPUT);
    #[cfg(not(target_os = "macos"))]
    no_facts(name)
}

/// What is known of the output device `name`, as [`asio_drivers`] names it.
pub fn output_facts(name: &str) -> DeviceFacts {
    #[cfg(target_os = "macos")]
    return device_facts(name, core_audio::SCOPE_OUTPUT);
    #[cfg(not(target_os = "macos"))]
    no_facts(name)
}

/// How likely the output device `name`, as [`asio_drivers`] names it, is to be an audio interface.
pub fn output_preference(name: &str) -> Preference {
    if cfg!(target_os = "macos") {
        first::of_device(output_facts(name))
    } else {
        first::of_driver(name)
    }
}

/// The same of the input device `name`, as [`recording_devices`] names it.
pub fn input_preference(name: &str) -> Preference {
    if cfg!(target_os = "macos") {
        first::of_device(input_facts(name))
    } else {
        first::of_driver(name)
    }
}

/// The name of an ASIO driver does not say what is behind it.
#[cfg(not(target_os = "macos"))]
fn no_facts(_name: &str) -> DeviceFacts {
    DeviceFacts::default()
}

#[cfg(target_os = "macos")]
fn device_facts(name: &str, scope: u32) -> DeviceFacts {
    core_audio_devices(scope)
        .into_iter()
        .find(|(_, device)| device == name)
        .map(|(device, _)| core_audio::facts(device, scope))
        .unwrap_or_default()
}

/// The languages of the system's interface, most preferred first, as locale names such as
/// `"fr-FR"`: on Windows, the one display language of the user's session, not the regional
/// format; on the Mac, the user's preferred languages.
#[cfg(windows)]
pub fn system_languages() -> Vec<String> {
    system_language().into_iter().collect()
}

#[cfg(target_os = "macos")]
pub use mac::system_languages;

#[cfg(windows)]
fn system_language() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
        fn LCIDToLocaleName(locale: u32, name: *mut u16, length: i32, flags: u32) -> i32;
    }
    // LOCALE_NAME_MAX_LENGTH.
    let mut name = [0u16; 85];
    // SAFETY: the first call takes no argument; the second writes at most `name.len()` UTF-16
    // units, terminator included, into `name`, and returns how many it wrote (0 on failure).
    let written = unsafe {
        let language = u32::from(GetUserDefaultUILanguage());
        LCIDToLocaleName(language, name.as_mut_ptr(), name.len() as i32, 0)
    };
    let length = usize::try_from(written).ok()?.checked_sub(1)?;
    String::from_utf16(&name[..length]).ok()
}

/// Makes the calling thread a single-threaded apartment of COM, for the life of the thread: the
/// thread that creates, opens and closes the engine's devices. An ASIO driver declared
/// "Apartment" is not created from the multithreaded apartment (`E_NOINTERFACE`, measured).
#[cfg(windows)]
pub fn join_com_apartment() {
    const COINIT_APARTMENTTHREADED: u32 = 2;
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(reserved: *const std::ffi::c_void, model: u32) -> i32;
    }
    // SAFETY: no reserved pointer. S_FALSE when already joined is fine; a thread already in
    // another apartment keeps it.
    unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED) };
}

#[cfg(not(windows))]
pub fn join_com_apartment() {}

/// `MSG`.
#[cfg(windows)]
#[repr(C)]
struct Msg {
    window: *mut std::ffi::c_void,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    point: [i32; 2],
    private: u32,
}

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn TranslateMessage(message: *const Msg) -> i32;
    fn DispatchMessageW(message: *const Msg) -> isize;
}

/// Dispatches every window message waiting for the calling thread, then returns. The engine's
/// thread is JUCE's message thread: JUCE's timers and device notifications, a driver's reset
/// among them, run there and only while it pumps.
#[cfg(windows)]
pub fn pump_messages() {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn PeekMessageW(m: *mut Msg, w: *mut std::ffi::c_void, a: u32, b: u32, r: u32) -> i32;
    }
    const PM_REMOVE: u32 = 1;
    let mut message = std::mem::MaybeUninit::<Msg>::zeroed();
    // SAFETY: a message buffer of the system's layout, read only once filled.
    while unsafe { PeekMessageW(message.as_mut_ptr(), std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0
    {
        // SAFETY: PeekMessageW filled it.
        unsafe {
            TranslateMessage(message.as_ptr());
            DispatchMessageW(message.as_ptr());
        }
    }
}

#[cfg(not(windows))]
pub fn pump_messages() {}

/// How many device interfaces Windows has announced arriving since the first call: a device
/// plugged in or enabled again. The count starts at the first call, which registers for them.
#[cfg(windows)]
pub fn device_arrivals() -> u64 {
    use std::sync::Once;
    use std::sync::atomic::{AtomicU64, Ordering};
    static ARRIVALS: AtomicU64 = AtomicU64::new(0);
    static REGISTER: Once = Once::new();
    #[repr(C)]
    struct Filter {
        size: u32,
        flags: u32,
        kind: u32,
        reserved: u32,
        // The largest member of the filter's union: an instance id of 200 wide characters.
        target: [u16; 200],
    }
    type Callback = unsafe extern "system" fn(
        *mut std::ffi::c_void,
        *mut std::ffi::c_void,
        u32,
        *const std::ffi::c_void,
        u32,
    ) -> u32;
    #[link(name = "cfgmgr32")]
    unsafe extern "system" {
        fn CM_Register_Notification(
            filter: *const Filter,
            context: *mut std::ffi::c_void,
            callback: Callback,
            handle: *mut *mut std::ffi::c_void,
        ) -> u32;
    }
    unsafe extern "system" fn arrived(
        _: *mut std::ffi::c_void,
        _: *mut std::ffi::c_void,
        action: u32,
        _: *const std::ffi::c_void,
        _: u32,
    ) -> u32 {
        const CM_NOTIFY_ACTION_DEVICEINTERFACEARRIVAL: u32 = 0;
        if action == CM_NOTIFY_ACTION_DEVICEINTERFACEARRIVAL {
            ARRIVALS.fetch_add(1, Ordering::AcqRel);
        }
        0
    }
    REGISTER.call_once(|| {
        const CM_NOTIFY_FILTER_FLAG_ALL_INTERFACE_CLASSES: u32 = 1;
        const CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE: u32 = 0;
        let filter = Filter {
            size: size_of::<Filter>() as u32,
            flags: CM_NOTIFY_FILTER_FLAG_ALL_INTERFACE_CLASSES,
            kind: CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE,
            reserved: 0,
            target: [0; 200],
        };
        let mut handle = std::ptr::null_mut();
        // SAFETY: a filter of the system's layout; the registration lives as long as the process.
        unsafe { CM_Register_Notification(&filter, std::ptr::null_mut(), arrived, &mut handle) };
    });
    ARRIVALS.load(Ordering::Acquire)
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn device_arrivals() -> u64 {
    0
}

/// The list `--asio-list` names, under `HKEY_CURRENT_USER`, set once at launch.
static ASIO_LIST: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Reads the ASIO drivers from `key`, under `HKEY_CURRENT_USER`, in place of the system's list,
/// for the rest of the run (`--asio-list`).
pub fn use_asio_list(key: &str) {
    let _ = ASIO_LIST.set(key.to_string());
}

/// Whether `--asio-list` replaced the system's list of ASIO drivers.
pub fn asio_list_replaced() -> bool {
    ASIO_LIST.get().is_some()
}

/// The ASIO drivers installed, by name, in the order of the system's list
/// (`HKLM\SOFTWARE\ASIO`, or the one `--asio-list` names), read as JUCE reads it: no driver's DLL
/// is loaded.
#[cfg(windows)]
pub fn asio_drivers() -> Vec<String> {
    let (root, list) = match ASIO_LIST.get() {
        Some(key) => (asio::HKEY_CURRENT_USER, key.as_str()),
        None => (asio::HKEY_LOCAL_MACHINE, "SOFTWARE\\ASIO"),
    };
    asio::drivers(root, list, asio::HKEY_CLASSES_ROOT, "CLSID")
}

/// macOS: the Core Audio devices that play, by the names the engine lists them by, which are
/// JUCE's: each device's name, those JUCE aggregates itself left out, the same name twice numbered
/// " (1)", " (2)"... No device is opened.
#[cfg(target_os = "macos")]
pub fn asio_drivers() -> Vec<String> {
    core_audio_names(core_audio::SCOPE_OUTPUT)
}

/// The devices that record, by the names the engine lists them by: on Windows the ASIO drivers,
/// each its own input; on macOS the Core Audio devices with an input, named as
/// [`asio_drivers`] names those that play. No device is opened.
#[cfg(target_os = "macos")]
pub fn recording_devices() -> Vec<String> {
    core_audio_names(core_audio::SCOPE_INPUT)
}

#[cfg(not(target_os = "macos"))]
pub fn recording_devices() -> Vec<String> {
    asio_drivers()
}

#[cfg(target_os = "macos")]
fn core_audio_names(scope: u32) -> Vec<String> {
    core_audio_devices(scope)
        .into_iter()
        .map(|(_, name)| name)
        .collect()
}

/// The devices with a channel in `scope`, by their Core Audio number and their name here.
#[cfg(target_os = "macos")]
fn core_audio_devices(scope: u32) -> Vec<(u32, String)> {
    let (devices, mut names): (Vec<u32>, Vec<String>) = core_audio::devices()
        .into_iter()
        .filter(|&device| core_audio::channels(device, scope) > 0)
        .filter_map(|device| Some((device, core_audio::name(device)?)))
        .filter(|(_, name)| !name.starts_with("_JucePrivateAggregateDevice_"))
        .unzip();
    // As JUCE's StringArray::appendNumbersToDuplicates(false, true).
    for i in 0..names.len() {
        let original = names[i].clone();
        if !names[i + 1..].contains(&original) {
            continue;
        }
        let mut number = 1;
        names[i] = format!("{original} ({number})");
        for later in names.iter_mut().skip(i + 1) {
            if *later == original {
                number += 1;
                *later = format!("{original} ({number})");
            }
        }
    }
    devices.into_iter().zip(names).collect()
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn asio_drivers() -> Vec<String> {
    Vec::new()
}

/// The few Core Audio and CoreFoundation calls that list the devices.
#[cfg(target_os = "macos")]
mod core_audio {
    use std::ffi::c_void;

    const fn four(code: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*code)
    }
    const SYSTEM_OBJECT: u32 = 1;
    const DEVICES: u32 = four(b"dev#");
    const DEVICE_NAME: u32 = four(b"lnam");
    const STREAM_CONFIGURATION: u32 = four(b"slay");
    const TRANSPORT: u32 = four(b"tran");
    const BUILT_IN: u32 = four(b"bltn");
    /// USB, FireWire, Thunderbolt, PCI and AVB.
    const EXTERNAL: [u32; 5] = [
        four(b"usb "),
        four(b"1394"),
        four(b"thun"),
        four(b"pci "),
        four(b"eavb"),
    ];
    const DATA_SOURCE: u32 = four(b"ssrc");
    const SCOPE_GLOBAL: u32 = four(b"glob");
    pub const SCOPE_OUTPUT: u32 = four(b"outp");
    pub const SCOPE_INPUT: u32 = four(b"inpt");
    const UTF8: u32 = 0x0800_0100;

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }

    #[link(name = "CoreAudio", kind = "framework")]
    unsafe extern "C" {
        fn AudioObjectGetPropertyDataSize(
            object: u32,
            address: *const Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
        ) -> i32;
        fn AudioObjectGetPropertyData(
            object: u32,
            address: *const Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
            data: *mut c_void,
        ) -> i32;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringGetLength(string: *const c_void) -> isize;
        fn CFStringGetMaximumSizeForEncoding(length: isize, encoding: u32) -> isize;
        fn CFStringGetCString(
            string: *const c_void,
            buffer: *mut u8,
            size: isize,
            encoding: u32,
        ) -> u8;
        fn CFRelease(object: *const c_void);
    }

    /// The property's bytes, in a buffer aligned for any of its fields.
    fn property(object: u32, selector: u32, scope: u32) -> Option<Vec<u64>> {
        let address = Address {
            selector,
            scope,
            element: 0,
        };
        let mut size = 0u32;
        // SAFETY: an address and an out-size.
        if unsafe {
            AudioObjectGetPropertyDataSize(object, &address, 0, std::ptr::null(), &mut size)
        } != 0
        {
            return None;
        }
        let mut data = vec![0u64; (size as usize).div_ceil(8).max(1)];
        // SAFETY: a buffer of at least `size` bytes.
        let status = unsafe {
            AudioObjectGetPropertyData(
                object,
                &address,
                0,
                std::ptr::null(),
                &mut size,
                data.as_mut_ptr().cast(),
            )
        };
        (status == 0).then_some(data)
    }

    pub fn devices() -> Vec<u32> {
        let Some(data) = property(SYSTEM_OBJECT, DEVICES, SCOPE_GLOBAL) else {
            return Vec::new();
        };
        // SAFETY: the property is an array of AudioObjectIDs, u32s, in the buffer's bytes.
        let ids =
            unsafe { std::slice::from_raw_parts(data.as_ptr().cast::<u32>(), data.len() * 2) };
        let mut size = 0u32;
        let address = Address {
            selector: DEVICES,
            scope: SCOPE_GLOBAL,
            element: 0,
        };
        // SAFETY: as in `property`.
        unsafe {
            AudioObjectGetPropertyDataSize(SYSTEM_OBJECT, &address, 0, std::ptr::null(), &mut size)
        };
        ids[..(size as usize / 4).min(ids.len())].to_vec()
    }

    /// The channels the device plays, or records, by `scope`: the sum over its streams'
    /// AudioBufferList, whose buffers, of 16 bytes each, start at byte 8.
    pub fn channels(device: u32, scope: u32) -> u32 {
        let Some(data) = property(device, STREAM_CONFIGURATION, scope) else {
            return 0;
        };
        // SAFETY: the buffer holds an AudioBufferList of `count` buffers.
        let bytes =
            unsafe { std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), data.len() * 8) };
        let word = |at: usize| {
            bytes
                .get(at..at + 4)
                .map_or(0, |w| u32::from_ne_bytes([w[0], w[1], w[2], w[3]]))
        };
        let count = word(0) as usize;
        (0..count).map(|b| word(8 + 16 * b)).sum()
    }

    /// Where the device is and which of its ports is in use in `scope`. A device with no port to
    /// choose, an interface for one, has no data source.
    pub fn facts(device: u32, scope: u32) -> namplivi_core::audio::start::DeviceFacts {
        let word = |selector, scope| {
            // The property is one u32, in the first bytes of the buffer.
            let data = property(device, selector, scope)?;
            let [a, b, c, d, ..] = data[0].to_ne_bytes();
            Some(u32::from_ne_bytes([a, b, c, d]))
        };
        let transport = word(TRANSPORT, SCOPE_GLOBAL);
        namplivi_core::audio::start::DeviceFacts {
            built_in: transport == Some(BUILT_IN),
            external: transport.is_some_and(|transport| EXTERNAL.contains(&transport)),
            source: word(DATA_SOURCE, scope).map(u32::to_be_bytes),
        }
    }

    pub fn name(device: u32) -> Option<String> {
        let data = property(device, DEVICE_NAME, SCOPE_GLOBAL)?;
        let string = data[0] as *const c_void;
        if string.is_null() {
            return None;
        }
        // SAFETY: a CFString the property gave, released once copied.
        unsafe {
            let size = CFStringGetMaximumSizeForEncoding(CFStringGetLength(string), UTF8) + 1;
            let mut buffer = vec![0u8; size.max(1) as usize];
            let copied = CFStringGetCString(string, buffer.as_mut_ptr(), size, UTF8);
            CFRelease(string);
            if copied == 0 {
                return None;
            }
            let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
            Some(String::from_utf8_lossy(&buffer[..end]).into_owned())
        }
    }
}

#[cfg(windows)]
mod asio {
    use std::ffi::c_void;

    pub type Hkey = *mut c_void;
    pub const HKEY_CLASSES_ROOT: Hkey = 0x8000_0000_usize as Hkey;
    pub const HKEY_CURRENT_USER: Hkey = 0x8000_0001_usize as Hkey;
    pub const HKEY_LOCAL_MACHINE: Hkey = 0x8000_0002_usize as Hkey;
    const KEY_READ: u32 = 0x2_0019;
    const RRF_RT_REG_SZ: u32 = 0x2;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            key: Hkey,
            sub: *const u16,
            options: u32,
            access: u32,
            out: *mut Hkey,
        ) -> i32;
        fn RegEnumKeyExW(
            key: Hkey,
            index: u32,
            name: *mut u16,
            length: *mut u32,
            reserved: *mut u32,
            class: *mut u16,
            class_length: *mut u32,
            written: *mut c_void,
        ) -> i32;
        fn RegGetValueW(
            key: Hkey,
            sub: *const u16,
            value: *const u16,
            flags: u32,
            kind: *mut u32,
            data: *mut c_void,
            length: *mut u32,
        ) -> i32;
        fn RegCloseKey(key: Hkey) -> i32;
    }

    /// An open key, closed when dropped.
    struct Key(Hkey);

    impl Key {
        fn open(parent: Hkey, path: &str) -> Option<Key> {
            let path = super::wide_z(path);
            let mut key = std::ptr::null_mut();
            // SAFETY: a NUL-terminated path; `key` is written on success.
            let status = unsafe { RegOpenKeyExW(parent, path.as_ptr(), 0, KEY_READ, &mut key) };
            (status == 0).then_some(Key(key))
        }

        /// The names of its subkeys, in the registry's order.
        fn subkeys(&self) -> Vec<String> {
            let mut names = Vec::new();
            for index in 0.. {
                let mut name = [0u16; 256];
                let mut length = name.len() as u32;
                // SAFETY: `name` holds `length` characters; the optional outputs are null.
                let status = unsafe {
                    RegEnumKeyExW(
                        self.0,
                        index,
                        name.as_mut_ptr(),
                        &mut length,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    )
                };
                if status != 0 {
                    break;
                }
                names.push(String::from_utf16_lossy(&name[..length as usize]));
            }
            names
        }

        /// The text value `value` of the subkey `sub` (`""` for the key itself, `None` for the
        /// default value).
        fn text(&self, sub: &str, value: Option<&str>) -> Option<String> {
            let sub = super::wide_z(sub);
            let value = value.map(super::wide_z);
            let value = value.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
            let mut data = [0u16; 1024];
            let mut length = std::mem::size_of_val(&data) as u32;
            // SAFETY: NUL-terminated names; `data` holds `length` bytes.
            let status = unsafe {
                RegGetValueW(
                    self.0,
                    sub.as_ptr(),
                    value,
                    RRF_RT_REG_SZ,
                    std::ptr::null_mut(),
                    data.as_mut_ptr().cast(),
                    &mut length,
                )
            };
            if status != 0 {
                return None;
            }
            let characters = (length as usize / 2).saturating_sub(1);
            Some(String::from_utf16_lossy(&data[..characters]))
        }
    }

    impl Drop for Key {
        fn drop(&mut self) {
            // SAFETY: a key this value opened.
            unsafe { RegCloseKey(self.0) };
        }
    }

    /// The drivers listed under `list`, each kept, as JUCE keeps it, when it is not one of the two
    /// JUCE leaves out and its class names a DLL under `classes`; named by its description, else
    /// by its key.
    pub fn drivers(list_root: Hkey, list: &str, classes_root: Hkey, classes: &str) -> Vec<String> {
        let Some(list) = Key::open(list_root, list) else {
            return Vec::new();
        };
        let Some(classes) = Key::open(classes_root, classes) else {
            return Vec::new();
        };
        list.subkeys()
            .into_iter()
            .filter(|key| {
                !(key.starts_with("ASIO DirectX Full Duplex") || key == "ASIO Multimedia Driver")
            })
            .filter_map(|key| {
                let class = list.text(&key, Some("CLSID"))?;
                let dll = classes.text(&format!("{class}\\InprocServer32"), None)?;
                if dll.is_empty() {
                    return None;
                }
                Some(
                    list.text(&key, Some("Description"))
                        .filter(|name| !name.is_empty())
                        .unwrap_or(key),
                )
            })
            .collect()
    }

    /// The DLL each driver's class names, for the tests.
    #[cfg(test)]
    pub fn driver_dlls() -> Vec<String> {
        let (Some(list), Some(classes)) = (
            Key::open(HKEY_LOCAL_MACHINE, "SOFTWARE\\ASIO"),
            Key::open(HKEY_CLASSES_ROOT, "CLSID"),
        ) else {
            return Vec::new();
        };
        list.subkeys()
            .into_iter()
            .filter_map(|key| {
                let class = list.text(&key, Some("CLSID"))?;
                classes.text(&format!("{class}\\InprocServer32"), None)
            })
            .collect()
    }
}

/// Lets the process `process` take the foreground, which this one may hand on while it has it.
#[cfg(windows)]
pub fn allow_foreground(process: u32) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn AllowSetForegroundWindow(process: u32) -> i32;
    }
    // SAFETY: a plain value; a refusal changes nothing.
    unsafe { AllowSetForegroundWindow(process) };
}

#[cfg(not(windows))]
pub fn allow_foreground(_process: u32) {}

/// Waits up to `limit` for the process `process` to end: whether it has, or was not there.
#[cfg(windows)]
pub fn wait_for_process_end(process: u32, limit: std::time::Duration) -> bool {
    use std::ffi::c_void;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const WAIT_OBJECT_0: u32 = 0;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, process: u32) -> *mut c_void;
        fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    // SAFETY: plain values; a null handle means the process is gone.
    let handle = unsafe { OpenProcess(SYNCHRONIZE, 0, process) };
    if handle.is_null() {
        return true;
    }
    let milliseconds = u32::try_from(limit.as_millis()).unwrap_or(u32::MAX - 1);
    // SAFETY: the handle just opened, closed right after and never used again.
    let ended = unsafe { WaitForSingleObject(handle, milliseconds) } == WAIT_OBJECT_0;
    unsafe { CloseHandle(handle) };
    ended
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn wait_for_process_end(_process: u32, _limit: std::time::Duration) -> bool {
    true
}

/// Shows `text` in an error box titled "Namplivi", owned by no window, and returns once its user
/// has closed it: for a refusal that comes before wxWidgets starts.
#[cfg(windows)]
pub fn show_refusal(text: &str) {
    use std::ffi::c_void;
    const MB_OK: u32 = 0x0;
    const MB_ICONERROR: u32 = 0x10;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            window: *mut c_void,
            text: *const u16,
            caption: *const u16,
            kind: u32,
        ) -> i32;
    }
    let text = wide_z(text);
    let caption = wide_z("Namplivi");
    // SAFETY: two null-terminated strings that outlive the call; no owner window.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            caption.as_ptr(),
            MB_OK | MB_ICONERROR,
        )
    };
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn show_refusal(text: &str) {
    eprintln!("{text}");
}

/// Holds the mutex named `name` until the process ends, when Windows lets go of it.
#[cfg(windows)]
pub fn hold_mutex_for_the_run(name: &str) {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateMutexW(attributes: *const c_void, owner: i32, name: *const u16) -> *mut c_void;
    }
    let name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: a null-terminated name; the handle is never closed, on purpose.
    unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
}

#[cfg(not(windows))]
pub fn hold_mutex_for_the_run(_name: &str) {}

/// The folder of the user's local application data: `%LOCALAPPDATA%` on Windows,
/// `~/Library/Application Support` elsewhere.
#[cfg(windows)]
pub fn local_data_folder() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from)
}

#[cfg(not(windows))]
pub fn local_data_folder() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME")
        .map(|home| std::path::PathBuf::from(home).join("Library/Application Support"))
}

/// The user's documents folder, wherever the system keeps it: it may be redirected, to OneDrive
/// for one, which the profile's `Documents` would miss.
#[cfg(windows)]
pub fn documents_folder() -> Option<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;

    use com::Guid;
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHGetKnownFolderPath(
            id: *const Guid,
            flags: u32,
            token: *mut std::ffi::c_void,
            path: *mut *mut u16,
        ) -> i32;
    }
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoTaskMemFree(memory: *mut std::ffi::c_void);
    }
    // FOLDERID_Documents.
    const DOCUMENTS: Guid = Guid(
        0xFDD3_9AD0,
        0x238F,
        0x46AF,
        [0xAD, 0xB4, 0x6C, 0x85, 0x48, 0x03, 0x69, 0xC7],
    );
    let mut path: *mut u16 = std::ptr::null_mut();
    // SAFETY: a valid identifier and out pointer; the string returned is freed below, even on
    // failure, as the function requires.
    let result = unsafe { SHGetKnownFolderPath(&DOCUMENTS, 0, std::ptr::null_mut(), &mut path) };
    let folder = (result == 0 && !path.is_null()).then(|| {
        // SAFETY: the system returned a NUL-terminated string, which lives until it is freed.
        let length = (0..).take_while(|&i| unsafe { *path.add(i) } != 0).count();
        let wide = unsafe { std::slice::from_raw_parts(path, length) };
        std::path::PathBuf::from(std::ffi::OsString::from_wide(wide))
    });
    // SAFETY: allocated by the system, or null, which it accepts.
    unsafe { CoTaskMemFree(path.cast()) };
    folder
}

#[cfg(not(windows))]
pub fn documents_folder() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join("Documents"))
}

/// Brings the top-level window `window` to the front, restored if it was minimized; over a
/// dialog it owns, that dialog takes the foreground, the window being disabled under it. Windows
/// lets it take the foreground when the process in front allowed it (`allow_foreground`).
#[cfg(windows)]
pub fn bring_to_front(window: *mut std::ffi::c_void) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn IsIconic(window: *mut std::ffi::c_void) -> i32;
        fn ShowWindow(window: *mut std::ffi::c_void, command: i32) -> i32;
        fn GetLastActivePopup(window: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
        fn SetForegroundWindow(window: *mut std::ffi::c_void) -> i32;
    }
    const SW_RESTORE: i32 = 9;
    // SAFETY: a window handle of this process, used on its own thread.
    unsafe {
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        // The window itself when it owns no popup.
        SetForegroundWindow(GetLastActivePopup(window));
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn bring_to_front(_window: *mut std::ffi::c_void) {}

/// Whether a window of another process has the foreground. Not while none has it, as when one
/// window gives way to the next.
#[cfg(windows)]
pub fn another_application_in_front() -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetForegroundWindow() -> *mut std::ffi::c_void;
        fn GetWindowThreadProcessId(window: *mut std::ffi::c_void, process: *mut u32) -> u32;
    }
    let mut process = 0;
    // SAFETY: a window that ended since leaves the process at 0.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
    process != 0 && process != std::process::id()
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn another_application_in_front() -> bool {
    false
}

/// Activates the top-level window `window` of this thread, as a click on it would: the window
/// gets its activation message, which gives the focus back to the control it had.
#[cfg(windows)]
pub fn activate(window: *mut std::ffi::c_void) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetActiveWindow(window: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    }
    // SAFETY: a window handle of this process, used on its own thread.
    unsafe {
        SetActiveWindow(window);
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn activate(_window: *mut std::ffi::c_void) {}

/// Whether this thread is in a menu's modal loop: a menu of the bar is open. Windows documents
/// that a menu accelerator sends the opening message of its menu too, outside that loop.
#[cfg(windows)]
pub fn in_menu_mode() -> bool {
    #[repr(C)]
    struct GuiThreadInfo {
        size: u32,
        flags: u32,
        windows: [*mut std::ffi::c_void; 6],
        caret: [i32; 4],
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetGUIThreadInfo(thread: u32, info: *mut GuiThreadInfo) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    const GUI_INMENUMODE: u32 = 0x4;
    let mut info = GuiThreadInfo {
        size: std::mem::size_of::<GuiThreadInfo>() as u32,
        flags: 0,
        windows: [std::ptr::null_mut(); 6],
        caret: [0; 4],
    };
    // SAFETY: a structure of the size it declares, filled for this thread.
    let read = unsafe { GetGUIThreadInfo(GetCurrentThreadId(), &mut info) } != 0;
    read && info.flags & GUI_INMENUMODE != 0
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn in_menu_mode() -> bool {
    false
}

/// The longest time between the two clicks of a double click, which the user sets in Windows.
#[cfg(windows)]
pub fn double_click_time() -> std::time::Duration {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetDoubleClickTime() -> u32;
    }
    // SAFETY: a plain query of a system setting.
    std::time::Duration::from_millis(u64::from(unsafe { GetDoubleClickTime() }))
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn double_click_time() -> std::time::Duration {
    std::time::Duration::from_millis(500)
}

/// The drives of the computer, each with the name it is shown by: those with a letter, absent or
/// empty ones included. No disk is asked anything.
#[cfg(not(target_os = "macos"))]
pub fn drives() -> Vec<(std::path::PathBuf, String)> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLogicalDrives() -> u32;
    }
    // SAFETY: no argument; one bit for each letter.
    let letters = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|at| letters & (1 << at) != 0)
        .map(|at| {
            let name = format!("{}:", char::from(b'A' + at));
            (std::path::PathBuf::from(format!("{name}\\")), name)
        })
        .collect()
}

/// `time` on this computer's clock; `None` for one the system cannot write as a date.
#[cfg(not(target_os = "macos"))]
pub fn local_time(time: std::time::SystemTime) -> Option<namplivi_core::log::LocalTime> {
    /// `SYSTEMTIME`: year, month, day of the week, day, hour, minute, second, milliseconds.
    type Moment = [u16; 8];
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn FileTimeToSystemTime(time: *const [u32; 2], moment: *mut Moment) -> i32;
        fn SystemTimeToTzSpecificLocalTime(
            zone: *const std::ffi::c_void,
            universal: *const Moment,
            local: *mut Moment,
        ) -> i32;
    }
    /// From 1601, where Windows counts from, to 1970, in tenths of a microsecond.
    const TO_1970: u64 = 116_444_736_000_000_000;
    let since = time.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos() / 100;
    let ticks = u64::try_from(since).ok()?.checked_add(TO_1970)?;
    let file_time = [ticks as u32, (ticks >> 32) as u32];
    let (mut universal, mut local) = (Moment::default(), Moment::default());
    // SAFETY: plain structures laid out as Windows', written by the calls; a null zone is the
    // computer's own.
    let done = unsafe {
        FileTimeToSystemTime(&file_time, &mut universal) != 0
            && SystemTimeToTzSpecificLocalTime(std::ptr::null(), &universal, &mut local) != 0
    };
    let [year, month, _, day, hour, minute, second, _] = local.map(u32::from);
    done.then_some(namplivi_core::log::LocalTime {
        year: year as i32,
        month,
        day,
        hour,
        minute,
        second,
    })
}

/// Whether the system's file manager leaves `entry` out of what it shows.
#[cfg(not(target_os = "macos"))]
pub fn is_hidden(entry: &std::fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 2;
    entry
        .metadata()
        .is_ok_and(|facts| facts.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0)
}

/// Whether the keyboard focus of this thread is on a control inside `window`.
#[cfg(windows)]
pub fn focus_within(window: *mut std::ffi::c_void) -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetFocus() -> *mut std::ffi::c_void;
        fn IsChild(parent: *mut std::ffi::c_void, window: *mut std::ffi::c_void) -> i32;
    }
    // SAFETY: a window handle of this process, used on its own thread; a null focus is no child.
    unsafe {
        let focus = GetFocus();
        !focus.is_null() && IsChild(window, focus) != 0
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn focus_within(_window: *mut std::ffi::c_void) -> bool {
    false
}

/// Keeps the control of the main window `window` that has the focus as Windows+M minimizes it, and
/// gives it the focus back once the window is restored, whatever restores it. That minimizing
/// deactivates the window already minimized, when wxWidgets saves no focus: restored, wxWidgets gives
/// the focus to the control it saved before, or to the window's first one.
///
/// Windows restores it by a system command (Alt+Tab, the taskbar), at whose very end wxWidgets gives
/// the focus once more: the control has it back after that. A program restores it by `ShowWindow`
/// (`bring_to_front`), which activates it, gives its frame the focus of the control, then activates it
/// again: the control has it back at each activation, and is kept again as the frame takes its focus.
#[cfg(windows)]
pub fn keep_focus_through_minimizing(window: *mut std::ffi::c_void) {
    use std::cell::Cell;
    use std::ffi::c_void;
    use std::ptr::null_mut;
    type Subclass =
        unsafe extern "system" fn(*mut c_void, u32, usize, isize, usize, usize) -> isize;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetFocus() -> *mut c_void;
        fn SetFocus(window: *mut c_void) -> *mut c_void;
        fn IsIconic(window: *mut c_void) -> i32;
        fn IsChild(parent: *mut c_void, window: *mut c_void) -> i32;
        fn IsWindowVisible(window: *mut c_void) -> i32;
        fn IsWindowEnabled(window: *mut c_void) -> i32;
    }
    #[link(name = "comctl32")]
    unsafe extern "system" {
        fn SetWindowSubclass(window: *mut c_void, proc: Subclass, id: usize, data: usize) -> i32;
        fn RemoveWindowSubclass(window: *mut c_void, proc: Subclass, id: usize) -> i32;
        fn DefSubclassProc(window: *mut c_void, message: u32, w: usize, l: isize) -> isize;
    }
    const WM_ACTIVATE: u32 = 0x0006;
    const WM_SETFOCUS: u32 = 0x0007;
    const WM_NCDESTROY: u32 = 0x0082;
    const WM_SYSCOMMAND: u32 = 0x0112;
    const WA_INACTIVE: usize = 0;
    const SC_RESTORE: usize = 0xF120;
    unsafe extern "system" fn frame(
        window: *mut c_void,
        message: u32,
        w: usize,
        l: isize,
        id: usize,
        data: usize,
    ) -> isize {
        // SAFETY: `data` is the box given to SetWindowSubclass, freed only below; the handles are
        // of this thread's windows, and IsChild refuses one destroyed since.
        unsafe {
            let kept = &*(data as *const Cell<*mut c_void>);
            let comes_back = match message {
                WM_ACTIVATE => w & 0xFFFF != WA_INACTIVE && IsIconic(window) == 0,
                WM_SYSCOMMAND => w & 0xFFF0 == SC_RESTORE,
                _ => false,
            };
            if comes_back {
                let control = kept.get();
                let result = DefSubclassProc(window, message, w, l);
                kept.set(null_mut());
                if IsChild(window, control) != 0
                    && IsWindowVisible(control) != 0
                    && IsWindowEnabled(control) != 0
                {
                    SetFocus(control);
                }
                return result;
            }
            match message {
                WM_ACTIVATE if w & 0xFFFF == WA_INACTIVE && focus_within(window) => {
                    let minimized = IsIconic(window) != 0;
                    kept.set(if minimized { GetFocus() } else { null_mut() });
                }
                WM_SETFOCUS if IsChild(window, w as *mut c_void) != 0 => {
                    kept.set(w as *mut c_void);
                }
                WM_NCDESTROY => {
                    RemoveWindowSubclass(window, frame, id);
                    drop(Box::from_raw(data as *mut Cell<*mut c_void>));
                }
                _ => {}
            }
            DefSubclassProc(window, message, w, l)
        }
    }
    let kept = Box::into_raw(Box::new(Cell::new(null_mut::<c_void>())));
    // SAFETY: the window lives on this thread; its box is freed as it is destroyed.
    if unsafe { SetWindowSubclass(window, frame, 1, kept as usize) } == 0 {
        // SAFETY: never given to the window.
        drop(unsafe { Box::from_raw(kept) });
    }
}

#[cfg(not(windows))]
pub fn keep_focus_through_minimizing(_window: *mut std::ffi::c_void) {}

/// A read-only field of one line in `parent`, which Tab stops on.
#[cfg(not(target_os = "macos"))]
pub fn read_only_field(parent: &wxdragon::prelude::Panel) -> wxdragon::prelude::TextCtrl {
    use wxdragon::prelude::*;
    let field = TextCtrl::builder(parent)
        .with_style(TextCtrlStyle::ReadOnly)
        .build();
    // wxWidgets leaves a single-line read-only field out of Tab's round.
    field.enable_focus_from_keyboard();
    mark_tab_stop(field.get_handle());
    field
}

/// The same on a Mac, where a read-only field made for one line is a static text, which never has
/// the focus: a text view, the field made for several lines, can have it.
#[cfg(target_os = "macos")]
pub fn read_only_field(parent: &wxdragon::prelude::Panel) -> wxdragon::prelude::TextCtrl {
    use wxdragon::prelude::*;
    /// The height wxWidgets gives a field of one line; it makes this one five lines high.
    const ONE_LINE: i32 = 24;
    TextCtrl::builder(parent)
        .with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly | TextCtrlStyle::NoVScroll)
        .with_size(Size::new(-1, ONE_LINE))
        .build()
}

/// Gives `control` the accessible name `label` on a Mac, where the label wxWidgets sets on it names
/// nothing, and the one beside it names it through another object. On Windows either names it.
pub fn name_by_its_label(control: &impl wxdragon::prelude::WxWidget, label: &str) {
    if cfg!(target_os = "macos") {
        control.set_accessibility_label(label);
    }
}

/// Names the items of a submenu of the menu bar of the window `frame` for the screen readers:
/// `path` is the place of its menu in the bar, then its own in that menu. Windows shows the `&&` of
/// an item's label as one `&`, but gives the readers the label as it is written: they say both.
#[cfg(windows)]
pub fn name_menu_items(frame: *mut std::ffi::c_void, path: [i32; 2], names: &[String]) {
    use std::ffi::c_void;

    use com::Guid;
    const ACC_PROP_SERVICES: Guid = Guid(
        0xb5f8_350b,
        0x0548,
        0x48b1,
        [0xa6, 0xee, 0x88, 0xbd, 0x00, 0xb4, 0xa5, 0xe7],
    );
    const I_ACC_PROP_SERVICES: Guid = Guid(
        0x6e26_e776,
        0x04f0,
        0x495d,
        [0x80, 0xe4, 0x33, 0x30, 0x35, 0x2e, 0x31, 0x69],
    );
    const PROPID_ACC_NAME: Guid = Guid(
        0x608d_3df8,
        0x8128,
        0x4aa7,
        [0xa4, 0x28, 0xf5, 0x5e, 0x49, 0x26, 0x72, 0x91],
    );
    /// `IAccPropServices`, its methods not called here as bare slots.
    #[repr(C)]
    struct Vtbl {
        query_interface: usize,
        add_ref: usize,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        of_windows: [usize; 10],
        set_hmenu_prop_str:
            unsafe extern "system" fn(*mut c_void, *mut c_void, u32, Guid, *const u16) -> i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetMenu(window: *mut c_void) -> *mut c_void;
        fn GetSubMenu(menu: *mut c_void, position: i32) -> *mut c_void;
    }
    // SAFETY: a live window of this thread, whose menus are read; a null menu has no submenu.
    let menu = unsafe {
        path.into_iter()
            .fold(GetMenu(frame), |menu, at| GetSubMenu(menu, at))
    };
    if menu.is_null() {
        return;
    }
    // SAFETY: COM is started on this thread by wxWidgets; the object is released below.
    let object = match unsafe { com::create(&ACC_PROP_SERVICES, &I_ACC_PROP_SERVICES) } {
        Ok(object) => object,
        Err(made) => {
            crate::app_log::write(
                namplivi_core::log::LogKind::Error,
                &format!("menu items not named: {made:#x}"),
            );
            return;
        }
    };
    // SAFETY: a live COM object, whose table begins as `Vtbl` says; each name ends with a nul.
    unsafe {
        let table = *object.cast::<*const Vtbl>();
        for (child, name) in (1..).zip(names) {
            let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
            let set =
                ((*table).set_hmenu_prop_str)(object, menu, child, PROPID_ACC_NAME, name.as_ptr());
            if set < 0 {
                crate::app_log::write(
                    namplivi_core::log::LogKind::Error,
                    &format!("menu item {child} not named: {set:#x}"),
                );
            }
        }
        ((*table).release)(object);
    }
}

/// macOS shows and reads the name alone.
#[cfg(not(windows))]
pub fn name_menu_items(_frame: *mut std::ffi::c_void, _path: [i32; 2], _names: &[String]) {}

/// What the screen readers read of a button beside its name and role: whether its command can act
/// now. An unavailable button keeps the focus and its presses, as its shortcut keeps acting: the
/// command then says why it refuses.
#[derive(Clone)]
pub struct ButtonReading {
    button: wxdragon::prelude::Button,
    available: std::rc::Rc<std::cell::Cell<bool>>,
}

impl ButtonReading {
    /// Reads `button` as available. On Windows its accessible object is Namplivi's from now on:
    /// its state comes from here, the rest from Windows. NVDA says "unavailable"; JAWS does not.
    pub fn new(button: &wxdragon::prelude::Button) -> ButtonReading {
        let reading = ButtonReading {
            button: *button,
            available: std::rc::Rc::new(std::cell::Cell::new(true)),
        };
        #[cfg(windows)]
        {
            use wxdragon::prelude::WxWidget;
            let accessible = wxdragon::accessible::Accessible::new(button, reading.clone());
            button.set_accessible(accessible);
        }
        reading
    }

    pub fn set_available(&self, available: bool) {
        self.available.set(available);
        #[cfg(target_os = "macos")]
        mac::set_accessibility_enabled(
            wxdragon::prelude::WxWidget::get_handle(&self.button),
            available,
        );
    }
}

#[cfg(windows)]
impl wxdragon::accessible::AccessibleImpl for ButtonReading {
    /// Windows' own state while the command can act; otherwise the state a button with the focus
    /// or without it has, unavailable.
    fn get_state(
        &self,
        child: i32,
    ) -> (
        wxdragon::accessible::AccStatus,
        wxdragon::accessible::AccState,
    ) {
        use wxdragon::accessible::{AccState, AccStatus};
        use wxdragon::prelude::WxWidget;
        if child != 0 || self.available.get() {
            return (AccStatus::NotImplemented, AccState::empty());
        }
        let mut state = AccState::FOCUSABLE | AccState::UNAVAILABLE;
        if self.button.has_focus() {
            state |= AccState::FOCUSED;
        }
        (AccStatus::Ok, state)
    }
}

/// Keeps Tab off the scroll bars of `window`: only a Mac's are controls.
pub fn keep_tab_off_the_scroll_bars(window: &wxdragon::prelude::ScrolledWindow) {
    #[cfg(target_os = "macos")]
    mac::keep_tab_off_the_scroll_bars(wxdragon::prelude::WxWidget::get_handle(window));
    #[cfg(not(target_os = "macos"))]
    let _ = window;
}

/// Marks the control `window` as a tab stop in its native style. wxWidgets sets that style as it
/// creates a control, from whether Tab reaches it then: a read-only field that Tab is allowed to
/// reach afterwards keeps a style that says the opposite.
#[cfg(windows)]
fn mark_tab_stop(window: *mut std::ffi::c_void) {
    const GWL_STYLE: i32 = -16;
    const WS_TABSTOP: i32 = 0x0001_0000;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetWindowLongW(window: *mut std::ffi::c_void, index: i32) -> i32;
        fn SetWindowLongW(window: *mut std::ffi::c_void, index: i32, value: i32) -> i32;
    }
    // SAFETY: a live window of this thread; only its style bit is changed.
    unsafe {
        let style = GetWindowLongW(window, GWL_STYLE);
        SetWindowLongW(window, GWL_STYLE, style | WS_TABSTOP);
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn mark_tab_stop(_window: *mut std::ffi::c_void) {}

/// Windows empties a text field's undo as a program writes in it.
#[cfg(not(target_os = "macos"))]
pub fn forget_typing(_field: *mut std::ffi::c_void) {}

/// The Windows readers say a value written in the field they are on after one of its own keys.
#[cfg(not(target_os = "macos"))]
pub fn say_value_left_unsaid(_field: *mut std::ffi::c_void) {}

/// Keeps the drop-down list of the native combo box `window` from choosing the item under a
/// pointer that did not move. Windows sends a list that opens under a still pointer a mouse move,
/// and the list selects the item there: measured under NVDA, Alt+Down on a list of 126 buffer sizes
/// said 1088, the item under the pointer resting at the screen's centre, in place of the 960
/// chosen, and Enter would have taken it. A move of the pointer itself still selects as before.
#[cfg(windows)]
pub fn keep_drop_down_from_a_still_pointer(window: *mut std::ffi::c_void) {
    use std::ffi::c_void;
    #[repr(C)]
    #[derive(Clone, Copy, Default, PartialEq)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    struct ComboBoxInfo {
        size: u32,
        item: [i32; 4],
        button: [i32; 4],
        button_state: u32,
        combo: *mut c_void,
        edit: *mut c_void,
        list: *mut c_void,
    }
    type Subclass =
        unsafe extern "system" fn(*mut c_void, u32, usize, isize, usize, usize) -> isize;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(point: *mut Point) -> i32;
    }
    #[link(name = "comctl32")]
    unsafe extern "system" {
        fn SetWindowSubclass(window: *mut c_void, proc: Subclass, id: usize, data: usize) -> i32;
        fn RemoveWindowSubclass(window: *mut c_void, proc: Subclass, id: usize) -> i32;
        fn DefSubclassProc(window: *mut c_void, message: u32, w: usize, l: isize) -> isize;
    }
    const CB_GETCOMBOBOXINFO: u32 = 0x0164;
    const WM_WINDOWPOSCHANGED: u32 = 0x0047;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_NCDESTROY: u32 = 0x0082;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    /// WINDOWPOS's flags, after its window, its insertion point and four coordinates.
    const FLAGS_AT: usize = 2 * size_of::<usize>() + 4 * size_of::<i32>();
    fn pointer() -> Point {
        let mut at = Point::default();
        // SAFETY: a POINT written by the call.
        unsafe { GetCursorPos(&mut at) };
        at
    }
    /// The pointer where it was as the list opened, until it moves.
    unsafe extern "system" fn list(
        window: *mut c_void,
        message: u32,
        w: usize,
        l: isize,
        id: usize,
        data: usize,
    ) -> isize {
        // SAFETY: `data` is the box given to SetWindowSubclass, freed only below.
        let still = unsafe { &*(data as *const std::cell::Cell<Option<Point>>) };
        match message {
            WM_WINDOWPOSCHANGED => {
                // SAFETY: WM_WINDOWPOSCHANGED's lparam is a WINDOWPOS.
                let flags = unsafe { *((l as usize + FLAGS_AT) as *const u32) };
                if flags & SWP_SHOWWINDOW != 0 {
                    still.set(Some(pointer()));
                }
            }
            WM_MOUSEMOVE if still.get().is_some() => {
                if still.get() == Some(pointer()) {
                    return 0;
                }
                still.set(None);
            }
            WM_NCDESTROY => {
                // SAFETY: the subclass is removed before its box is freed, once.
                unsafe {
                    RemoveWindowSubclass(window, list, id);
                    drop(Box::from_raw(data as *mut std::cell::Cell<Option<Point>>));
                }
            }
            _ => {}
        }
        // SAFETY: the window's own procedure, for what this one leaves.
        unsafe { DefSubclassProc(window, message, w, l) }
    }
    let mut info = ComboBoxInfo {
        size: size_of::<ComboBoxInfo>() as u32,
        item: [0; 4],
        button: [0; 4],
        button_state: 0,
        combo: std::ptr::null_mut(),
        edit: std::ptr::null_mut(),
        list: std::ptr::null_mut(),
    };
    // SAFETY: `window` is a live combo box of this thread; COMBOBOXINFO outlives the call.
    let found =
        unsafe { win::SendMessageW(window, CB_GETCOMBOBOXINFO, 0, &mut info as *mut _ as isize) };
    if found == 0 || info.list.is_null() {
        return;
    }
    let still = Box::into_raw(Box::new(std::cell::Cell::new(None::<Point>)));
    // SAFETY: the list lives on this thread; its box is freed as it is destroyed.
    if unsafe { SetWindowSubclass(info.list, list, 1, still as usize) } == 0 {
        // SAFETY: never given to the window.
        drop(unsafe { Box::from_raw(still) });
    }
}

#[cfg(not(windows))]
pub fn keep_drop_down_from_a_still_pointer(_window: *mut std::ffi::c_void) {}

/// A dynamic library loaded for the life of the process: the engine's DLL. It is never unloaded,
/// so the addresses of its functions stay valid.
pub struct Library {
    module: *mut std::ffi::c_void,
}

// SAFETY: a module handle is a process-wide value; looking up its symbols is thread-safe.
unsafe impl Send for Library {}
// SAFETY: as above.
unsafe impl Sync for Library {}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut std::ffi::c_void;
    fn GetProcAddress(module: *mut std::ffi::c_void, name: *const u8) -> *const std::ffi::c_void;
    fn GetLastError() -> u32;
}

impl Library {
    #[cfg(windows)]
    pub fn open(path: &std::path::Path) -> Result<Library, String> {
        use std::os::windows::ffi::OsStrExt;
        let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: a NUL-terminated wide path.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            // SAFETY: no argument.
            let error = unsafe { GetLastError() };
            return Err(format!("{}: Windows error {error}", path.display()));
        }
        Ok(Library { module })
    }

    /// macOS: the dylib, through dlopen, its symbols kept to itself (`RTLD_LOCAL`).
    #[cfg(not(windows))]
    pub fn open(path: &std::path::Path) -> Result<Library, String> {
        use std::os::unix::ffi::OsStrExt;
        let name = std::ffi::CString::new(path.as_os_str().as_bytes())
            .map_err(|_| format!("{}: a path holding a NUL", path.display()))?;
        // SAFETY: a NUL-terminated path.
        let module = unsafe { dl::dlopen(name.as_ptr(), dl::RTLD_NOW | dl::RTLD_LOCAL) };
        if module.is_null() {
            return Err(format!("{}: {}", path.display(), dl::last_error()));
        }
        Ok(Library { module })
    }

    /// The address of the exported function `name`.
    #[cfg(windows)]
    pub fn symbol(&self, name: &str) -> Result<*const std::ffi::c_void, String> {
        let name_z: Vec<u8> = name.bytes().chain([0]).collect();
        // SAFETY: a module this process loaded and a NUL-terminated name.
        let address = unsafe { GetProcAddress(self.module, name_z.as_ptr()) };
        if address.is_null() {
            return Err(format!("{name}: missing from the engine"));
        }
        Ok(address)
    }

    #[cfg(not(windows))]
    pub fn symbol(&self, name: &str) -> Result<*const std::ffi::c_void, String> {
        let name_z =
            std::ffi::CString::new(name).map_err(|_| format!("{name}: a name holding a NUL"))?;
        // SAFETY: a module this process loaded and a NUL-terminated name.
        let address = unsafe { dl::dlsym(self.module, name_z.as_ptr()) };
        if address.is_null() {
            return Err(format!("{name}: missing from the engine"));
        }
        Ok(address.cast_const())
    }
}

#[cfg(not(windows))]
mod dl {
    use std::ffi::{c_char, c_int, c_void};
    pub const RTLD_NOW: c_int = 0x2;
    pub const RTLD_LOCAL: c_int = 0x4;
    unsafe extern "C" {
        pub fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
        pub fn dlsym(module: *mut c_void, name: *const c_char) -> *mut c_void;
        fn dlerror() -> *const c_char;
    }
    /// What the loader said of the last failure.
    pub fn last_error() -> String {
        // SAFETY: dlerror returns a NUL-terminated string, or null.
        let text = unsafe { dlerror() };
        if text.is_null() {
            return "the loader gave no reason".into();
        }
        // SAFETY: as above, not null.
        unsafe { std::ffi::CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn system_languages() -> Vec<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|s| !s.is_empty()))
        .map(|name| name.split('.').next().unwrap_or_default().to_string())
        .into_iter()
        .collect()
}

/// Hands every line the C runtime writes on its standard error to `sink`, on a thread of its own:
/// NAM Core writes its loader's warnings on `std::cerr`, which a GUI executable sends nowhere.
/// The engine's DLL shares the process's C runtime (`/MD`), so redirecting descriptor 2 reaches
/// it. Rust's own `eprintln!` is not concerned. Once per process; later calls do nothing.
#[cfg(windows)]
pub fn capture_crt_stderr(sink: impl Fn(String) + Send + 'static) -> Result<(), String> {
    use std::io::{BufRead, BufReader};
    use std::os::windows::io::{FromRawHandle, RawHandle};
    use std::sync::Once;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreatePipe(
            read: *mut RawHandle,
            write: *mut RawHandle,
            attributes: *const std::ffi::c_void,
            size: u32,
        ) -> i32;
    }
    // The C runtime the engine shares, through the default libraries Rust links.
    unsafe extern "C" {
        fn _open_osfhandle(handle: isize, flags: i32) -> i32;
        fn _dup2(from: i32, to: i32) -> i32;
    }
    const O_BINARY: i32 = 0x8000;
    static ONCE: Once = Once::new();
    let mut result = Ok(());
    ONCE.call_once(|| {
        let mut read = std::ptr::null_mut();
        let mut write = std::ptr::null_mut();
        // SAFETY: two out-pointers, default attributes and buffer size.
        if unsafe { CreatePipe(&mut read, &mut write, std::ptr::null(), 0) } == 0 {
            result = Err(format!("CreatePipe: error {}", unsafe { GetLastError() }));
            return;
        }
        // SAFETY: the pipe's write end, owned from here by the descriptor that wraps it.
        let descriptor = unsafe { _open_osfhandle(write as isize, O_BINARY) };
        // SAFETY: plain descriptors; 2 is standard error, replaced by a duplicate of the pipe.
        if descriptor < 0 || unsafe { _dup2(descriptor, 2) } != 0 {
            result = Err("the C runtime refused to redirect its standard error".into());
            return;
        }
        // SAFETY: the pipe's read end, owned by this file alone.
        let reader = unsafe { std::fs::File::from_raw_handle(read) };
        let spawned = std::thread::Builder::new()
            .name("stderr".into())
            .spawn(move || {
                for line in BufReader::new(reader).lines() {
                    let Ok(line) = line else { break };
                    let line = line.trim_end();
                    if !line.is_empty() {
                        sink(line.to_string());
                    }
                }
            });
        if let Err(error) = spawned {
            result = Err(error.to_string());
        }
    });
    result
}

#[cfg(not(windows))]
pub fn capture_crt_stderr(sink: impl Fn(String) + Send + 'static) -> Result<(), String> {
    // macOS: standard error, descriptor 2, replaced by a pipe's write end, as on Windows; the
    // engine's C++ writes there through the same libc.
    use std::io::{BufRead, BufReader};
    use std::os::fd::FromRawFd;
    use std::sync::Once;
    unsafe extern "C" {
        fn pipe(fds: *mut i32) -> i32;
        fn dup2(from: i32, to: i32) -> i32;
        fn close(fd: i32) -> i32;
    }
    static ONCE: Once = Once::new();
    let mut result = Ok(());
    ONCE.call_once(|| {
        let mut fds = [0i32; 2];
        // SAFETY: an array of two descriptors.
        if unsafe { pipe(fds.as_mut_ptr()) } != 0 {
            result = Err(format!("pipe: {}", std::io::Error::last_os_error()));
            return;
        }
        // SAFETY: plain descriptors; 2 is standard error, replaced by a duplicate of the write end.
        if unsafe { dup2(fds[1], 2) } < 0 {
            result = Err(format!("dup2: {}", std::io::Error::last_os_error()));
            return;
        }
        // SAFETY: the write end's own descriptor, no longer needed once 2 duplicates it.
        unsafe { close(fds[1]) };
        // SAFETY: the read end, owned by this file alone.
        let reader = unsafe { std::fs::File::from_raw_fd(fds[0]) };
        let spawned = std::thread::Builder::new()
            .name("stderr".into())
            .spawn(move || {
                for line in BufReader::new(reader).lines() {
                    let Ok(line) = line else { break };
                    let line = line.trim_end();
                    if !line.is_empty() {
                        sink(line.to_string());
                    }
                }
            });
        if let Err(error) = spawned {
            result = Err(error.to_string());
        }
    });
    result
}

/// Gives each item of the native tree `window` a check box, the one the screen reader reads as
/// checked or not checked. Called once, before the first item is inserted.
#[cfg(windows)]
pub fn enable_tree_check_boxes(window: *mut std::ffi::c_void) {
    const GWL_STYLE: i32 = -16;
    const TVS_CHECKBOXES: isize = 0x100;
    // SAFETY: `window` is the live tree control of this thread.
    unsafe {
        let style = win::GetWindowLongPtrW(window, GWL_STYLE);
        win::SetWindowLongPtrW(window, GWL_STYLE, style | TVS_CHECKBOXES);
    }
}

/// Ticks the check box of every item of the native tree `window`, parents before their children
/// as `Chain::nodes` lists them, from `checked`. Only the boxes that change are touched, so the
/// screen reader hears only those. Gives how many items it found.
#[cfg(windows)]
pub fn set_tree_checks(window: *mut std::ffi::c_void, checked: &[bool]) -> usize {
    const TVM_GETNEXTITEM: u32 = 0x110A;
    const TVM_GETITEMSTATE: u32 = 0x1127;
    const TVM_SETITEMW: u32 = 0x113F;
    const TVGN_ROOT: usize = 0x0;
    const TVGN_NEXT: usize = 0x1;
    const TVGN_PARENT: usize = 0x3;
    const TVGN_CHILD: usize = 0x4;
    const TVIF_STATE: u32 = 0x8;
    const TVIF_HANDLE: u32 = 0x10;
    const TVIS_STATEIMAGEMASK: u32 = 0xF000;
    let send = |message: u32, wparam: usize, lparam: isize| -> isize {
        // SAFETY: `window` is the live tree control of this thread; the messages used here take
        // an item handle or a pointer to a TVITEMW that outlives the call.
        unsafe { win::SendMessageW(window, message, wparam, lparam) }
    };
    // Preorder: the first child, otherwise the next sibling of the item, or of its nearest
    // ancestor that has one.
    let next = |item: isize| -> isize {
        let child = send(TVM_GETNEXTITEM, TVGN_CHILD, item);
        if child != 0 {
            return child;
        }
        let mut at = item;
        while at != 0 {
            let sibling = send(TVM_GETNEXTITEM, TVGN_NEXT, at);
            if sibling != 0 {
                return sibling;
            }
            at = send(TVM_GETNEXTITEM, TVGN_PARENT, at);
        }
        0
    };
    let mut item = send(TVM_GETNEXTITEM, TVGN_ROOT, 0);
    let mut found = 0;
    while item != 0 {
        if let Some(&on) = checked.get(found) {
            // State images are one-based: 1 is the empty box, 2 the ticked one.
            let state = if on { 2u32 << 12 } else { 1u32 << 12 };
            let current = send(
                TVM_GETITEMSTATE,
                item as usize,
                TVIS_STATEIMAGEMASK as isize,
            );
            if current as u32 & TVIS_STATEIMAGEMASK != state {
                let mut data = win::TvItemW {
                    mask: TVIF_STATE | TVIF_HANDLE,
                    item,
                    state,
                    state_mask: TVIS_STATEIMAGEMASK,
                    text: std::ptr::null_mut(),
                    text_max: 0,
                    image: 0,
                    selected_image: 0,
                    children: 0,
                    param: 0,
                };
                send(TVM_SETITEMW, 0, &mut data as *mut win::TvItemW as isize);
            }
        }
        found += 1;
        item = next(item);
    }
    found
}

/// Names the keys recognised by their place after the layout in use, from now on.
#[cfg(windows)]
pub fn use_keyboard_layout() {
    namplivi_core::chord::use_layout(Box::new(layout::WindowsLayout));
}

#[cfg(target_os = "macos")]
pub use mac::use_keyboard_layout;

#[cfg(not(any(windows, target_os = "macos")))]
pub fn use_keyboard_layout() {}

/// Whether `chord` is held as the message being handled was sent: the interface thread's own
/// keyboard state, which follows the messages it reads, not the physical keyboard right now.
/// A command chosen in a menu arrives with its chord up.
#[cfg(windows)]
pub fn chord_held(chord: namplivi_core::chord::Chord) -> bool {
    use namplivi_core::chord::Key;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetKeyState(key: i32) -> i16;
        fn MapVirtualKeyW(code: u32, map: u32) -> u32;
    }
    /// From a scan code to the key the layout puts there.
    const MAPVK_VSC_TO_VK: u32 = 1;
    // SAFETY: a plain query of this thread's keyboard state.
    let down = |key: i32| unsafe { GetKeyState(key) } < 0;
    let key = match chord.key {
        // SAFETY: a plain value conversion.
        Key::Placed(placed) => {
            (unsafe { MapVirtualKeyW(placed.windows_scan_code(), MAPVK_VSC_TO_VK) }) as i32
        }
        Key::Char(c) => c as i32,
        Key::F(n) => 0x6F + i32::from(n),
        Key::Space => 0x20,
        Key::Enter => 0x0D,
        Key::Delete => 0x2E,
        Key::Up => 0x26,
        Key::Down => 0x28,
        Key::Left => 0x25,
        Key::Right => 0x27,
        Key::Home => 0x24,
        _ => return false,
    };
    // Shift, Ctrl, Alt.
    down(0x10) == chord.shift && down(0x11) == chord.ctrl && down(0x12) == chord.alt && {
        // With a modifier, the modifiers tell a chord from a menu choice; without one, the key
        // itself must be down.
        chord.ctrl || chord.alt || chord.shift || down(key)
    }
}

#[cfg(target_os = "macos")]
pub use mac::chord_held;

#[cfg(not(any(windows, target_os = "macos")))]
pub fn chord_held(_chord: namplivi_core::chord::Chord) -> bool {
    false
}

/// Whether the Mac's Control key is down in a key event whose system flags are `raw_flags`: on a
/// Mac, wxWidgets gives NSEvent's modifier flags there, Control being bit 18. Elsewhere there is
/// no such key apart from Ctrl.
pub fn mac_control_down(raw_flags: Option<u32>) -> bool {
    cfg!(target_os = "macos") && raw_flags.is_some_and(|flags| flags & (1 << 18) != 0)
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn enable_tree_check_boxes(_window: *mut std::ffi::c_void) {}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn set_tree_checks(_window: *mut std::ffi::c_void, checked: &[bool]) -> usize {
    checked.len()
}

/// The list view messages and state of its check boxes. State images are one-based: 1 is the
/// empty box, 2 the ticked one.
#[cfg(windows)]
mod list_view {
    pub const SET_EXTENDED_STYLE: u32 = 0x1036;
    pub const SET_ITEM_STATE: u32 = 0x102B;
    pub const GET_ITEM_STATE: u32 = 0x102C;
    pub const EX_CHECKBOXES: usize = 0x4;
    pub const STATE_IMAGE_MASK: u32 = 0xF000;

    /// LVITEMW: LVM_SETITEMSTATE reads only its state and its mask.
    #[repr(C)]
    pub struct Item {
        pub mask: u32,
        pub item: i32,
        pub sub_item: i32,
        pub state: u32,
        pub state_mask: u32,
        pub text: *mut u16,
        pub text_max: i32,
        pub image: i32,
        pub param: isize,
        pub indent: i32,
        pub group_id: i32,
        pub columns: u32,
        pub column_list: *mut u32,
        pub column_formats: *mut i32,
        pub group: i32,
    }
}

/// Gives each item of the native list view `window` a check box, which JAWS and NVDA read with
/// the item, checked or not checked, as the focus reaches it.
#[cfg(windows)]
pub fn enable_list_check_boxes(window: *mut std::ffi::c_void) {
    // SAFETY: `window` is the live list view of this thread.
    unsafe {
        win::SendMessageW(
            window,
            list_view::SET_EXTENDED_STYLE,
            list_view::EX_CHECKBOXES,
            list_view::EX_CHECKBOXES as isize,
        )
    };
}

/// Ticks or clears the check box of item `item` of the native list view `window`.
#[cfg(windows)]
pub fn set_list_check(window: *mut std::ffi::c_void, item: usize, checked: bool) {
    let mut data = list_view::Item {
        mask: 0,
        item: 0,
        sub_item: 0,
        state: if checked { 2 << 12 } else { 1 << 12 },
        state_mask: list_view::STATE_IMAGE_MASK,
        text: std::ptr::null_mut(),
        text_max: 0,
        image: 0,
        param: 0,
        indent: 0,
        group_id: 0,
        columns: 0,
        column_list: std::ptr::null_mut(),
        column_formats: std::ptr::null_mut(),
        group: 0,
    };
    // SAFETY: `window` is the live list view of this thread; LVITEMW outlives the call.
    unsafe {
        win::SendMessageW(
            window,
            list_view::SET_ITEM_STATE,
            item,
            &mut data as *mut list_view::Item as isize,
        )
    };
}

/// Whether the check box of item `item` of the native list view `window` is ticked.
#[cfg(windows)]
pub fn list_check(window: *mut std::ffi::c_void, item: usize) -> bool {
    // SAFETY: `window` is the live list view of this thread.
    let state = unsafe {
        win::SendMessageW(
            window,
            list_view::GET_ITEM_STATE,
            item,
            list_view::STATE_IMAGE_MASK as isize,
        )
    };
    (state as u32 & list_view::STATE_IMAGE_MASK) >> 12 == 2
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;

    #[repr(C)]
    pub struct TvItemW {
        pub mask: u32,
        pub item: isize,
        pub state: u32,
        pub state_mask: u32,
        pub text: *mut u16,
        pub text_max: i32,
        pub image: i32,
        pub selected_image: i32,
        pub children: i32,
        pub param: isize,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn GetWindowLongPtrW(window: *mut c_void, index: i32) -> isize;
        pub fn SetWindowLongPtrW(window: *mut c_void, index: i32, value: isize) -> isize;
        pub fn SendMessageW(
            window: *mut c_void,
            message: u32,
            wparam: usize,
            lparam: isize,
        ) -> isize;
    }
}

/// A secret of the user's, in the system's credential store: on Windows, the Credential Manager,
/// as a generic credential of the local machine, named `name`. It outlives the process and is
/// readable only by this user. `Ok(None)` when there is none.
#[cfg(windows)]
pub fn read_secret(name: &str) -> Result<Option<String>, String> {
    let target = wide_z(name);
    let mut found: *mut credentials::CredentialW = std::ptr::null_mut();
    // SAFETY: a NUL-terminated name and an out-pointer, freed below by CredFree.
    if unsafe { credentials::CredReadW(target.as_ptr(), credentials::GENERIC, 0, &mut found) } == 0
    {
        // SAFETY: no argument.
        let error = unsafe { GetLastError() };
        return if error == credentials::ERROR_NOT_FOUND {
            Ok(None)
        } else {
            Err(format!("CredReadW: Windows error {error}"))
        };
    }
    // SAFETY: CredReadW succeeded: `found` is a credential whose blob holds `blob_size` bytes.
    let secret = unsafe {
        let credential = &*found;
        let blob = if credential.blob.is_null() {
            &[][..]
        } else {
            std::slice::from_raw_parts(credential.blob, credential.blob_size as usize)
        };
        let secret = String::from_utf8(blob.to_vec());
        credentials::CredFree(found.cast());
        secret
    };
    secret
        .map(Some)
        .map_err(|_| format!("{name}: a credential that is not UTF-8"))
}

/// Writes `secret`, in UTF-8, under `name`, replacing what was there.
#[cfg(windows)]
pub fn write_secret(name: &str, secret: &str) -> Result<(), String> {
    let mut target = wide_z(name);
    let mut blob = secret.as_bytes().to_vec();
    let credential = credentials::CredentialW {
        flags: 0,
        kind: credentials::GENERIC,
        target_name: target.as_mut_ptr(),
        comment: std::ptr::null_mut(),
        last_written: [0; 2],
        blob_size: u32::try_from(blob.len()).map_err(|_| "secret too long".to_string())?,
        blob: blob.as_mut_ptr(),
        persist: credentials::PERSIST_LOCAL_MACHINE,
        attribute_count: 0,
        attributes: std::ptr::null_mut(),
        target_alias: std::ptr::null_mut(),
        user_name: std::ptr::null_mut(),
    };
    // SAFETY: every pointer of the credential outlives the call.
    if unsafe { credentials::CredWriteW(&credential, 0) } == 0 {
        // SAFETY: no argument.
        return Err(format!("CredWriteW: Windows error {}", unsafe {
            GetLastError()
        }));
    }
    Ok(())
}

/// Deletes the secret `name`: whether there was one.
#[cfg(windows)]
pub fn delete_secret(name: &str) -> Result<bool, String> {
    let target = wide_z(name);
    // SAFETY: a NUL-terminated name.
    if unsafe { credentials::CredDeleteW(target.as_ptr(), credentials::GENERIC, 0) } == 0 {
        // SAFETY: no argument.
        let error = unsafe { GetLastError() };
        return if error == credentials::ERROR_NOT_FOUND {
            Ok(false)
        } else {
            Err(format!("CredDeleteW: Windows error {error}"))
        };
    }
    Ok(true)
}

#[cfg(windows)]
fn wide_z(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[cfg(windows)]
mod credentials {
    use std::ffi::c_void;

    pub const GENERIC: u32 = 1;
    pub const PERSIST_LOCAL_MACHINE: u32 = 2;
    pub const ERROR_NOT_FOUND: u32 = 1168;

    /// `CREDENTIALW`.
    #[repr(C)]
    pub struct CredentialW {
        pub flags: u32,
        pub kind: u32,
        pub target_name: *mut u16,
        pub comment: *mut u16,
        /// A `FILETIME`.
        pub last_written: [u32; 2],
        pub blob_size: u32,
        pub blob: *mut u8,
        pub persist: u32,
        pub attribute_count: u32,
        pub attributes: *mut c_void,
        pub target_alias: *mut u16,
        pub user_name: *mut u16,
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        pub fn CredReadW(
            target: *const u16,
            kind: u32,
            flags: u32,
            credential: *mut *mut CredentialW,
        ) -> i32;
        pub fn CredWriteW(credential: *const CredentialW, flags: u32) -> i32;
        pub fn CredDeleteW(target: *const u16, kind: u32, flags: u32) -> i32;
        pub fn CredFree(buffer: *mut c_void);
    }
}

/// macOS: a generic password of the user's login keychain, of the service `name` and the account
/// "Namplivi", readable by this application without asking.
#[cfg(target_os = "macos")]
pub fn read_secret(name: &str) -> Result<Option<String>, String> {
    let mut length: u32 = 0;
    let mut data: *mut std::ffi::c_void = std::ptr::null_mut();
    // SAFETY: lengths and pointers of the service and account; `data` freed below.
    let status = unsafe {
        keychain::SecKeychainFindGenericPassword(
            std::ptr::null(),
            keychain::len(name)?,
            name.as_ptr(),
            keychain::len(keychain::ACCOUNT)?,
            keychain::ACCOUNT.as_ptr(),
            &mut length,
            &mut data,
            std::ptr::null_mut(),
        )
    };
    if status == keychain::ITEM_NOT_FOUND {
        return Ok(None);
    }
    if status != 0 {
        return Err(format!("SecKeychainFindGenericPassword: error {status}"));
    }
    // SAFETY: the keychain gave `length` bytes at `data`, freed once copied.
    let secret = unsafe {
        let bytes = std::slice::from_raw_parts(data.cast::<u8>(), length as usize).to_vec();
        keychain::SecKeychainItemFreeContent(std::ptr::null_mut(), data);
        String::from_utf8(bytes)
    };
    secret
        .map(Some)
        .map_err(|_| format!("{name}: a keychain item that is not UTF-8"))
}

/// Writes `secret`, in UTF-8, under `name`, replacing what was there.
#[cfg(target_os = "macos")]
pub fn write_secret(name: &str, secret: &str) -> Result<(), String> {
    delete_secret(name)?;
    // SAFETY: lengths and pointers of the service, account and secret.
    let status = unsafe {
        keychain::SecKeychainAddGenericPassword(
            std::ptr::null_mut(),
            keychain::len(name)?,
            name.as_ptr(),
            keychain::len(keychain::ACCOUNT)?,
            keychain::ACCOUNT.as_ptr(),
            keychain::len(secret)?,
            secret.as_ptr().cast(),
            std::ptr::null_mut(),
        )
    };
    if status != 0 {
        return Err(format!("SecKeychainAddGenericPassword: error {status}"));
    }
    Ok(())
}

/// Deletes the secret `name`: whether there was one.
#[cfg(target_os = "macos")]
pub fn delete_secret(name: &str) -> Result<bool, String> {
    let mut item: *mut std::ffi::c_void = std::ptr::null_mut();
    // SAFETY: lengths and pointers of the service and account; `item` released below.
    let status = unsafe {
        keychain::SecKeychainFindGenericPassword(
            std::ptr::null(),
            keychain::len(name)?,
            name.as_ptr(),
            keychain::len(keychain::ACCOUNT)?,
            keychain::ACCOUNT.as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut item,
        )
    };
    if status == keychain::ITEM_NOT_FOUND {
        return Ok(false);
    }
    if status != 0 {
        return Err(format!("SecKeychainFindGenericPassword: error {status}"));
    }
    // SAFETY: the item the keychain found, released once deleted.
    let deleted = unsafe {
        let deleted = keychain::SecKeychainItemDelete(item);
        keychain::CFRelease(item);
        deleted
    };
    if deleted != 0 {
        return Err(format!("SecKeychainItemDelete: error {deleted}"));
    }
    Ok(true)
}

/// The keychain's generic passwords. Deprecated by Apple in favour of SecItem's dictionaries, and
/// still the simplest call to make without a CoreFoundation binding: it works on every macOS.
#[cfg(target_os = "macos")]
mod keychain {
    use std::ffi::c_void;
    pub const ACCOUNT: &str = "Namplivi";
    /// `errSecItemNotFound`.
    pub const ITEM_NOT_FOUND: i32 = -25300;
    pub fn len(text: &str) -> Result<u32, String> {
        u32::try_from(text.len()).map_err(|_| "too long for the keychain".to_string())
    }
    #[link(name = "Security", kind = "framework")]
    unsafe extern "C" {
        pub fn SecKeychainFindGenericPassword(
            keychains: *const c_void,
            service_length: u32,
            service: *const u8,
            account_length: u32,
            account: *const u8,
            password_length: *mut u32,
            password: *mut *mut c_void,
            item: *mut *mut c_void,
        ) -> i32;
        pub fn SecKeychainAddGenericPassword(
            keychain: *mut c_void,
            service_length: u32,
            service: *const u8,
            account_length: u32,
            account: *const u8,
            password_length: u32,
            password: *const c_void,
            item: *mut *mut c_void,
        ) -> i32;
        pub fn SecKeychainItemFreeContent(attributes: *mut c_void, data: *mut c_void) -> i32;
        pub fn SecKeychainItemDelete(item: *mut c_void) -> i32;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        pub fn CFRelease(object: *const c_void);
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn read_secret(_name: &str) -> Result<Option<String>, String> {
    Err("no credential store on this platform yet".into())
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn write_secret(_name: &str, _secret: &str) -> Result<(), String> {
    Err("no credential store on this platform yet".into())
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn delete_secret(_name: &str) -> Result<bool, String> {
    Err("no credential store on this platform yet".into())
}

static FAKE_BROWSER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// From now on, `open_in_browser` and the file manager's functions write what they would open to the log
/// instead of opening it (`--fake-browser`).
pub fn use_fake_browser() {
    FAKE_BROWSER.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Opens `url` in the user's default browser: whether the system accepted it.
pub fn open_in_browser(url: &str) -> bool {
    if FAKE_BROWSER.load(std::sync::atomic::Ordering::SeqCst) {
        crate::app_log::write(
            namplivi_core::log::LogKind::Event,
            &format!("browser {url}"),
        );
        return true;
    }
    open_in_system_browser(url)
}

static FAKE_BIN: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// From now on, `move_to_bin` moves what it is given into `folder` (`--fake-bin`).
pub fn use_fake_bin(folder: std::path::PathBuf) {
    let _ = FAKE_BIN.set(folder);
}

/// Moves `folder` to the system's bin, the Recycle Bin or the Trash, from which the user can put it
/// back, or says why it stays: never erased for good, even where there is no bin. `owner` is the
/// window that asks.
pub fn move_to_bin(folder: &std::path::Path, owner: *mut std::ffi::c_void) -> Result<(), String> {
    if let Some(bin) = FAKE_BIN.get() {
        let name = folder.file_name().unwrap_or_default();
        return std::fs::rename(folder, bin.join(name)).map_err(|e| e.to_string());
    }
    move_to_system_bin(folder, owner)
}

#[cfg(target_os = "macos")]
fn move_to_system_bin(
    folder: &std::path::Path,
    _owner: *mut std::ffi::c_void,
) -> Result<(), String> {
    mac::move_to_trash(folder)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn move_to_system_bin(
    _folder: &std::path::Path,
    _owner: *mut std::ffi::c_void,
) -> Result<(), String> {
    Err("no bin on this platform yet".into())
}

#[cfg(windows)]
fn move_to_system_bin(
    folder: &std::path::Path,
    owner: *mut std::ffi::c_void,
) -> Result<(), String> {
    recycle_bin::take(folder, owner)
}

/// The row of `list` under the pointer, if there is one.
pub fn list_row_under_pointer(list: &wxdragon::prelude::ListBox) -> Option<u32> {
    use wxdragon::prelude::WxWidget;
    #[cfg(target_os = "macos")]
    return mac::list_row_under_pointer(list.get_handle());
    #[cfg(windows)]
    {
        const LB_ITEMFROMPOINT: u32 = 0x01A9;
        let point = list.screen_to_client(wxdragon::utils::get_mouse_position());
        let packed = (point.x & 0xFFFF) | (point.y << 16);
        // SAFETY: a live list box of this process; the message reads a point packed in its
        // parameter.
        let found =
            unsafe { win::SendMessageW(list.get_handle(), LB_ITEMFROMPOINT, 0, packed as isize) };
        // The high word says that the point is outside the rows.
        (found >> 16 == 0).then_some((found & 0xFFFF) as u32)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = list.get_handle();
        None
    }
}

/// Opens the system's file manager, the Explorer or the Finder, on the folder of `file`, `file`
/// selected: whether the system accepted it.
pub fn show_in_file_manager(file: &std::path::Path) -> bool {
    let parameters = format!("/select,\"{}\"", file.display());
    if FAKE_BROWSER.load(std::sync::atomic::Ordering::SeqCst) {
        crate::app_log::write(
            namplivi_core::log::LogKind::Event,
            &format!("explorer {parameters}"),
        );
        return true;
    }
    #[cfg(target_os = "macos")]
    return mac::show_in_finder(file);
    #[cfg(not(target_os = "macos"))]
    open_in_explorer(&parameters)
}

/// Opens the system's file manager, the Explorer or the Finder, on `folder`: whether the system
/// accepted it.
pub fn open_folder(folder: &std::path::Path) -> bool {
    let parameters = format!("\"{}\"", folder.display());
    if FAKE_BROWSER.load(std::sync::atomic::Ordering::SeqCst) {
        crate::app_log::write(
            namplivi_core::log::LogKind::Event,
            &format!("explorer {parameters}"),
        );
        return true;
    }
    #[cfg(target_os = "macos")]
    return mac::open_folder(folder);
    #[cfg(not(target_os = "macos"))]
    open_in_explorer(&parameters)
}

#[cfg(windows)]
fn open_in_explorer(parameters: &str) -> bool {
    shell_open("explorer.exe", Some(parameters))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn open_in_explorer(_parameters: &str) -> bool {
    false
}

#[cfg(windows)]
fn open_in_system_browser(url: &str) -> bool {
    shell_open(url, None)
}

/// ShellExecute's "open" of `file` with `parameters`: whether the system accepted it.
#[cfg(windows)]
fn shell_open(file: &str, parameters: Option<&str>) -> bool {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            window: *mut std::ffi::c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }
    const SW_SHOWNORMAL: i32 = 1;
    let operation = wide_z("open");
    let file = wide_z(file);
    let parameters = parameters.map(wide_z);
    // SAFETY: NUL-terminated strings that outlive the call; no window nor folder.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            file.as_ptr(),
            parameters.as_ref().map_or(std::ptr::null(), |p| p.as_ptr()),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Above 32 is success.
    result > 32
}

#[cfg(not(windows))]
fn open_in_system_browser(url: &str) -> bool {
    std::process::Command::new("open").arg(url).spawn().is_ok()
}

/// Fills `bytes` from the system's cryptographically secure generator: whether it did.
#[cfg(windows)]
pub fn secure_random(bytes: &mut [u8]) -> bool {
    #[link(name = "bcrypt")]
    unsafe extern "system" {
        fn BCryptGenRandom(
            algorithm: *mut std::ffi::c_void,
            buffer: *mut u8,
            length: u32,
            flags: u32,
        ) -> i32;
    }
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x2;
    let Ok(length) = u32::try_from(bytes.len()) else {
        return false;
    };
    // SAFETY: the system's own generator, writing `length` bytes into `bytes`.
    unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            bytes.as_mut_ptr(),
            length,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        ) == 0
    }
}

#[cfg(not(windows))]
pub fn secure_random(bytes: &mut [u8]) -> bool {
    use std::io::Read;
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(bytes))
        .is_ok()
}

/// What a context menu's own loop took, seen while it is open.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuSeen {
    /// Enter, pressed on the item of this id, or on none.
    Enter(Option<i32>),
    /// Any other message: a moment of the loop where work waiting can run.
    Message,
}

/// Watches the context menus of the interface thread while it lives: `seen` is called on that
/// thread, inside the menu's loop. The system runs a menu in a loop of its own, in which
/// wxWidgets' idle work, and so a command posted from another thread, waits until the menu
/// closes; a screen reader reads the control under the menu as soon as it closes, before the
/// command the item sends has run. A message filter hook of the interface thread sees both first.
/// One at a time.
#[cfg(windows)]
pub struct MenuWatch {
    hook: isize,
}

#[cfg(windows)]
mod menu_watch {
    use std::cell::RefCell;
    use std::ffi::c_void;

    pub use self::select_item as select_menu_item;
    use super::{MenuSeen, MenuWatch, Msg};

    type Seen = Box<dyn FnMut(MenuSeen)>;
    type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;

    thread_local! {
        static WATCHER: RefCell<Option<Seen>> = const { RefCell::new(None) };
    }

    const WH_MSGFILTER: i32 = -1;
    const MSGF_MENU: i32 = 2;
    const WM_KEYDOWN: u32 = 0x0100;
    const VK_RETURN: usize = 0x0D;
    const MN_GETHMENU: u32 = 0x01E1;
    const MF_BYPOSITION: u32 = 0x400;
    const MF_HILITE: u32 = 0x80;
    /// The class of a menu's window.
    const MENU_CLASS: &str = "#32768";

    type EnumProc = unsafe extern "system" fn(*mut c_void, isize) -> i32;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWindowsHookExW(kind: i32, hook: HookProc, module: isize, thread: u32) -> isize;
        fn UnhookWindowsHookEx(hook: isize) -> i32;
        fn CallNextHookEx(hook: isize, code: i32, wparam: usize, lparam: isize) -> isize;
        fn GetMenuItemCount(menu: isize) -> i32;
        fn GetMenuState(menu: isize, item: u32, flags: u32) -> u32;
        fn GetMenuItemID(menu: isize, position: i32) -> u32;
        fn EnumThreadWindows(thread: u32, proc: EnumProc, data: isize) -> i32;
        fn IsWindowVisible(window: *mut c_void) -> i32;
        fn GetClassNameW(window: *mut c_void, name: *mut u16, length: i32) -> i32;
        fn SendMessageW(window: *mut c_void, message: u32, wparam: usize, lparam: isize) -> isize;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }

    impl MenuWatch {
        /// `None` if the system refused the hook: the menu then works without it.
        pub fn install(seen: impl FnMut(MenuSeen) + 'static) -> Option<MenuWatch> {
            // SAFETY: a hook of this thread alone, removed on drop; the procedure is this module's.
            let hook = unsafe { SetWindowsHookExW(WH_MSGFILTER, filter, 0, GetCurrentThreadId()) };
            if hook == 0 {
                return None;
            }
            WATCHER.with_borrow_mut(|watcher| *watcher = Some(Box::new(seen)));
            Some(MenuWatch { hook })
        }
    }

    impl Drop for MenuWatch {
        fn drop(&mut self) {
            // SAFETY: the hook this watch installed.
            unsafe { UnhookWindowsHookEx(self.hook) };
            WATCHER.with_borrow_mut(|watcher| *watcher = None);
        }
    }

    unsafe extern "system" fn filter(code: i32, wparam: usize, lparam: isize) -> isize {
        if code == MSGF_MENU && lparam != 0 {
            // SAFETY: for a message filter hook, `lparam` points to the message the loop took.
            let message = unsafe { &*(lparam as *const Msg) };
            let seen = if message.message == WM_KEYDOWN && message.wparam == VK_RETURN {
                MenuSeen::Enter(highlighted_item())
            } else {
                MenuSeen::Message
            };
            // Taken out while it runs: what it does may pump a message, which comes back here.
            let watcher = WATCHER.with_borrow_mut(Option::take);
            if let Some(mut watcher) = watcher {
                watcher(seen);
                WATCHER.with_borrow_mut(|slot| {
                    if slot.is_none() {
                        *slot = Some(watcher);
                    }
                });
            }
        }
        // SAFETY: the parameters this hook was given.
        unsafe { CallNextHookEx(0, code, wparam, lparam) }
    }

    fn class_of(window: *mut c_void) -> String {
        let mut name = [0u16; 64];
        // SAFETY: the buffer's length is given.
        let length = unsafe { GetClassNameW(window, name.as_mut_ptr(), name.len() as i32) };
        String::from_utf16_lossy(&name[..length.max(0) as usize])
    }

    /// Puts the keys on the item at `position` of the open menu of this thread, as an arrow
    /// would: the reader says it. Whether a menu was open to take it.
    pub fn select_item(position: usize) -> bool {
        const MN_SELECTITEM: u32 = 0x01E5;
        let Some(window) = open_menu_window() else {
            return false;
        };
        // SAFETY: a menu window of this thread, and a position the caller's menu holds.
        unsafe { SendMessageW(window, MN_SELECTITEM, position, 0) };
        true
    }

    /// The window of the menu open on this thread, if one is.
    fn open_menu_window() -> Option<*mut c_void> {
        unsafe extern "system" fn find(window: *mut c_void, found: isize) -> i32 {
            // SAFETY: a window of this thread.
            if class_of(window) == MENU_CLASS && unsafe { IsWindowVisible(window) } != 0 {
                // SAFETY: `found` is the address of the caller's `window`, alive through the
                // enumeration.
                unsafe { *(found as *mut *mut c_void) = window };
                return 0;
            }
            1
        }
        let mut window: *mut c_void = std::ptr::null_mut();
        // SAFETY: the callback writes only into `window`, which outlives the call.
        unsafe {
            EnumThreadWindows(
                GetCurrentThreadId(),
                find,
                &mut window as *mut *mut c_void as isize,
            )
        };
        (!window.is_null()).then_some(window)
    }

    /// The id of the item the keys are on in the open menu of this thread.
    fn highlighted_item() -> Option<i32> {
        let window = open_menu_window()?;
        // SAFETY: a menu window of this thread; the answer is its menu.
        let menu = unsafe { SendMessageW(window, MN_GETHMENU, 0, 0) };
        if menu == 0 {
            return None;
        }
        // SAFETY: the menu just read, and positions within it.
        unsafe {
            (0..GetMenuItemCount(menu))
                .find(|&at| GetMenuState(menu, at as u32, MF_BYPOSITION) & MF_HILITE != 0)
                .map(|at| GetMenuItemID(menu, at) as i32)
        }
    }
}

#[cfg(windows)]
pub use menu_watch::select_menu_item;

#[cfg(target_os = "macos")]
pub use mac::{
    answer_system_chords_in_menus, press_drop_down, retitle_system_menus, say_the_choice_once,
    show_as_a_link,
};

/// Nothing is set up outside the Mac: on Windows a list's menu answers them through its
/// [`MenuWatch`].
#[cfg(not(target_os = "macos"))]
pub fn answer_system_chords_in_menus(_run: fn()) {}

/// Every menu of the bar is Namplivi's own outside the Mac.
#[cfg(not(target_os = "macos"))]
pub fn retitle_system_menus(_titles: &[(String, String)]) {}

/// No menu is watched on this system.
#[cfg(not(any(windows, target_os = "macos")))]
pub fn select_menu_item(_position: usize) -> bool {
    false
}

#[cfg(not(any(windows, target_os = "macos")))]
pub struct MenuWatch;

#[cfg(not(any(windows, target_os = "macos")))]
impl MenuWatch {
    pub fn install(_seen: impl FnMut(MenuSeen) + 'static) -> Option<MenuWatch> {
        None
    }
}

/// What becomes of a chord the [`KeyWatch`] saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyFate {
    /// It goes on its way: the accelerators, then the focused control.
    Pass,
    /// It was answered: the window never receives it.
    Taken,
    /// The focused control receives it, past the menu accelerators, as a key it edits with.
    ToControl,
}

/// Watches the keys the interface thread takes from its queue, before wxWidgets sees them:
/// `pressed` gets each chord with the top-level window it was pressed in, and says what becomes of
/// it. A chord the menu bar does not hold has no
/// accelerator, and a key handler on each control would miss the notebook's own Ctrl+Tab; a
/// dialog's char hook never sees a posted key. One at a time.
#[cfg(windows)]
pub struct KeyWatch {
    hook: isize,
}

#[cfg(windows)]
mod key_watch {
    use std::cell::RefCell;
    use std::ffi::c_void;

    use namplivi_core::chord::{Chord, Key};

    use super::{DispatchMessageW, KeyFate, KeyWatch, Msg, TranslateMessage};

    type Pressed = Box<dyn FnMut(Chord, usize) -> KeyFate>;
    type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;

    thread_local! {
        static WATCHER: RefCell<Option<Pressed>> = const { RefCell::new(None) };
    }

    const WH_GETMESSAGE: i32 = 3;
    const HC_ACTION: i32 = 0;
    const PM_REMOVE: usize = 1;
    const WM_NULL: u32 = 0;
    const WM_KEYDOWN: u32 = 0x0100;
    const GA_ROOT: u32 = 2;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWindowsHookExW(kind: i32, hook: HookProc, module: isize, thread: u32) -> isize;
        fn UnhookWindowsHookEx(hook: isize) -> i32;
        fn CallNextHookEx(hook: isize, code: i32, wparam: usize, lparam: isize) -> isize;
        fn GetAncestor(window: *mut c_void, flags: u32) -> *mut c_void;
        fn GetKeyState(key: i32) -> i16;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }

    impl KeyWatch {
        /// Watches the keys of this thread's windows. `None` if the system refused the hook.
        pub fn install(pressed: impl FnMut(Chord, usize) -> KeyFate + 'static) -> Option<KeyWatch> {
            // SAFETY: a hook of this thread alone, removed on drop; the procedure is this module's.
            let hook = unsafe { SetWindowsHookExW(WH_GETMESSAGE, watch, 0, GetCurrentThreadId()) };
            if hook == 0 {
                return None;
            }
            WATCHER.with_borrow_mut(|w| *w = Some(Box::new(pressed)));
            Some(KeyWatch { hook })
        }
    }

    impl Drop for KeyWatch {
        fn drop(&mut self) {
            // SAFETY: the hook this watch installed.
            unsafe { UnhookWindowsHookEx(self.hook) };
            WATCHER.with_borrow_mut(|w| *w = None);
        }
    }

    /// The chord of a key going down with the modifiers held, for the keys a command may take; `place`
    /// is the message's second parameter, which holds the key's place on the keyboard.
    fn chord(key: usize, place: isize) -> Option<Chord> {
        // SAFETY: a plain query of this thread's keyboard state.
        let down = |key: i32| unsafe { GetKeyState(key) } < 0;
        let alone = !down(0x10) && !down(0x11) && !down(0x12);
        let by_place = namplivi_core::chord::PlacedKey::ALL
            .into_iter()
            .find(|key| alone && (place >> 16) & 0x1FF == key.windows_scan_code() as isize);
        let key = match key {
            _ if by_place.is_some() => Key::Placed(by_place?),
            0x09 => Key::Tab,
            0x20 => Key::Space,
            0x0D => Key::Enter,
            0x1B => Key::Escape,
            0x2E => Key::Delete,
            0x21 => Key::PageUp,
            0x22 => Key::PageDown,
            0x23 => Key::End,
            0x24 => Key::Home,
            0x25 => Key::Left,
            0x26 => Key::Up,
            0x27 => Key::Right,
            0x28 => Key::Down,
            0x30..=0x39 | 0x41..=0x5A => Key::Char(char::from_u32(key as u32)?),
            0x70..=0x87 => Key::F(u8::try_from(key - 0x70 + 1).ok()?),
            _ => return None,
        };
        Some(Chord {
            ctrl: down(0x11),
            mac_control: false,
            alt: down(0x12),
            shift: down(0x10),
            key,
        })
    }

    unsafe extern "system" fn watch(code: i32, wparam: usize, lparam: isize) -> isize {
        // Only a message taken off the queue: a peek that leaves it there comes back.
        if code == HC_ACTION && wparam == PM_REMOVE && lparam != 0 {
            // SAFETY: for this hook, `lparam` points to the message the loop took, which the hook
            // may change.
            let message = unsafe { &mut *(lparam as *mut Msg) };
            if message.message == WM_KEYDOWN
                && let Some(chord) = chord(message.wparam, message.lparam)
            {
                // Taken out while it runs: what it does may pump a message, which comes back here.
                let watcher = WATCHER.with_borrow_mut(Option::take);
                if let Some(mut pressed) = watcher {
                    // SAFETY: a window handle the message carries; a stale one gives null.
                    let root = unsafe { GetAncestor(message.window, GA_ROOT) } as usize;
                    let fate = if root == 0 {
                        KeyFate::Pass
                    } else {
                        pressed(chord, root)
                    };
                    WATCHER.with_borrow_mut(|slot| {
                        if slot.is_none() {
                            *slot = Some(pressed);
                        }
                    });
                    match fate {
                        KeyFate::Pass => {}
                        KeyFate::Taken => message.message = WM_NULL,
                        // Dispatched here, the message skips wxWidgets' preprocessing, where the
                        // menu accelerators would take it before the control.
                        KeyFate::ToControl => {
                            // SAFETY: the message the loop took, whole, to the window it was for.
                            unsafe {
                                TranslateMessage(message);
                                DispatchMessageW(message);
                            }
                            message.message = WM_NULL;
                        }
                    }
                }
            }
        }
        // SAFETY: the parameters this hook was given.
        unsafe { CallNextHookEx(0, code, wparam, lparam) }
    }
}

#[cfg(target_os = "macos")]
pub use mac::KeyWatch;

#[cfg(not(any(windows, target_os = "macos")))]
pub struct KeyWatch;

#[cfg(not(any(windows, target_os = "macos")))]
impl KeyWatch {
    pub fn install(
        _pressed: impl FnMut(namplivi_core::chord::Chord, usize) -> KeyFate + 'static,
    ) -> Option<KeyWatch> {
        None
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_secret_written_is_read_back_by_another_read_then_deleted() {
        let name = format!("Namplivi/test/{}", std::process::id());
        let secret = "1\n-\nTube Tune\naccess-é";
        assert_eq!(read_secret(&name), Ok(None));
        write_secret(&name, secret).unwrap();
        assert_eq!(read_secret(&name).unwrap().as_deref(), Some(secret));
        write_secret(&name, "replaced").unwrap();
        assert_eq!(read_secret(&name).unwrap().as_deref(), Some("replaced"));
        assert_eq!(delete_secret(&name), Ok(true));
        assert_eq!(read_secret(&name), Ok(None));
        assert_eq!(delete_secret(&name), Ok(false));
    }

    /// A list of drivers and their classes written under the user's own key, removed after.
    struct Registry(String);

    impl Registry {
        fn new() -> Registry {
            let root = format!("Software\\Namplivi\\tests\\asio-{}", std::process::id());
            Registry(root)
        }

        fn add(&self, path: &str, value: Option<&str>, text: &str) {
            let key = format!("HKCU\\{}\\{path}", self.0);
            let mut command = std::process::Command::new("reg");
            command.args(["add", &key, "/f", "/d", text]);
            match value {
                Some(value) => command.args(["/v", value]),
                None => command.arg("/ve"),
            };
            assert!(command.output().unwrap().status.success(), "reg add {key}");
        }
    }

    impl Drop for Registry {
        fn drop(&mut self) {
            let key = format!("HKCU\\{}", self.0);
            let _ = std::process::Command::new("reg")
                .args(["delete", &key, "/f"])
                .output();
        }
    }

    #[test]
    fn the_asio_drivers_are_read_from_the_systems_list_as_juce_reads_it() {
        let registry = Registry::new();
        let class = |n: u8| format!("{{00000000-0000-0000-0000-00000000000{n}}}");
        for (key, description, n) in [
            ("Zeta", Some("Zeta Interface"), 1),
            ("Alpha", None, 2),
            ("ASIO Multimedia Driver", None, 3),
            ("ASIO DirectX Full Duplex Driver", None, 4),
            ("No DLL", None, 5),
            ("Unregistered", None, 6),
        ] {
            registry.add(&format!("ASIO\\{key}"), Some("CLSID"), &class(n));
            if let Some(description) = description {
                registry.add(&format!("ASIO\\{key}"), Some("Description"), description);
            }
            if n != 6 {
                let dll = if n == 5 { "" } else { "C:\\absent\\driver.dll" };
                registry.add(&format!("CLSID\\{}\\InprocServer32", class(n)), None, dll);
            }
        }
        let read = asio::drivers(
            asio::HKEY_CURRENT_USER,
            &format!("{}\\ASIO", registry.0),
            asio::HKEY_CURRENT_USER,
            &format!("{}\\CLSID", registry.0),
        );
        // In the registry's order, by description or key; the two JUCE leaves out, a class
        // without a DLL and an unregistered class are left out.
        assert_eq!(read, ["Alpha", "Zeta Interface"]);
        assert!(
            asio::drivers(
                asio::HKEY_CURRENT_USER,
                &format!("{}\\none", registry.0),
                asio::HKEY_CURRENT_USER,
                &format!("{}\\CLSID", registry.0),
            )
            .is_empty()
        );
    }

    #[test]
    fn reading_this_machines_asio_drivers_loads_none_of_their_dlls() {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetModuleHandleW(name: *const u16) -> *mut std::ffi::c_void;
        }
        // In a process of its own: the test that lists the devices through the engine loads every
        // driver, and a DLL is loaded for the whole process.
        const ALONE: &str = "NAMPLIVI_TEST_ASIO_ALONE";
        if std::env::var_os(ALONE).is_none() {
            let name =
                "platform::tests::reading_this_machines_asio_drivers_loads_none_of_their_dlls";
            let run = std::process::Command::new(std::env::current_exe().unwrap())
                .args([name, "--exact", "--nocapture"])
                .env(ALONE, "1")
                .output()
                .unwrap();
            let said = String::from_utf8_lossy(&run.stdout);
            let errors = String::from_utf8_lossy(&run.stderr);
            assert!(
                run.status.success() && said.contains("1 passed"),
                "{said}{errors}"
            );
            return;
        }
        let names = asio_drivers();
        let dlls = asio::driver_dlls();
        if dlls.is_empty() {
            eprintln!("skipped: no ASIO driver installed on this machine");
            return;
        }
        assert!(!names.is_empty());
        for dll in dlls {
            let path = wide_z(&dll);
            // SAFETY: a NUL-terminated name; the handle is only compared.
            let loaded = unsafe { GetModuleHandleW(path.as_ptr()) };
            assert!(loaded.is_null(), "{dll} loaded");
        }
    }

    #[test]
    fn two_draws_of_the_secure_generator_differ() {
        let (mut a, mut b) = ([0u8; 48], [0u8; 48]);
        assert!(secure_random(&mut a) && secure_random(&mut b));
        assert_ne!(a, b);
    }
}

/// A control's accessibility tree, written by the application through AccessKit and given to the
/// screen reader through UI Automation: for a control no native one can stand for.
#[cfg(windows)]
pub struct AccessibilityTree {
    adapter: std::cell::RefCell<accesskit_windows::SubclassingAdapter>,
}

#[cfg(windows)]
impl AccessibilityTree {
    /// Answers the screen reader for `window`, which must not be shown yet, with the tree
    /// `initial` gives when the reader first asks.
    pub fn new(
        window: *mut std::ffi::c_void,
        initial: impl FnMut() -> accesskit::TreeUpdate + 'static,
        _asked: fn(accesskit::ActionRequest),
    ) -> AccessibilityTree {
        struct Activation<F>(F);
        impl<F: FnMut() -> accesskit::TreeUpdate> accesskit::ActivationHandler for Activation<F> {
            fn request_initial_tree(&mut self) -> Option<accesskit::TreeUpdate> {
                Some((self.0)())
            }
        }
        /// The control answers its keys only: its tree offers the reader no action.
        struct NoAction;
        impl accesskit::ActionHandler for NoAction {
            fn do_action(&mut self, _request: accesskit::ActionRequest) {}
        }
        let adapter = accesskit_windows::SubclassingAdapter::new(
            accesskit_windows::HWND(window),
            Activation(initial),
            NoAction,
        );
        AccessibilityTree {
            adapter: std::cell::RefCell::new(adapter),
        }
    }

    /// Applies `update` and raises its events, once the reader has asked for the tree.
    pub fn update(&self, update: accesskit::TreeUpdate) {
        let events = self.adapter.borrow_mut().update_if_active(|| update);
        // Raised without the adapter borrowed: the reader asks the tree again meanwhile.
        if let Some(events) = events {
            events.raise();
        }
    }

    /// Applies `update` without its events: the reader finds it as it next reads the tree.
    pub fn update_unsaid(&self, update: accesskit::TreeUpdate) {
        drop(self.adapter.borrow_mut().update_if_active(|| update));
    }

    /// The adapter follows the window's focus itself.
    pub fn focus_changed(&self, _focused: bool) {}
}

/// A control's accessibility tree, written by the application through AccessKit and given to
/// VoiceOver through NSAccessibility: the same tree as on Windows.
#[cfg(target_os = "macos")]
pub struct AccessibilityTree {
    adapter: std::cell::RefCell<accesskit_macos::SubclassingAdapter>,
}

#[cfg(target_os = "macos")]
impl AccessibilityTree {
    /// Answers VoiceOver for `window`, an `NSView` never shown nor focused yet, with the tree
    /// `initial` gives when VoiceOver first asks. An action of the tree that VoiceOver asks for goes
    /// to `asked` once its call is over: it waits for the answer meanwhile.
    pub fn new(
        window: *mut std::ffi::c_void,
        initial: impl FnMut() -> accesskit::TreeUpdate + 'static,
        asked: fn(accesskit::ActionRequest),
    ) -> AccessibilityTree {
        struct Activation<F>(F);
        impl<F: FnMut() -> accesskit::TreeUpdate> accesskit::ActivationHandler for Activation<F> {
            fn request_initial_tree(&mut self) -> Option<accesskit::TreeUpdate> {
                Some((self.0)())
            }
        }
        struct Asked(fn(accesskit::ActionRequest));
        impl accesskit::ActionHandler for Asked {
            fn do_action(&mut self, request: accesskit::ActionRequest) {
                let asked = self.0;
                wxdragon::call_after(Box::new(move || asked(request)));
            }
        }
        // SAFETY: wxWidgets' handle of a window on macOS is its `NSView`, alive as long as the
        // window, which owns this tree.
        let adapter = unsafe {
            accesskit_macos::SubclassingAdapter::new(window, Activation(initial), Asked(asked))
        };
        AccessibilityTree {
            adapter: std::cell::RefCell::new(adapter),
        }
    }

    /// Applies `update` and raises its notifications, once VoiceOver has asked for the tree.
    pub fn update(&self, update: accesskit::TreeUpdate) {
        let events = self.adapter.borrow_mut().update_if_active(|| update);
        // Raised without the adapter borrowed: VoiceOver asks the tree again meanwhile.
        if let Some(events) = events {
            events.raise();
        }
    }

    /// Applies `update` without its notifications: VoiceOver finds it as it next reads the tree.
    pub fn update_unsaid(&self, update: accesskit::TreeUpdate) {
        drop(self.adapter.borrow_mut().update_if_active(|| update));
    }

    /// The control took or lost the keyboard focus. Unlike UI Automation's adapter, which follows
    /// the window's focus itself, the macOS one is told: without it, VoiceOver is never sent to
    /// the tree's focused node.
    pub fn focus_changed(&self, focused: bool) {
        let events = self.adapter.borrow_mut().update_view_focus_state(focused);
        if let Some(events) = events {
            events.raise();
        }
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub struct AccessibilityTree;

#[cfg(not(any(windows, target_os = "macos")))]
impl AccessibilityTree {
    pub fn new(
        _window: *mut std::ffi::c_void,
        _initial: impl FnMut() -> accesskit::TreeUpdate + 'static,
        _asked: fn(accesskit::ActionRequest),
    ) -> AccessibilityTree {
        AccessibilityTree
    }

    pub fn update(&self, _update: accesskit::TreeUpdate) {}

    pub fn update_unsaid(&self, _update: accesskit::TreeUpdate) {}

    pub fn focus_changed(&self, _focused: bool) {}
}
