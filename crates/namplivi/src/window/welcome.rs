//! The welcome message (`namplivi_core::welcome`): shown by itself once, at a first launch, after
//! "Audio configuration…" is applied or closed; at any time by its command.

use namplivi_core::shown_once::Once;
use namplivi_core::text::without_mnemonic;
use namplivi_core::welcome;

use super::*;

/// How long what was said last is left to be heard before the message opens by itself: a window
/// that opens makes NVDA drop all it has not said yet, and with it the news that the sound runs.
const HEARD_MS: u64 = 2_000;

impl MainWindow {
    /// The welcome message, over the main window; closing it gives the focus back where it was.
    pub(super) fn show_welcome(&self) {
        let body = welcome::text(&self.registry);
        let origin = self.origin();
        self.modal(|| {
            show_text(
                &self.frame,
                &without_mnemonic(&command_label(CommandId::Welcome)),
                &t("&Message text"),
                &body,
                &t("&Close"),
                TextHelp::OpensAndEnterCloses,
            )
        });
        self.restore(origin);
    }

    /// At a first launch, once "Audio configuration…" is over and the sound it starts has started
    /// or failed, and said so.
    pub(super) fn pulse_welcome(&self) {
        if !self.kept.welcomes.get() || !self.welcome_may_open() {
            return;
        }
        // Outside the pulse, whose timer does not tick while its handler shows a dialog: nothing
        // would be said over the message.
        call_after(Box::new(|| {
            crate::with_window(|w| {
                if w.welcome_may_open() && w.kept.welcomes.take() && w.shows_first(Once::Welcome) {
                    app_log::write(LogKind::Event, "first launch: the welcome message opens");
                    w.show_welcome();
                }
            });
        }));
    }

    fn welcome_may_open(&self) -> bool {
        let starting = self.audio_configuration_is_to_come()
            || self.start_awaits_access.get()
            || self.transport.borrow().state() == State::Starting;
        let speaking = self.policy.borrow().pending_count() > 0
            || self.now() < self.last_said.get() + HEARD_MS;
        let busy = !self.active.get() || self.modal_depth.get() > 0 || self.menu_open.get();
        !starting && !speaking && !busy
    }
}
