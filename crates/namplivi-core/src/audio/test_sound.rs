//! The test sound of "Audio configuration…": whether it can play now, and what is said when not.

use super::{AudioConfiguration, State, Transport};
use crate::text::t;

/// Why the test sound does not play; `None` when it does. It goes through the device open, with
/// the configuration `applied`: the choices `shown` in the window must be those. That is said
/// first: applied, they are what F5 starts.
pub fn refusal(
    transport: &Transport,
    applied: &AudioConfiguration,
    shown: &AudioConfiguration,
) -> Option<String> {
    if shown != applied {
        return Some(t(
            "These choices are not applied yet. Apply them, then open this window again to play the test sound.",
        ));
    }
    match transport.state() {
        State::Running => None,
        State::Stopped | State::Stopping => {
            Some(t("The sound is stopped. Start it with F5, then try again."))
        }
        _ if transport.is_cut() => Some(t(
            "The output is muted. Bring the sound back with F5, then try again.",
        )),
        State::Starting | State::Waiting | State::Muted => Some(t(
            "The sound is not there yet. Wait for it to start, then try again.",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{Outcome, Request};
    use crate::text::with_locale;

    fn applied() -> AudioConfiguration {
        AudioConfiguration {
            driver: "Volt".into(),
            ..AudioConfiguration::default()
        }
    }

    fn said(transport: &Transport, shown: &AudioConfiguration) -> Option<String> {
        with_locale("fr", || refusal(transport, &applied(), shown))
    }

    fn starts_with(text: Option<String>, start: &str) {
        let text = text.expect("refused");
        assert!(text.starts_with(start), "{text}");
    }

    #[test]
    fn the_test_sound_plays_while_the_sound_passes_and_otherwise_says_why_not() {
        const STOPPED: &str = "Le son est arrêté.";
        const MUTED: &str = "La sortie est coupée.";
        const NOT_YET: &str = "Le son n’est pas encore là.";
        let mut transport = Transport::default();
        starts_with(said(&transport, &applied()), STOPPED);
        let Outcome { generation, .. } = transport.request(Request::Toggle, true);
        starts_with(said(&transport, &applied()), NOT_YET);
        transport.started(generation, 0);
        assert_eq!(said(&transport, &applied()), None);
        transport.request(Request::Mute, true);
        starts_with(said(&transport, &applied()), MUTED);
    }

    #[test]
    fn choices_not_applied_are_asked_to_be_applied_first() {
        let mut transport = Transport::default();
        let Outcome { generation, .. } = transport.request(Request::Toggle, true);
        transport.started(generation, 0);
        let shown = AudioConfiguration {
            output_left: 2,
            ..applied()
        };
        starts_with(
            said(&transport, &shown),
            "Ces choix ne sont pas encore appliqués.",
        );
    }
}
