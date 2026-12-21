//! What stands between the user's wish to hear the sound and its start, on macOS
//! (`namplivi_core::audio::start`): the access to the audio input, refused, and the loud feedback
//! of the computer's microphone and speakers.

use namplivi_core::audio::start::{self, InputAccess};

use super::*;
use crate::platform::{AlertAnswer, AlertButton};

impl MainWindow {
    /// Runs `start`, which opens the audio input, once macOS knows the user's answer about it: now,
    /// or, where it has never asked, when the user answers the question it asks here. The window goes
    /// on answering meanwhile, and the emergency mute pressed before the answer gives `start` up.
    pub(super) fn once_input_access_is_known(
        &self,
        start: impl FnOnce(&MainWindow) + Send + 'static,
    ) {
        if platform::input_access() != InputAccess::NotAsked {
            start(self);
            return;
        }
        self.start_awaits_access.set(true);
        platform::ask_for_the_input(move || {
            call_after(Box::new(move || {
                crate::with_window(|w| {
                    if w.start_awaits_access.replace(false) {
                        start(w);
                    }
                });
            }));
            wake_up_idle();
        });
    }

    /// Whether a start the user asks for with `configuration` may go on; when it may not, the user
    /// has seen why, or said so himself.
    pub(super) fn may_start(&self, configuration: &AudioConfiguration) -> bool {
        if platform::input_access() == InputAccess::Refused {
            self.show_input_refused();
            return false;
        }
        self.accepts_feedback(configuration.input(), &configuration.driver)
    }

    /// Whether the sound may go from `input` to `output`: asked when the one is likely to hear the
    /// other, unless the user no longer wants the question for these two.
    fn accepts_feedback(&self, input: &str, output: &str) -> bool {
        let likely =
            start::feedback_is_likely(platform::input_facts(input), platform::output_facts(output));
        if !likely || start::feedback_is_accepted(&self.settings.borrow(), input, output) {
            return true;
        }
        const NO: AlertButton = AlertButton::First;
        let AlertAnswer { pressed, ticked } = self.modal(|| {
            platform::alert(
                &start::feedback_question(),
                &[&plain(&t("&No")), &plain(&t("&Yes"))],
                NO,
                Some(&start::never_ask_label()),
            )
        });
        let agreed = pressed != NO;
        app_log::write(
            LogKind::Event,
            &format!("feedback likely: agreed {agreed}, never again {ticked}"),
        );
        // Refused, the box changes nothing: the next start would otherwise howl with no question.
        if agreed && ticked {
            start::accept_feedback(&mut self.settings.borrow_mut(), input, output);
            if let Err(error) = self.save_settings() {
                self.settings_not_saved(&error);
            }
        }
        agreed
    }

    fn show_input_refused(&self) {
        app_log::write(LogKind::Event, "audio not started: input access refused");
        const SETTINGS: AlertButton = AlertButton::First;
        const CANCEL: AlertButton = AlertButton::Second;
        let answer = self.modal(|| {
            platform::alert(
                &start::refused_text(),
                &[&start::open_settings_label(), &t("Cancel")],
                CANCEL,
                None,
            )
        });
        if answer.pressed == SETTINGS && !platform::open_in_browser(start::ACCESS_SETTINGS) {
            app_log::write(LogKind::Error, "the privacy settings did not open");
        }
    }
}
