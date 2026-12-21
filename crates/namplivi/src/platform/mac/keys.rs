//! The keys of the application's windows, seen before AppKit hands them to the menu bar or to the
//! focused control: a local event monitor of NSEvent, the Mac's counterpart of the Windows hook.

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};
use std::sync::OnceLock;

use namplivi_core::chord::{Chord, Key, PlacedKey};
use namplivi_core::key_fate::{TextAction, text_action};
use namplivi_core::log::{LogKind, key_text};
use namplivi_core::platform::Platform;

use super::block::Block;
use super::runtime::replace_method;
use super::{Id, Sel, application, class, objc_msgSend, selector, send, send1};
use crate::app_log;
use crate::platform::KeyFate;

type Pressed = Box<dyn FnMut(Chord, usize) -> KeyFate>;

thread_local! {
    static WATCHER: RefCell<Option<Pressed>> = const { RefCell::new(None) };
    /// The key event being given to its control, which the menus leave alone; null when there is
    /// none.
    static GIVEN: Cell<Id> = const { Cell::new(std::ptr::null_mut()) };
    /// The button Escape presses in its window; null when there is none.
    static ESCAPED: Cell<Id> = const { Cell::new(std::ptr::null_mut()) };
}

/// `-[NSMenu performKeyEquivalent:]`.
type KeyEquivalent = unsafe extern "C" fn(Id, Sel, Id) -> bool;

/// AppKit's own answer, which [`menu_key_equivalent`] stands in front of.
static MENU_KEY_EQUIVALENT: OnceLock<KeyEquivalent> = OnceLock::new();

/// Keeps the menus from answering a key given to its control. Each control of wxWidgets offers the
/// keys it receives to the menu bar before it looks at them, and only an accelerator table that
/// holds the key would stop it: the menus themselves have to let it through.
fn keep_given_keys_from_the_menus() {
    if MENU_KEY_EQUIVALENT.get().is_some() {
        return;
    }
    let with = menu_key_equivalent as *const c_void;
    // SAFETY: a method of NSMenu, replaced by one of the same signature that calls it.
    unsafe {
        if let Some(own) = replace_method(class(c"NSMenu"), c"performKeyEquivalent:", with) {
            let own = std::mem::transmute::<*const c_void, KeyEquivalent>(own);
            let _ = MENU_KEY_EQUIVALENT.set(own);
        }
    }
}

unsafe extern "C" fn menu_key_equivalent(menu: Id, name: Sel, event: Id) -> bool {
    if !event.is_null() && event == GIVEN.get() {
        return false;
    }
    let Some(own) = MENU_KEY_EQUIVALENT.get() else {
        return false;
    };
    // SAFETY: AppKit's own method, with the arguments it was called with.
    unsafe { own(menu, name, event) }
}

/// `NSEventTypeKeyDown`.
pub const KEY_DOWN: u64 = 10;
const KEY_UP: u64 = 11;
const KEY_DOWN_MASK: u64 = 1 << KEY_DOWN;
const KEY_UP_MASK: u64 = 1 << KEY_UP;

const SHIFT: u64 = 1 << 17;
const CONTROL: u64 = 1 << 18;
const OPTION: u64 = 1 << 19;
const COMMAND: u64 = 1 << 20;

/// The keys of the number row, by their virtual key code: Command-1 is the same key whatever the
/// layout makes it type (`&` on a French one).
const DIGITS: [(u16, char); 10] = [
    (29, '0'),
    (18, '1'),
    (19, '2'),
    (20, '3'),
    (21, '4'),
    (23, '5'),
    (22, '6'),
    (26, '7'),
    (28, '8'),
    (25, '9'),
];

/// The keys that type nothing, by their virtual key code.
const NAMED: [(u16, Key); 32] = [
    (48, Key::Tab),
    (49, Key::Space),
    (36, Key::Enter),
    (76, Key::Enter),
    (51, Key::Back),
    (117, Key::Delete),
    (53, Key::Escape),
    (123, Key::Left),
    (124, Key::Right),
    (125, Key::Down),
    (126, Key::Up),
    (115, Key::Home),
    (119, Key::End),
    (116, Key::PageUp),
    (121, Key::PageDown),
    (114, Key::Insert),
    (122, Key::F(1)),
    (120, Key::F(2)),
    (99, Key::F(3)),
    (118, Key::F(4)),
    (96, Key::F(5)),
    (97, Key::F(6)),
    (98, Key::F(7)),
    (100, Key::F(8)),
    (101, Key::F(9)),
    (109, Key::F(10)),
    (103, Key::F(11)),
    (111, Key::F(12)),
    (105, Key::F(13)),
    (107, Key::F(14)),
    (113, Key::F(15)),
    (106, Key::F(16)),
];

/// The keypad's keys, by their virtual key code.
const KEYPAD: [u16; 18] = [
    65, 67, 69, 71, 75, 78, 81, 82, 83, 84, 85, 86, 87, 88, 89, 91, 92, 64,
];

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceFlagsState(state: i32) -> u64;
    fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
}

/// `kCGEventSourceStateCombinedSessionState`: the keyboard as every source of the session left it.
const SESSION: i32 = 0;

/// Watches the keys of the application's windows while it lives: `pressed` gets each chord with
/// the content view of the window it was pressed in, which is what wxWidgets gives as a window's
/// handle, and says what becomes of it. One at a time.
pub struct KeyWatch {
    monitor: Id,
}

impl KeyWatch {
    /// `None` if AppKit gave no monitor.
    pub fn install(pressed: impl FnMut(Chord, usize) -> KeyFate + 'static) -> Option<KeyWatch> {
        /// What `+[NSEvent addLocalMonitorForEventsMatchingMask:handler:]` runs.
        // SAFETY: the handler takes an NSEvent and returns one, as `watch` does.
        static WATCH: Block = unsafe { Block::global(watch as *const c_void) };
        let add: unsafe extern "C" fn(Id, Sel, u64, *const Block) -> Id =
            // SAFETY: objc_msgSend called with the method's signature.
            unsafe { std::mem::transmute(objc_msgSend as unsafe extern "C" fn()) };
        // SAFETY: a class method taking a mask and a block, returning the monitor.
        let monitor = unsafe {
            add(
                class(c"NSEvent"),
                selector(c"addLocalMonitorForEventsMatchingMask:handler:"),
                KEY_DOWN_MASK | KEY_UP_MASK,
                &raw const WATCH,
            )
        };
        if monitor.is_null() {
            return None;
        }
        // SAFETY: kept until the watch is dropped, as `removeMonitor:` requires.
        let monitor: Id = unsafe { send(monitor, c"retain") };
        keep_given_keys_from_the_menus();
        WATCHER.with_borrow_mut(|w| *w = Some(Box::new(pressed)));
        Some(KeyWatch { monitor })
    }
}

/// While it lives, Escape presses a button of an alert, as the `KeyWatch` sees it pressed in the
/// alert's window.
pub struct EscapePresses {
    before: Id,
}

impl EscapePresses {
    pub fn new(button: Id) -> EscapePresses {
        EscapePresses {
            before: ESCAPED.replace(button),
        }
    }
}

impl Drop for EscapePresses {
    fn drop(&mut self) {
        ESCAPED.set(self.before);
    }
}

impl Drop for KeyWatch {
    fn drop(&mut self) {
        // SAFETY: the monitor this watch added and retained.
        unsafe {
            send1::<Id, ()>(class(c"NSEvent"), c"removeMonitor:", self.monitor);
            send::<()>(self.monitor, c"release");
        }
        WATCHER.with_borrow_mut(|w| *w = None);
    }
}

unsafe extern "C" fn watch(_block: *const Block, event: Id) -> Id {
    // SAFETY: AppKit calls the monitor on the main thread with a key event, which answers these.
    let (kind, flags, window): (u64, u64, Id) = unsafe {
        (
            send(event, c"type"),
            send(event, c"modifierFlags"),
            send(event, c"window"),
        )
    };
    if kind == KEY_DOWN && app_log::detailed() {
        app_log::write(LogKind::Key, &key_text(chord_of(event, flags)));
    }
    if window.is_null() {
        return event;
    }
    if kind == KEY_UP {
        // AppKit gives no key window the release of a key pressed with Command: the window's
        // control receives it here, so that a held chord ends as it does elsewhere.
        if flags & COMMAND != 0 {
            // SAFETY: the window the event is for, which takes any event.
            unsafe { send1::<Id, ()>(window, c"sendEvent:", event) };
            return std::ptr::null_mut();
        }
        return event;
    }
    let Some(chord) = chord_of(event, flags) else {
        return event;
    };
    let button = ESCAPED.get();
    let alone = !(chord.ctrl || chord.mac_control || chord.alt || chord.shift);
    if chord.key == Key::Escape && alone && !button.is_null() {
        // SAFETY: a button alive as long as its `EscapePresses`, on the UI thread.
        unsafe {
            if send::<Id>(button, c"window") == window {
                send1::<Id, ()>(button, c"performClick:", std::ptr::null_mut());
                return std::ptr::null_mut();
            }
        }
    }
    // SAFETY: a window answers its content view.
    let root = unsafe { send::<Id>(window, c"contentView") } as usize;
    // Taken out while it runs: what it does may run an event loop, which comes back here.
    let watcher = WATCHER.with_borrow_mut(Option::take);
    let Some(mut pressed) = watcher else {
        return event;
    };
    let fate = pressed(chord, root);
    WATCHER.with_borrow_mut(|slot| {
        if slot.is_none() {
            *slot = Some(pressed);
        }
    });
    match fate {
        KeyFate::Pass => event,
        KeyFate::Taken => std::ptr::null_mut(),
        KeyFate::ToControl => {
            to_control(event, window, chord);
            std::ptr::null_mut()
        }
    }
}

/// Gives `event` to the focused control of `window`, past the menu bar. A text field's edit
/// chords reach it only as the actions an Edit menu would send it.
fn to_control(event: Id, window: Id, chord: Chord) {
    let action: Option<&CStr> = text_action(chord, Platform::Mac).map(|action| match action {
        TextAction::SelectAll => c"selectAll:",
        TextAction::Cut => c"cut:",
        TextAction::Copy => c"copy:",
        TextAction::Paste => c"paste:",
        TextAction::Undo => c"undo:",
        TextAction::Redo => c"redo:",
    });
    match action {
        Some(action) => {
            let send_action: unsafe extern "C" fn(Id, Sel, Sel, Id, Id) -> bool =
                // SAFETY: objc_msgSend called with the method's signature.
                unsafe { std::mem::transmute(objc_msgSend as unsafe extern "C" fn()) };
            // SAFETY: `sendAction:to:from:` with no target goes to the first responder.
            unsafe {
                send_action(
                    application(),
                    selector(c"sendAction:to:from:"),
                    selector(action),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            };
        }
        None => {
            // What the key does may open a dialog, whose own keys come here before this one ends.
            let outer = GIVEN.replace(event);
            // SAFETY: the window the event is for; its first responder receives the key.
            unsafe { send1::<Id, ()>(window, c"sendEvent:", event) };
            GIVEN.set(outer);
        }
    }
}

/// The chord of a key event: Command is Ctrl, Control the Mac's own. A letter or a sign is the
/// one the key types without modifiers in the current layout.
fn chord_of(event: Id, flags: u64) -> Option<Chord> {
    // SAFETY: a key event answers its virtual key code.
    let code: u16 = unsafe { send(event, c"keyCode") };
    let alone = flags & (COMMAND | CONTROL | OPTION | SHIFT) == 0;
    let placed = PlacedKey::ALL
        .into_iter()
        .find(|key| alone && key.mac_key_code() == code);
    let key = if let Some(placed) = placed {
        Key::Placed(placed)
    } else if let Some(&(_, key)) = NAMED.iter().find(|(c, _)| *c == code) {
        key
    } else if KEYPAD.contains(&code) {
        Key::Numpad
    } else if let Some(&(_, digit)) = DIGITS.iter().find(|(c, _)| *c == code) {
        Key::Char(digit)
    } else {
        let typed = typed_alone(event)?;
        if !typed.is_ascii_graphic() || typed == '+' {
            return None;
        }
        Key::Char(typed.to_ascii_uppercase())
    };
    Some(Chord {
        ctrl: flags & COMMAND != 0,
        mac_control: flags & CONTROL != 0,
        alt: flags & OPTION != 0,
        shift: flags & SHIFT != 0,
        key,
    })
}

/// The character `event`'s key types with no modifier held.
fn typed_alone(event: Id) -> Option<char> {
    // SAFETY: a key event answers `charactersByApplyingModifiers:` (macOS 10.15) with an
    // autoreleased string, read at once.
    let text: Id = unsafe { send1(event, c"charactersByApplyingModifiers:", 0u64) };
    if text.is_null() {
        return None;
    }
    // SAFETY: an NSString's UTF-8 form, alive as long as the string.
    let utf8: *const c_char = unsafe { send(text, c"UTF8String") };
    if utf8.is_null() {
        return None;
    }
    // SAFETY: a NUL-terminated string from the call above.
    let text = unsafe { CStr::from_ptr(utf8) }.to_str().ok()?;
    let mut chars = text.chars();
    let first = chars.next()?;
    chars.next().is_none().then_some(first)
}

/// Whether `chord` is held now, on the keyboard as the session sees it. With a modifier, the
/// modifiers tell a chord from a menu choice; without one, the key itself must be down.
pub fn chord_held(chord: Chord) -> bool {
    // SAFETY: plain queries of the session's keyboard state.
    let flags = unsafe { CGEventSourceFlagsState(SESSION) };
    let same = (flags & COMMAND != 0) == chord.ctrl
        && (flags & CONTROL != 0) == chord.mac_control
        && (flags & OPTION != 0) == chord.alt
        && (flags & SHIFT != 0) == chord.shift;
    if !same {
        return false;
    }
    if chord.ctrl || chord.mac_control || chord.alt || chord.shift {
        return true;
    }
    let code = match chord.key {
        Key::Placed(placed) => Some(placed.mac_key_code()),
        key => NAMED.iter().find(|(_, k)| *k == key).map(|&(code, _)| code),
    };
    // SAFETY: as above.
    code.is_some_and(|code| unsafe { CGEventSourceKeyState(SESSION, code) })
}
