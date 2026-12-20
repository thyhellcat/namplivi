//! What is checked before a start of the sound the user asks for, on macOS: that the user gave
//! Namplivi the access to the audio input, which macOS otherwise opens all the same and fills with
//! silence, and that the sound does not go from the computer's speakers to its microphone.

use crate::settings::Settings;
use crate::text::t;

/// What the user answered macOS, which asks once, the first time an input opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputAccess {
    NotAsked,
    Allowed,
    Refused,
}

/// The page of macOS's settings that lists the applications given the access to the input.
pub const ACCESS_SETTINGS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone";

/// Said in place of a start, the access refused.
pub fn refused_text() -> String {
    t(
        "macOS does not let Namplivi use the audio input: your guitar cannot be heard. Allow Namplivi in the privacy settings, then start the sound again.",
    )
}

/// The button that opens [`ACCESS_SETTINGS`].
pub fn open_settings_label() -> String {
    t("Open settings")
}

/// What Core Audio says of a device: what a loud feedback between two of them is judged from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceFacts {
    /// Part of the computer itself.
    pub built_in: bool,
    /// Plugged in by a bus that audio interfaces use: neither wireless, nor a screen, nor a
    /// program's own.
    pub external: bool,
    /// Which of its ports the device takes the sound from or plays it on, by Core Audio's code. The
    /// one device of a computer is its speakers or the headphones in its socket, by this code
    /// alone. `None` when it says nothing.
    pub source: Option<[u8; 4]>,
}

/// Core Audio's codes of the microphone and of the speakers inside the computer.
pub const INTERNAL_MICROPHONE: [u8; 4] = *b"imic";
pub const INTERNAL_SPEAKERS: [u8; 4] = *b"ispk";

/// Whether the sound, played by the computer's own speakers, comes back in by its own microphone.
/// Headphones, an interface and a device that says nothing of its port are not doubted.
pub fn feedback_is_likely(input: DeviceFacts, output: DeviceFacts) -> bool {
    input.built_in
        && output.built_in
        && input.source == Some(INTERNAL_MICROPHONE)
        && output.source == Some(INTERNAL_SPEAKERS)
}

/// Asked before a start that [`feedback_is_likely`] on.
pub fn feedback_question() -> String {
    t(
        "The computer's microphone and speakers are chosen together: a loud feedback is likely. Start anyway?",
    )
}

/// The question's check box.
pub fn never_ask_label() -> String {
    t("Do not ask again for these two devices")
}

/// The settings' keys of the two devices the question is no longer asked for.
const ACCEPTED_INPUT: &str = "audio_feedback_accepted_input";
const ACCEPTED_OUTPUT: &str = "audio_feedback_accepted_output";

/// Whether the user no longer wants the question for this input and this output, by their names.
pub fn feedback_is_accepted(settings: &Settings, input: &str, output: &str) -> bool {
    settings.value(ACCEPTED_INPUT) == Some(input) && settings.value(ACCEPTED_OUTPUT) == Some(output)
}

/// Keeps that the question is no longer wanted for these two devices, in place of any other two: a
/// computer has one microphone and one set of speakers of its own.
pub fn accept_feedback(settings: &mut Settings, input: &str, output: &str) {
    settings.set_value(ACCEPTED_INPUT, input);
    settings.set_value(ACCEPTED_OUTPUT, output);
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn facts(built_in: bool, source: Option<[u8; 4]>) -> DeviceFacts {
        DeviceFacts {
            built_in,
            external: !built_in,
            source,
        }
    }
    /// A MacBook's, as Core Audio gave them.
    const MICROPHONE: DeviceFacts = facts(true, Some(*b"imic"));
    const SPEAKERS: DeviceFacts = facts(true, Some(*b"ispk"));

    #[test]
    fn the_computers_microphone_and_speakers_together_are_doubted_and_no_other_pair() {
        assert!(feedback_is_likely(MICROPHONE, SPEAKERS));
        let headphones = facts(true, Some(*b"hdpn"));
        let headset_microphone = facts(true, Some(*b"emic"));
        let interface = facts(false, None);
        for (input, output) in [
            (MICROPHONE, headphones),
            (MICROPHONE, interface),
            (headset_microphone, SPEAKERS),
            (interface, SPEAKERS),
            (interface, interface),
            (MICROPHONE, facts(true, None)),
            (facts(true, None), SPEAKERS),
            // A display's or a telephone's own code, outside the computer.
            (facts(false, Some(*b"imic")), SPEAKERS),
            (MICROPHONE, facts(false, Some(*b"ispk"))),
        ] {
            assert!(!feedback_is_likely(input, output), "{input:?} {output:?}");
        }
    }

    #[test]
    fn the_question_is_dropped_for_the_two_devices_it_was_asked_for_alone() {
        let mut settings = Settings::default();
        assert!(!feedback_is_accepted(&settings, "Microphone", "Speakers"));
        accept_feedback(&mut settings, "Microphone", "Speakers");
        assert!(feedback_is_accepted(&settings, "Microphone", "Speakers"));
        assert!(!feedback_is_accepted(&settings, "Microphone", "Other"));
        assert!(!feedback_is_accepted(&settings, "Other", "Speakers"));
    }

    #[test]
    fn the_refusal_and_the_question_read_in_french_as_worded() {
        crate::text::with_locale("fr", || {
            assert_eq!(
                refused_text(),
                "macOS refuse à Namplivi l’accès à l’entrée audio : votre guitare ne peut pas être entendue. Autorisez Namplivi dans les réglages de confidentialité, puis redémarrez le son."
            );
            assert_eq!(open_settings_label(), "Ouvrir les réglages");
            assert_eq!(
                feedback_question(),
                "Le micro et les haut-parleurs de l’ordinateur sont choisis ensemble : un larsen fort est probable. Démarrer quand même ?"
            );
            assert_eq!(
                never_ask_label(),
                "Ne plus demander pour ces deux périphériques"
            );
        });
    }
}
