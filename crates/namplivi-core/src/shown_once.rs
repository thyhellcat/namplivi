//! What the application shows by itself only once, the first time it is wanted, and keeps in the
//! settings file once shown, so that no later run shows it again.

use crate::settings::Settings;

/// A thing shown once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Once {
    /// The help window over the tuner's dialog, the tuner's explanation first, at its first opening.
    TunerExplanation,
    /// The welcome message, at a first launch.
    Welcome,
}

impl Once {
    /// Its line in the settings file. A key, once written by a release, never changes: a renamed
    /// one would show the thing again to everyone who has seen it.
    fn key(self) -> &'static str {
        match self {
            Once::TunerExplanation => "shown.tuner.explanation",
            Once::Welcome => "shown.welcome",
        }
    }
}

const SHOWN: &str = "yes";

/// Whether `once` is still to be shown: `settings` do not say it was.
pub fn is_due(settings: &Settings, once: Once) -> bool {
    settings.value(once.key()) != Some(SHOWN)
}

/// Keeps in `settings` that `once` was shown.
pub fn mark_shown(settings: &mut Settings, once: Once) {
    settings.set_value(once.key(), SHOWN);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tuner_explanation_is_due_once_and_stays_shown_after_a_restart() {
        due_once(Once::TunerExplanation, "shown.tuner.explanation=yes");
    }

    #[test]
    fn the_welcome_message_is_due_once_and_stays_shown_after_a_restart() {
        due_once(Once::Welcome, "shown.welcome=yes");
    }

    fn due_once(once: Once, written: &str) {
        let mut settings = Settings::parse("language=fr\n");
        assert!(is_due(&settings, once));
        mark_shown(&mut settings, once);
        assert!(!is_due(&settings, once));
        // What the next run reads: the settings file as this one writes it.
        let text = settings.to_text();
        assert!(!is_due(&Settings::parse(&text), once));
        assert!(text.lines().any(|line| line == written), "{text}");
    }
}
