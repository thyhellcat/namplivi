//! The application's menus. AppKit tracks an open menu in a run loop mode of its own, where neither
//! wxWidgets' idle work nor the system's hot keys run until the menu closes.

use std::ffi::c_void;

use super::{Id, application, cf_string, ns_string, send, send1};

#[repr(C)]
struct TimerContext {
    version: isize,
    info: *mut c_void,
    retain: *const c_void,
    release: *const c_void,
    copy_description: *const c_void,
}

type TimerCallout = unsafe extern "C" fn(*mut c_void, *mut c_void);

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    /// The mode a menu, among other things AppKit tracks, runs the main loop in.
    static NSEventTrackingRunLoopMode: *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFAbsoluteTimeGetCurrent() -> f64;
    fn CFRunLoopGetMain() -> *mut c_void;
    fn CFRunLoopTimerCreate(
        allocator: *const c_void,
        fire: f64,
        interval: f64,
        flags: u64,
        order: isize,
        callout: TimerCallout,
        context: *mut TimerContext,
    ) -> *mut c_void;
    fn CFRunLoopAddTimer(run_loop: *mut c_void, timer: *mut c_void, mode: *const c_void);
}

/// How often the waiting hot keys are looked for while a menu is open, in seconds.
const PERIOD: f64 = 0.05;

#[repr(C)]
struct EventTypeSpec {
    class: u32,
    kind: u32,
}

/// `kEventClassKeyboard`, `kEventHotKeyPressed`.
const HOT_KEY_PRESSED: EventTypeSpec = EventTypeSpec {
    class: u32::from_be_bytes(*b"keyb"),
    kind: 5,
};

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn ReceiveNextEvent(
        count: u32,
        types: *const EventTypeSpec,
        timeout: f64,
        pull: bool,
        event: *mut *mut c_void,
    ) -> i32;
    fn SendEventToEventTarget(event: *mut c_void, target: *mut c_void) -> i32;
    fn GetEventDispatcherTarget() -> *mut c_void;
    fn ReleaseEvent(event: *mut c_void);
}

/// Sends the system's hot keys waiting in the queue to their handlers now: a menu's tracking
/// leaves them there until it closes, so the emergency mute would wait for the menu.
fn dispatch_hot_keys() {
    let types = [HOT_KEY_PRESSED];
    loop {
        let mut event = std::ptr::null_mut();
        // SAFETY: one event type, no wait; a pulled event is ours to release.
        let status = unsafe { ReceiveNextEvent(1, types.as_ptr(), 0.0, true, &mut event) };
        if status != 0 || event.is_null() {
            break;
        }
        // SAFETY: the event just pulled, sent where the application's loop would send it.
        unsafe {
            SendEventToEventTarget(event, GetEventDispatcherTarget());
            ReleaseEvent(event);
        }
    }
}

/// Answers the system's chords while any menu of the application is open, a menu of the menu bar
/// and a context menu included, for the life of the application: every [`PERIOD`] of a menu's
/// tracking, the waiting hot keys reach their handlers and `run` runs the chords they posted.
pub fn answer_system_chords_in_menus(run: fn()) {
    let mut context = TimerContext {
        version: 0,
        info: run as *mut c_void,
        retain: std::ptr::null(),
        release: std::ptr::null(),
        copy_description: std::ptr::null(),
    };
    // SAFETY: a repeating timer of the main run loop, its context copied by the call. It is
    // never removed: it fires only in the tracking mode, while a menu is open.
    unsafe {
        let timer = CFRunLoopTimerCreate(
            std::ptr::null(),
            CFAbsoluteTimeGetCurrent() + PERIOD,
            PERIOD,
            0,
            0,
            tracking_tick,
            &mut context,
        );
        if !timer.is_null() {
            CFRunLoopAddTimer(CFRunLoopGetMain(), timer, NSEventTrackingRunLoopMode);
        }
    }
}

unsafe extern "C" fn tracking_tick(_timer: *mut c_void, info: *mut c_void) {
    dispatch_hot_keys();
    // SAFETY: `info` is the `fn()` given to `answer_system_chords_in_menus`.
    let run: fn() = unsafe { std::mem::transmute::<*mut c_void, fn()>(info) };
    run();
}

/// Gives each item of the application menu and of the Window menu, and the Window menu itself, the
/// second of the `titles` whose first it shows. wxWidgets gives no way to reach these items. What
/// macOS adds to the two menus itself, in its own language, stays.
pub fn retitle_system_menus(titles: &[(String, String)]) {
    let retitle = |shown: Id| {
        // SAFETY: an NSMenuItem or an NSMenu: both hold an NSString, `title`, which `setTitle:`
        // copies. An NSString is a CFString.
        unsafe {
            let title = cf_string(send::<Id>(shown, c"title"));
            let new = titles
                .iter()
                .find(|(former, _)| Some(former) == title.as_ref());
            if let Some((_, new)) = new {
                send1::<Id, ()>(shown, c"setTitle:", ns_string(new));
            }
        }
    };
    // SAFETY: AppKit's documented methods, on the interface thread; a null receiver answers null or
    // zero, and an index is one of the menu's.
    unsafe {
        let bar: Id = send(application(), c"mainMenu");
        if bar.is_null() || send::<isize>(bar, c"numberOfItems") == 0 {
            return;
        }
        let of_the_application: Id = send(send1::<isize, Id>(bar, c"itemAtIndex:", 0), c"submenu");
        let windows: Id = send(application(), c"windowsMenu");
        for menu in [of_the_application, windows] {
            for at in 0..send::<isize>(menu, c"numberOfItems") {
                retitle(send1(menu, c"itemAtIndex:", at));
            }
        }
        if !windows.is_null() {
            retitle(windows);
        }
    }
}
