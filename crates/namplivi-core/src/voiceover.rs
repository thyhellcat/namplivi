//! What says a sentence to a VoiceOver user while another application is in front: there VoiceOver
//! ignores an application's accessibility announcements, and takes only its AppleScript command
//! `output`. macOS asks the user's permission to send it, and VoiceOver obeys it only where the user
//! allows it to be controlled with AppleScript, a setting of its own.

use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// What macOS answers on the permission to control VoiceOver, and VoiceOver on its command.
pub type Status = i32;

/// macOS allows it, or VoiceOver took the command.
pub const DONE: Status = 0;
/// `errAEEventNotPermitted`: the user refused.
pub const REFUSED: Status = -1743;
/// `errAEEventWouldRequireUserConsent`: the user has not answered yet, as far as macOS says in time.
pub const NOT_ANSWERED: Status = -1744;
/// `errAETimeout`: no answer came in time, and the sentence may be on its way.
pub const NO_ANSWER_IN_TIME: Status = -1712;
/// `procNotFound`: VoiceOver does not run.
pub const NOT_RUNNING: Status = -600;

/// How a sentence was said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    ByVoiceOver,
    /// Given to VoiceOver, which did not answer: another voice could say it a second time.
    PerhapsByVoiceOver,
    /// VoiceOver did not get it or did not take it, for this reason: a system voice is to say it.
    LeftToTheSystemVoice(Status),
    /// By nobody: a newer sentence, or Namplivi back in front, made it untrue.
    Superseded,
}

/// Why a sentence was not said, or may not have been.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unsaid {
    Superseded,
    /// VoiceOver has it, and did not answer in time.
    Unanswered,
    Failed(String),
}

/// Has VoiceOver say a sentence, once: `permission` reads the permission without asking the user,
/// `output` sends the command and gives VoiceOver's answer. Nothing is sent without the permission:
/// VoiceOver may obey a command the user refused, measured on a Mac whose system protection is off.
/// Either may take seconds, during which the sentence may become untrue: nothing more is tried once
/// `is_current` is false.
pub fn say(
    is_current: impl Fn() -> bool,
    permission: impl FnOnce() -> Status,
    output: impl FnOnce() -> Status,
) -> Said {
    if !is_current() {
        return Said::Superseded;
    }
    let mut status = permission();
    if status == DONE && is_current() {
        status = match output() {
            DONE => return Said::ByVoiceOver,
            NO_ANSWER_IN_TIME => return Said::PerhapsByVoiceOver,
            refused => refused,
        };
    }
    if is_current() {
        Said::LeftToTheSystemVoice(status)
    } else {
        Said::Superseded
    }
}

/// The permission, read on a thread of its own: macOS gives no answer while its question to the user
/// is open, nor while VoiceOver hangs, measured. One read at a time: another that comes meanwhile
/// waits for the same answer, so that no press leaves a thread waiting.
#[derive(Clone, Default)]
pub struct Permission(Arc<(Mutex<Read>, Condvar)>);

#[derive(Default)]
struct Read {
    /// When the read under way began.
    began: Option<Instant>,
    /// The last read's answer, none while one is under way.
    answer: Option<Status>,
}

impl Permission {
    /// What `read` gives, or [`NOT_ANSWERED`] once the read under way has lasted `within`.
    pub fn read(&self, within: Duration, read: impl FnOnce() -> Status + Send + 'static) -> Status {
        let (state, ended) = &*self.0;
        let mut now = state.lock().unwrap_or_else(|p| p.into_inner());
        let began = now.began.unwrap_or_else(|| {
            let began = Instant::now();
            *now = Read {
                began: Some(began),
                answer: None,
            };
            let shared = self.0.clone();
            std::thread::spawn(move || {
                let answer = read();
                let (state, ended) = &*shared;
                *state.lock().unwrap_or_else(|p| p.into_inner()) = Read {
                    began: None,
                    answer: Some(answer),
                };
                ended.notify_all();
            });
            began
        });
        let left = within.saturating_sub(began.elapsed());
        let (now, _) = ended
            .wait_timeout_while(now, left, |now| now.began == Some(began))
            .unwrap_or_else(|p| p.into_inner());
        now.answer.unwrap_or(NOT_ANSWERED)
    }
}

/// The log's words for a permission.
pub fn permission_word(status: Status) -> String {
    match status {
        DONE => "allowed".to_string(),
        REFUSED => "refused".to_string(),
        NOT_ANSWERED => "not answered yet".to_string(),
        other => format!("unknown ({other})"),
    }
}

/// Why Namplivi asks to control VoiceOver, which macOS shows in its own question.
pub fn reason_to_control() -> String {
    crate::text::t(
        "Namplivi uses VoiceOver to tell you its announcements, even when another application is in front.",
    )
}

/// Why Namplivi asks for the microphone, which macOS shows in its own question.
pub fn reason_to_listen() -> String {
    crate::text::t("Namplivi plays your guitar through its chain: it needs the audio input.")
}

/// The `InfoPlist.strings` of the application's bundle, in the language of the interface: every text
/// of its own that macOS shows for Namplivi.
pub fn bundle_texts() -> String {
    let quoted = |text: String| text.replace('\\', r"\\").replace('"', r#"\""#);
    format!(
        "\"NSAppleEventsUsageDescription\" = \"{}\";\n\"NSMicrophoneUsageDescription\" = \"{}\";\n",
        quoted(reason_to_control()),
        quoted(reason_to_listen())
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::with_locale;

    #[test]
    fn a_sentence_voiceover_takes_is_said_by_no_other_voice() {
        assert_eq!(say(|| true, || DONE, || DONE), Said::ByVoiceOver);
        assert_eq!(
            say(|| true, || DONE, || NO_ANSWER_IN_TIME),
            Said::PerhapsByVoiceOver,
            "it may still be said"
        );
    }

    #[test]
    fn without_the_permission_nothing_is_sent_and_the_system_voice_says_it() {
        for status in [REFUSED, NOT_ANSWERED, NOT_RUNNING] {
            let unsent = || panic!("sent without the permission");
            let said = say(|| true, || status, unsent);
            assert_eq!(said, Said::LeftToTheSystemVoice(status));
        }
    }

    #[test]
    fn a_command_voiceover_does_not_obey_is_left_to_the_system_voice() {
        // errAEEventNotHandled, its answer while its AppleScript setting is off, measured.
        assert_eq!(
            say(|| true, || DONE, || -1708),
            Said::LeftToTheSystemVoice(-1708)
        );
    }

    #[test]
    fn a_sentence_made_untrue_while_it_waits_is_said_by_nobody() {
        let current = std::cell::Cell::new(true);
        let is_current = || current.get();
        let outdated = |status| {
            current.set(false);
            status
        };
        let unsent = || panic!("sent though superseded");
        assert_eq!(say(is_current, || outdated(DONE), unsent), Said::Superseded);
        let unread = || panic!("read though superseded");
        assert_eq!(say(is_current, unread, unsent), Said::Superseded);
        current.set(true);
        let refused = say(is_current, || outdated(REFUSED), unsent);
        assert_eq!(refused, Said::Superseded);
        current.set(true);
        let disobeyed = say(is_current, || DONE, || outdated(-1708));
        assert_eq!(disobeyed, Said::Superseded);
    }

    #[test]
    fn while_the_question_is_open_one_read_waits_and_no_other_begins() {
        const LONG: Duration = Duration::from_secs(60);
        let permission = Permission::default();
        let (user, answer) = std::sync::mpsc::channel();
        let open = permission.read(Duration::ZERO, move || answer.recv().expect("an answer"));
        assert_eq!(open, NOT_ANSWERED);
        let again = permission.read(Duration::ZERO, || panic!("a second read"));
        assert_eq!(again, NOT_ANSWERED);
        user.send(REFUSED).expect("the read under way");
        // Given by the read under way, or by a new one once it has ended.
        assert_eq!(permission.read(LONG, || REFUSED), REFUSED);
        assert_eq!(permission.read(LONG, || DONE), DONE);
    }

    #[test]
    fn the_questions_of_macos_give_their_reasons_in_the_language() {
        assert_eq!(
            with_locale("fr", bundle_texts),
            "\"NSAppleEventsUsageDescription\" = \"Namplivi utilise VoiceOver pour vous dire ses annonces, même quand une autre application est au premier plan.\";\n\
             \"NSMicrophoneUsageDescription\" = \"Namplivi fait passer votre guitare dans sa chaîne : il a besoin de l’entrée audio.\";\n"
        );
    }
}
