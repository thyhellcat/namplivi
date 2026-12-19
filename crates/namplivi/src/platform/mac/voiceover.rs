//! What is said to VoiceOver's user while another application is in front: VoiceOver's AppleScript
//! command `output`, sent as an Apple event, or a system voice. Prism sends the same event, but
//! falls back by itself on an announcement that VoiceOver ignores from there, and tells nobody.

use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{LazyLock, OnceLock};
use std::time::Duration;

use namplivi_core::log::LogKind;
use namplivi_core::voiceover::{self, DONE, NOT_RUNNING, Permission, Said, Status, Unsaid};

use super::{Id, cf_string, class, ns_string, send, send1};
use crate::app_log;

const VOICEOVER: &CStr = c"com.apple.VoiceOver";

const fn four(code: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*code)
}

/// `AEDesc`, which its header packs on two bytes.
#[repr(C, packed(2))]
struct Descriptor {
    kind: u32,
    data: *mut c_void,
}

impl Descriptor {
    const fn empty() -> Descriptor {
        Descriptor {
            kind: four(b"null"),
            data: std::ptr::null_mut(),
        }
    }

    fn new(kind: u32, data: &[u8]) -> Result<Descriptor, Status> {
        let mut made = Descriptor::empty();
        // SAFETY: the call copies `data` into the descriptor, disposed of when dropped.
        let status =
            unsafe { AECreateDesc(kind, data.as_ptr().cast(), data.len() as isize, &mut made) };
        checked(status)?;
        Ok(made)
    }
}

impl Drop for Descriptor {
    fn drop(&mut self) {
        // SAFETY: a descriptor this value owns, or an empty one, which the call takes too.
        unsafe { AEDisposeDesc(self) };
    }
}

/// An `OSErr`, as a result.
fn checked(status: i16) -> Result<(), Status> {
    match status {
        0 => Ok(()),
        other => Err(other.into()),
    }
}

#[link(name = "CoreServices", kind = "framework")]
unsafe extern "C" {
    fn AECreateDesc(kind: u32, data: *const c_void, size: isize, made: *mut Descriptor) -> i16;
    fn AEDisposeDesc(descriptor: *mut Descriptor) -> i16;
    fn AECreateAppleEvent(
        event_class: u32,
        event: u32,
        target: *const Descriptor,
        return_id: i16,
        transaction: i32,
        made: *mut Descriptor,
    ) -> i16;
    fn AEPutParamPtr(
        event: *mut Descriptor,
        keyword: u32,
        kind: u32,
        data: *const c_void,
        size: isize,
    ) -> i16;
    fn AEGetParamPtr(
        event: *const Descriptor,
        keyword: u32,
        wanted: u32,
        kind: *mut u32,
        data: *mut c_void,
        size: isize,
        written: *mut isize,
    ) -> i16;
    fn AESendMessage(
        event: *const Descriptor,
        reply: *mut Descriptor,
        mode: i32,
        ticks: isize,
    ) -> i32;
    fn AEDeterminePermissionToAutomateTarget(
        target: *const Descriptor,
        event_class: u32,
        event: u32,
        ask: u8,
    ) -> i32;
}

// The system voice's classes, looked up by name.
#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {}

unsafe extern "C" {
    static _dispatch_main_q: c_char;
    fn dispatch_async_f(
        queue: *const c_char,
        context: *mut c_void,
        work: unsafe extern "C" fn(*mut c_void),
    );
}

#[link(name = "objc")]
unsafe extern "C" {
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}

/// Runs `work` with a pool of its own, on a thread AppKit gives none: what the system's calls
/// autorelease goes at its end.
fn with_a_pool<R>(work: impl FnOnce() -> R) -> R {
    // SAFETY: popped once, on the thread that pushed it, after all `work` left in it.
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let result = work();
        objc_autoreleasePoolPop(pool);
        result
    }
}

/// Whether macOS lets Namplivi send VoiceOver its commands: not answered yet while its question to
/// the user is open, or while VoiceOver hangs.
fn permission() -> Status {
    /// An answer comes at once otherwise.
    const WITHIN: Duration = Duration::from_secs(1);
    static PERMISSION: LazyLock<Permission> = LazyLock::new(Permission::default);
    PERMISSION.read(WITHIN, || with_a_pool(permission_once_answered))
}

/// The same, read without asking the user: Prism asks as Namplivi chooses VoiceOver's voice, before
/// it speaks.
fn permission_once_answered() -> Status {
    const ANY: u32 = four(b"****");
    match Descriptor::new(four(b"bund"), VOICEOVER.to_bytes()) {
        // SAFETY: a live descriptor of an application.
        Ok(target) => unsafe { AEDeterminePermissionToAutomateTarget(&target, ANY, ANY, 0) },
        Err(status) => status,
    }
}

/// Sends `output text` to VoiceOver, its process `process`; its refusal is the error.
fn output(process: i32, text: &str) -> Result<(), Status> {
    const DIRECT_OBJECT: u32 = four(b"----");
    const ERROR_NUMBER: u32 = four(b"errn");
    const UTF16: u32 = four(b"utxt");
    const INT32: u32 = four(b"long");
    const AUTOMATIC_RETURN_ID: i16 = -1;
    const WAIT_FOR_THE_REPLY: i32 = 3;
    /// Two seconds, in sixtieths.
    const WITHIN: isize = 120;
    let target = Descriptor::new(four(b"kpid"), &process.to_ne_bytes())?;
    let text: Vec<u16> = text.encode_utf16().collect();
    let mut event = Descriptor::empty();
    let mut reply = Descriptor::empty();
    // SAFETY: live descriptors, disposed of when dropped, and buffers of the sizes given.
    unsafe {
        checked(AECreateAppleEvent(
            four(b"VOAS"),
            four(b"outp"),
            &target,
            AUTOMATIC_RETURN_ID,
            0,
            &mut event,
        ))?;
        checked(AEPutParamPtr(
            &mut event,
            DIRECT_OBJECT,
            UTF16,
            text.as_ptr().cast(),
            size_of_val(text.as_slice()) as isize,
        ))?;
        let sent = AESendMessage(&event, &mut reply, WAIT_FOR_THE_REPLY, WITHIN);
        if sent != DONE {
            return Err(sent);
        }
        let (mut error, mut kind, mut written) = (DONE, 0, 0);
        // No error number in the reply: the command was obeyed.
        let found = AEGetParamPtr(
            &reply,
            ERROR_NUMBER,
            INT32,
            &mut kind,
            (&raw mut error).cast(),
            size_of::<Status>() as isize,
            &mut written,
        );
        if found == 0 && error != DONE {
            return Err(error);
        }
    }
    Ok(())
}

/// VoiceOver's process, on the UI thread.
fn voiceover_process() -> Option<i32> {
    // SAFETY: AppKit's documented methods; the array and the application are autoreleased.
    unsafe {
        let name: Id = send1(
            class(c"NSString"),
            c"stringWithUTF8String:",
            VOICEOVER.as_ptr(),
        );
        let running: Id = send1(
            class(c"NSRunningApplication"),
            c"runningApplicationsWithBundleIdentifier:",
            name,
        );
        let first: Id = send(running, c"firstObject");
        (!first.is_null()).then(|| send(first, c"processIdentifier"))
    }
}

/// Writes to the log whether macOS lets Namplivi control VoiceOver.
pub fn log_voiceover_permission() {
    // Not on the UI thread: another process answers.
    std::thread::spawn(|| {
        let word = voiceover::permission_word(permission());
        app_log::write(LogKind::Event, &format!("control of VoiceOver: {word}"));
    });
}

/// The number of the last sentence given, or of the last time one was taken back: a sentence of
/// another number is no longer to be said.
static CURRENT: AtomicU64 = AtomicU64::new(0);

/// A sentence to say while another application is in front.
struct Sentence {
    number: u64,
    text: String,
    /// The language it is in, the interface's.
    language: String,
    /// VoiceOver's process, if it runs.
    voiceover: Option<i32>,
    /// Told on the UI thread which voice said it, or why none did.
    tell: Box<dyn FnOnce(Result<String, Unsaid>) + Send>,
}

impl Sentence {
    fn is_current(&self) -> bool {
        CURRENT.load(Ordering::Acquire) == self.number
    }
}

/// Has VoiceOver say `text`, a sentence in `language`, or else a system voice, once, while another
/// application is in front, then tells how. It takes the place of the one before, if that one is
/// still to be said. Called on the UI thread, which waits for neither.
pub fn say_behind_another_application(
    text: &str,
    language: &str,
    tell: impl FnOnce(Result<String, Unsaid>) + Send + 'static,
) -> bool {
    /// One thread for all, so that two sentences stay in their order.
    static SAY: OnceLock<Sender<Sentence>> = OnceLock::new();
    let say = SAY.get_or_init(|| {
        let (say, to_say) = channel();
        std::thread::spawn(move || {
            for sentence in to_say {
                with_a_pool(|| say_now(sentence));
            }
        });
        say
    });
    let sentence = Sentence {
        number: CURRENT.fetch_add(1, Ordering::AcqRel) + 1,
        text: text.to_string(),
        language: language.to_string(),
        voiceover: voiceover_process(),
        tell: Box::new(tell),
    };
    say.send(sentence).is_ok()
}

/// Takes back the sentence still to be said, and stops a system voice that is saying it. On the UI
/// thread.
pub fn withdraw_what_is_behind() {
    CURRENT.fetch_add(1, Ordering::AcqRel);
    stop_the_system_voice();
}

fn say_now(sentence: Sentence) {
    let said = voiceover::say(
        || sentence.is_current(),
        permission,
        || {
            let process = sentence.voiceover.ok_or(NOT_RUNNING);
            let obeyed = process.and_then(|process| output(process, &sentence.text));
            obeyed.err().unwrap_or(DONE)
        },
    );
    app_log::write(
        LogKind::Event,
        &format!("behind another application: {said:?}"),
    );
    let said = Box::into_raw(Box::new((sentence, said)));
    // SAFETY: `conclude` takes the box back, once, on the main thread.
    unsafe { dispatch_async_f(&raw const _dispatch_main_q, said.cast(), conclude) };
}

/// On the main thread: has a system voice say what was left to it, and tells how the sentence went.
unsafe extern "C" fn conclude(said: *mut c_void) {
    // SAFETY: the box `say_now` gave, once.
    let (sentence, said) = *unsafe { Box::from_raw(said.cast::<(Sentence, Said)>()) };
    let said = match said {
        Said::ByVoiceOver => Ok("VoiceOver".to_string()),
        Said::PerhapsByVoiceOver => Err(Unsaid::Unanswered),
        Said::LeftToTheSystemVoice(_) if sentence.is_current() => {
            say_by_the_system(&sentence.text, &sentence.language)
        }
        Said::LeftToTheSystemVoice(_) | Said::Superseded => Err(Unsaid::Superseded),
    };
    (sentence.tell)(said);
}

thread_local! {
    /// The main thread's AVSpeechSynthesizer, kept for the life of the process: released, it stops
    /// speaking. Null until a system voice is first needed.
    static SYNTHESIZER: Cell<Id> = const { Cell::new(std::ptr::null_mut()) };
}

fn stop_the_system_voice() {
    const IMMEDIATELY: isize = 0;
    let synthesizer = SYNTHESIZER.get();
    if !synthesizer.is_null() {
        // SAFETY: AVFoundation's documented method, on the main thread.
        unsafe { send1::<isize, bool>(synthesizer, c"stopSpeakingAtBoundary:", IMMEDIATELY) };
    }
}

/// Gives `text`, a sentence in `language`, to a system voice; gives its name in the log.
fn say_by_the_system(text: &str, language: &str) -> Result<String, Unsaid> {
    // SAFETY: AVFoundation's documented classes and methods, on the main thread.
    unsafe {
        if SYNTHESIZER.get().is_null() {
            SYNTHESIZER.set(send(class(c"AVSpeechSynthesizer"), c"new"));
        }
        let synthesizer = SYNTHESIZER.get();
        let utterance: Id = send1(
            class(c"AVSpeechUtterance"),
            c"speechUtteranceWithString:",
            ns_string(text),
        );
        if synthesizer.is_null() || utterance.is_null() {
            return Err(Unsaid::Failed("no system voice".to_string()));
        }
        // The default voice speaks the system's language, which may not be the interface's.
        let voices = class(c"AVSpeechSynthesisVoice");
        let system = cf_string(send::<Id>(voices, c"currentLanguageCode")).unwrap_or_default();
        if primary(&system) != primary(language) {
            let tag = language.replace('_', "-");
            let voice: Id = send1(voices, c"voiceWithLanguage:", ns_string(&tag));
            if voice.is_null() {
                app_log::write(
                    LogKind::Event,
                    &format!("no system voice speaks {tag}: the default one, {system}"),
                );
            } else {
                send1::<Id, ()>(utterance, c"setVoice:", voice);
            }
        }
        send1::<Id, ()>(synthesizer, c"speakUtterance:", utterance);
    }
    Ok("system voice".to_string())
}

/// The language of a tag, without its region: `fr` of `fr-FR`.
fn primary(tag: &str) -> &str {
    tag.split(['-', '_']).next().unwrap_or_default()
}
