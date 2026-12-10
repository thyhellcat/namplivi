//! The tuner: its settings, kept in the settings file, and what it shows and says. The engine
//! detects the pitch, locks the nearest note and plays the reference tone (`engine/tuner.h`); the
//! application runs it while its dialog is open, sends it these settings, and says each note
//! locked.
//!
//! Its numbers and its waveform are described once, in [`parameters::TUNER`]: bounds, default,
//! unit and steps. The engine receives them already within their bounds.

use crate::parameters::{
    self, Descriptor, Kind, TUNER_BASE, TUNER_HOLD, TUNER_OCTAVE_ONE, TUNER_OCTAVE_TWO,
    TUNER_REFERENCE, TUNER_THRESHOLD, TUNER_TONE, TUNER_WAVE,
};
use crate::settings::Settings;
use crate::text::{fill, t};

/// The tuner's settings. By default each note is said with its deviation, and the guitar is heard
/// dry under the reference tone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TunerSettings {
    /// Each new note locked is said.
    pub say_notes: bool,
    /// What is said of a note holds its deviation, not its name alone.
    pub say_deviation: bool,
    /// The chain is heard under the reference tone; otherwise the guitar dry.
    pub hear_chain: bool,
    /// The values of [`parameters::TUNER`], in its order.
    values: [f64; 8],
}

impl Default for TunerSettings {
    fn default() -> Self {
        let mut values = [0.0; 8];
        for (value, descriptor) in values.iter_mut().zip(&parameters::TUNER) {
            *value = descriptor.default;
        }
        TunerSettings {
            say_notes: true,
            say_deviation: true,
            hear_chain: false,
            values,
        }
    }
}

const SAY_NOTES: &str = "tuner.say.notes";
const SAY_DEVIATION: &str = "tuner.say.deviation";
const HEAR_CHAIN: &str = "tuner.hear.chain";

/// `value` brought within `descriptor`: its nearest bound, a whole number when it takes whole
/// numbers, its default when it is not a number or not one of its list.
pub fn within(descriptor: &Descriptor, value: f64) -> f64 {
    match descriptor.kind {
        _ if !value.is_finite() => descriptor.default,
        Kind::Boolean | Kind::Choice(_) if !descriptor.is_valid(value) => descriptor.default,
        Kind::Whole => value.round().clamp(descriptor.minimum, descriptor.maximum),
        _ => value.clamp(descriptor.minimum, descriptor.maximum),
    }
}

impl TunerSettings {
    /// The value of the setting `descriptor`, one of [`parameters::TUNER`].
    pub fn value(&self, descriptor: &Descriptor) -> f64 {
        self.values[index(descriptor.id)]
    }

    /// Sets the setting `descriptor` to `value`, brought within its bounds.
    pub fn set(&mut self, descriptor: &Descriptor, value: f64) {
        self.values[index(descriptor.id)] = within(descriptor, value);
    }

    fn get(&self, id: &str) -> f64 {
        self.values[index(id)]
    }

    /// The tone's waveform, in the engine's numbering.
    pub fn wave(&self) -> u32 {
        self.get(TUNER_WAVE) as u32
    }

    pub fn reference_hz(&self) -> f64 {
        self.get(TUNER_REFERENCE)
    }

    pub fn threshold_cents(&self) -> f64 {
        self.get(TUNER_THRESHOLD)
    }

    pub fn hold_ms(&self) -> f64 {
        self.get(TUNER_HOLD)
    }

    pub fn tone_db(&self) -> f64 {
        self.get(TUNER_TONE)
    }

    pub fn base_db(&self) -> f64 {
        self.get(TUNER_BASE)
    }

    pub fn octave_one_db(&self) -> f64 {
        self.get(TUNER_OCTAVE_ONE)
    }

    pub fn octave_two_db(&self) -> f64 {
        self.get(TUNER_OCTAVE_TWO)
    }

    /// The settings as `settings` keeps them: a value missing or unreadable takes its default, one
    /// out of its bounds its nearest bound.
    pub fn read(settings: &Settings) -> TunerSettings {
        let defaults = TunerSettings::default();
        let flag = |key: &str, default: bool| match settings.value(key) {
            Some("on") => true,
            Some("off") => false,
            _ => default,
        };
        let mut read = TunerSettings {
            say_notes: flag(SAY_NOTES, defaults.say_notes),
            say_deviation: flag(SAY_DEVIATION, defaults.say_deviation),
            hear_chain: flag(HEAR_CHAIN, defaults.hear_chain),
            ..defaults
        };
        for descriptor in &parameters::TUNER {
            if let Some(value) = settings
                .value(descriptor.id)
                .and_then(|v| v.parse::<f64>().ok())
            {
                read.set(descriptor, value);
            }
        }
        read
    }

    pub fn write(&self, settings: &mut Settings) {
        let word = |on: bool| if on { "on" } else { "off" };
        settings.set_value(SAY_NOTES, word(self.say_notes));
        settings.set_value(SAY_DEVIATION, word(self.say_deviation));
        settings.set_value(HEAR_CHAIN, word(self.hear_chain));
        for descriptor in &parameters::TUNER {
            settings.set_value(descriptor.id, &format!("{}", self.value(descriptor)));
        }
    }
}

fn index(id: &str) -> usize {
    parameters::TUNER
        .iter()
        .position(|d| d.id == id)
        .expect("a setting of the tuner")
}

/// The tuner's setting `id`.
pub fn descriptor(id: &str) -> &'static Descriptor {
    &parameters::TUNER[index(id)]
}

/// What F1 says of a number or of the waveform in the tuner's dialog: what it is for, its name,
/// then its keys, its steps, its limits and its default.
pub fn setting_help(descriptor: &Descriptor) -> String {
    let keys = match descriptor.kind {
        Kind::Continuous | Kind::Whole => fill(
            &t(
                "Up and Down change the value by {0}; Page Up and Page Down by {1}. The limits go from {2} to {3}, {4} by default. Type an exact value, the unit optional, then Enter or Tab. A value is applied as soon as it is accepted.",
            ),
            &[
                &descriptor.format(descriptor.fine),
                &descriptor.format(descriptor.coarse),
                &descriptor.format(descriptor.minimum),
                &descriptor.format(descriptor.maximum),
                &descriptor.format(descriptor.default),
            ],
        ),
        _ => fill(
            &t("Up and Down choose a value, {0} by default; it is applied at once."),
            &[&descriptor.choice_label(descriptor.default)],
        ),
    };
    // No tuner setting names a chord in its purpose: the platform changes nothing there.
    format!(
        "{} {}. {keys}",
        descriptor.purpose(crate::platform::Platform::Windows),
        descriptor.label()
    )
}

/// What the tuner last heard: the note locked, a MIDI number, and how far the input is from it, in
/// cents, above it when positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub note: i32,
    pub cents: f64,
}

/// A MIDI note's name as it is shown and said: its name in the language, then its octave, middle
/// C being C 4.
pub fn note_name(note: i32) -> String {
    let name = match note.rem_euclid(12) {
        // TRANSLATORS: The twelve notes, as the tuner names them: C is do, B is si (H in German).
        // Write each as the musicians of the language name it.
        0 => t("C"),
        1 => t("C sharp"),
        2 => t("D"),
        3 => t("D sharp"),
        4 => t("E"),
        5 => t("F"),
        6 => t("F sharp"),
        7 => t("G"),
        8 => t("G sharp"),
        9 => t("A"),
        10 => t("A sharp"),
        _ => t("B"),
    };
    format!("{name} {}", note.div_euclid(12) - 1)
}

/// What the tuner shows of `reading`, and says when `with_deviation`: the note, then how far the
/// input is from it in whole cents and in which direction, or that it is in tune: closer than
/// `threshold_cents`.
pub fn reading_text(
    reading: Option<Reading>,
    threshold_cents: f64,
    with_deviation: bool,
) -> String {
    let Some(reading) = reading else {
        return t("No note heard yet");
    };
    let note = note_name(reading.note);
    if !with_deviation {
        return note;
    }
    if reading.cents.abs() < threshold_cents {
        // TRANSLATORS: {0} is a note, such as A 2, which the guitar plays in tune.
        return fill(&t("{0}, in tune"), &[&note]);
    }
    let cents = reading.cents.abs().round().max(1.0);
    let template = match (reading.cents > 0.0, cents == 1.0) {
        // TRANSLATORS: {0} is a note, such as A 2; the guitar plays it 1 cent too high.
        (true, true) => t("{0}, 1 cent sharp"),
        // TRANSLATORS: {0} is a note, such as A 2; the guitar plays it {1} cents too high.
        (true, false) => t("{0}, {1} cents sharp"),
        // TRANSLATORS: {0} is a note, such as A 2; the guitar plays it 1 cent too low.
        (false, true) => t("{0}, 1 cent flat"),
        // TRANSLATORS: {0} is a note, such as A 2; the guitar plays it {1} cents too low.
        (false, false) => t("{0}, {1} cents flat"),
    };
    fill(&template, &[&note, &format!("{cents}")])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::with_locale;

    fn reading(note: i32, cents: f64) -> Option<Reading> {
        Some(Reading { note, cents })
    }

    #[test]
    fn each_tuner_setting_has_the_bounds_default_unit_and_steps_decided() {
        with_locale("en", || {
            let numbers: Vec<String> = parameters::TUNER
                .iter()
                .filter(|d| matches!(d.kind, Kind::Continuous | Kind::Whole))
                .map(|d| {
                    format!(
                        "{}: {} to {}, {}; steps {} and {}",
                        d.label(),
                        d.format(d.minimum),
                        d.format(d.maximum),
                        d.format(d.default),
                        d.format(d.fine),
                        d.format(d.coarse),
                    )
                })
                .collect();
            assert_eq!(
                numbers,
                [
                    "Reference pitch of A4, hertz: 400 Hz to 480 Hz, 440 Hz; steps 0.1 Hz and 1 Hz",
                    "In-tune threshold, cents: 1 cents to 10 cents, 1 cents; steps 0.1 cents and 1 cents",
                    "Note hold, milliseconds: 50 ms to 500 ms, 100 ms; steps 10 ms and 50 ms",
                    "Reference tone volume, decibels: -60 dB to 6 dB, -6 dB; steps 0.5 dB and 3 dB",
                    "Base note volume, decibels: -60 dB to 0 dB, -12 dB; steps 0.5 dB and 3 dB",
                    "First octave volume, decibels: -60 dB to 0 dB, -8 dB; steps 0.5 dB and 3 dB",
                    "Second octave volume, decibels: -60 dB to 0 dB, -6 dB; steps 0.5 dB and 3 dB",
                ]
            );
            assert!(matches!(descriptor(TUNER_HOLD).kind, Kind::Whole));
            let wave = descriptor(TUNER_WAVE);
            let Kind::Choice(values) = wave.kind else {
                panic!("the waveform is a choice")
            };
            let names: Vec<String> = values.iter().map(|v| wave.choice_label(*v)).collect();
            assert_eq!(names, ["Square", "Sawtooth", "Sine", "Triangle"]);
            assert_eq!(wave.choice_label(wave.default), "Sawtooth");
            assert_eq!(wave.label(), "Waveform");
        });
    }

    #[test]
    fn the_defaults_say_notes_and_deviation_and_play_the_guitar_dry() {
        let read = TunerSettings::read(&Settings::default());
        assert_eq!(read, TunerSettings::default());
        assert!(read.say_notes);
        assert!(read.say_deviation);
        assert!(!read.hear_chain);
        assert_eq!(read.wave(), 1, "sawtooth");
        assert_eq!(
            [
                read.reference_hz(),
                read.threshold_cents(),
                read.hold_ms(),
                read.tone_db(),
                read.base_db(),
                read.octave_one_db(),
                read.octave_two_db()
            ],
            [440.0, 1.0, 100.0, -6.0, -12.0, -8.0, -6.0]
        );
    }

    #[test]
    fn the_settings_are_written_and_read_back() {
        let mut chosen = TunerSettings {
            say_notes: false,
            say_deviation: false,
            hear_chain: true,
            ..TunerSettings::default()
        };
        chosen.set(descriptor(TUNER_WAVE), 2.0);
        chosen.set(descriptor(TUNER_REFERENCE), 432.5);
        chosen.set(descriptor(TUNER_THRESHOLD), 3.5);
        chosen.set(descriptor(TUNER_HOLD), 250.0);
        chosen.set(descriptor(TUNER_OCTAVE_ONE), -10.5);
        let mut settings = Settings::default();
        chosen.write(&mut settings);
        assert_eq!(settings.value("tuner.say.notes"), Some("off"));
        assert_eq!(settings.value("tuner.hear.chain"), Some("on"));
        assert_eq!(settings.value("tuner.reference.hz"), Some("432.5"));
        assert_eq!(TunerSettings::read(&settings), chosen);
    }

    #[test]
    fn values_out_of_bounds_or_unreadable_are_brought_back() {
        let settings = Settings::parse(
            "tuner.reference.hz=1000\ntuner.tone.db=-500\ntuner.threshold.cents=25\ntuner.wave=7\ntuner.say.notes=maybe\ntuner.hold.ms=123.4\ntuner.base.db=soon\n",
        );
        let read = TunerSettings::read(&settings);
        assert_eq!(read.reference_hz(), 480.0);
        assert_eq!(read.tone_db(), -60.0);
        assert_eq!(read.threshold_cents(), 10.0);
        assert_eq!(read.hold_ms(), 123.0);
        assert_eq!(read.base_db(), -12.0);
        assert_eq!(read.wave(), 1);
        assert!(read.say_notes);
    }

    #[test]
    fn the_note_and_its_deviation_are_shown_with_their_direction_in_english() {
        with_locale("en", || {
            let text = |note, cents, threshold, deviation| {
                reading_text(reading(note, cents), threshold, deviation)
            };
            assert_eq!(text(45, 4.2, 1.0, true), "A 2, 4 cents sharp");
            assert_eq!(text(45, -3.6, 1.0, true), "A 2, 4 cents flat");
            assert_eq!(text(40, 1.3, 1.0, true), "E 2, 1 cent sharp");
            assert_eq!(text(40, -1.0, 1.0, true), "E 2, 1 cent flat");
            assert_eq!(text(40, 0.6, 1.0, true), "E 2, in tune");
            assert_eq!(text(40, -4.0, 5.0, true), "E 2, in tune");
            assert_eq!(text(61, 12.0, 1.0, true), "C sharp 4, 12 cents sharp");
            assert_eq!(text(45, 4.2, 1.0, false), "A 2");
            assert_eq!(reading_text(None, 1.0, true), "No note heard yet");
        });
    }

    #[test]
    fn the_note_and_its_deviation_are_shown_with_their_direction_in_french() {
        with_locale("fr", || {
            let text = |note, cents, threshold, deviation| {
                reading_text(reading(note, cents), threshold, deviation)
            };
            assert_eq!(text(45, 4.2, 1.0, true), "La 2, 4 cents trop haut");
            assert_eq!(text(45, -3.6, 1.0, true), "La 2, 4 cents trop bas");
            assert_eq!(text(40, 1.3, 1.0, true), "Mi 2, 1 cent trop haut");
            assert_eq!(text(40, -1.0, 1.0, true), "Mi 2, 1 cent trop bas");
            assert_eq!(text(40, 0.2, 1.0, true), "Mi 2, juste");
            assert_eq!(text(66, -20.0, 1.0, true), "Fa dièse 4, 20 cents trop bas");
            assert_eq!(text(47, 4.2, 1.0, false), "Si 2");
            assert_eq!(
                reading_text(None, 1.0, true),
                "Aucune note entendue pour l’instant"
            );
        });
    }

    #[test]
    fn notes_are_named_with_their_octave_middle_c_being_c_4() {
        with_locale("en", || {
            assert_eq!(note_name(69), "A 4");
            assert_eq!(note_name(60), "C 4");
            assert_eq!(note_name(40), "E 2");
            assert_eq!(note_name(11), "B -1");
        });
    }

    #[test]
    fn a_tuner_settings_help_comes_from_its_description() {
        with_locale("en", || {
            assert_eq!(
                setting_help(descriptor(TUNER_REFERENCE)),
                "Sets the frequency of A4 that the tuner counts the notes from. Reference pitch of A4, hertz. Up and Down change the value by 0.1 Hz; Page Up and Page Down by 1 Hz. The limits go from 400 Hz to 480 Hz, 440 Hz by default. Type an exact value, the unit optional, then Enter or Tab. A value is applied as soon as it is accepted."
            );
            let wave = setting_help(descriptor(TUNER_WAVE));
            assert!(
                wave.ends_with(
                    "Waveform. Up and Down choose a value, Sawtooth by default; it is applied at once."
                ),
                "{wave}"
            );
        });
        with_locale("fr", || {
            assert!(
                setting_help(descriptor(TUNER_REFERENCE)).contains("0,1 Hz"),
                "the decimal separator of the language"
            );
        });
    }
}
