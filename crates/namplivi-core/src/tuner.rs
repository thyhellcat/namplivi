//! The tuner: its settings, kept in the settings file, and what it shows and says. The engine
//! detects the pitch, locks the nearest note, tells the notes struck and the changes of pitch, and
//! plays the reference tone (`engine/tuner.h`); the application runs it while its dialog is open,
//! sends it these settings, and says what [`Telling`] finds worth saying.
//!
//! Its numbers and its lists are described once, in [`parameters::TUNER`]: bounds, default,
//! unit and steps. The engine receives them already within their bounds.

use crate::parameters::{
    self, Descriptor, Kind, TUNER_BASE, TUNER_HOLD, TUNER_OCTAVE_ONE, TUNER_OCTAVE_TWO,
    TUNER_REFERENCE, TUNER_THRESHOLD, TUNER_TONE, TUNER_UNDER, TUNER_WAVE,
};
use crate::settings::Settings;
use crate::text::{fill, t};

/// The tuner's settings. By default each note is said with its deviation, and the reference tone is
/// heard alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TunerSettings {
    /// Each note played is said.
    pub say_notes: bool,
    /// What is said of a note holds its deviation, not its name alone.
    pub say_deviation: bool,
    /// The values of [`parameters::TUNER`], in its order.
    values: [f64; 9],
}

impl Default for TunerSettings {
    fn default() -> Self {
        let mut values = [0.0; 9];
        for (value, descriptor) in values.iter_mut().zip(&parameters::TUNER) {
            *value = descriptor.default;
        }
        TunerSettings {
            say_notes: true,
            say_deviation: true,
            values,
        }
    }
}

/// The line that says which defaults the kept settings were chosen over. Settings kept without it,
/// or with another number, are not read, but for the previous version's.
const VERSION: &str = "tuner.version";
const CURRENT_VERSION: &str = "3";
/// Its settings are this version's, but for the tone's volume: every value is written, so its
/// former default, -6 dB, cannot be told from a value chosen, and is taken for the default it was.
const PREVIOUS_VERSION: &str = "2";
const PREVIOUS_TONE_DB: f64 = -6.0;
const SAY_NOTES: &str = "tuner.say.notes";
const SAY_DEVIATION: &str = "tuner.say.deviation";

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

    /// What plays under the reference tone, in the engine's numbering.
    pub fn under(&self) -> u32 {
        self.get(TUNER_UNDER) as u32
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
    /// out of its bounds its nearest bound. All take their defaults when an earlier version kept
    /// them: the first change then keeps them all under this version. The previous version's are
    /// read, its tone's volume at its former default taking the current one.
    pub fn read(settings: &Settings) -> TunerSettings {
        let defaults = TunerSettings::default();
        let previous = settings.value(VERSION) == Some(PREVIOUS_VERSION);
        if settings.value(VERSION) != Some(CURRENT_VERSION) && !previous {
            return defaults;
        }
        let flag = |key: &str, default: bool| match settings.value(key) {
            Some("on") => true,
            Some("off") => false,
            _ => default,
        };
        let mut read = TunerSettings {
            say_notes: flag(SAY_NOTES, defaults.say_notes),
            say_deviation: flag(SAY_DEVIATION, defaults.say_deviation),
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
        if previous && read.tone_db() == PREVIOUS_TONE_DB {
            read.set(descriptor(TUNER_TONE), descriptor(TUNER_TONE).default);
        }
        read
    }

    pub fn write(&self, settings: &mut Settings) {
        let word = |on: bool| if on { "on" } else { "off" };
        settings.set_value(VERSION, CURRENT_VERSION);
        settings.set_value(SAY_NOTES, word(self.say_notes));
        settings.set_value(SAY_DEVIATION, word(self.say_deviation));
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

/// What F1 says of a number or of a list in the tuner's dialog: what it is for, its name,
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

/// What the tuner gives at each poll: its last reading, and what is worth telling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    pub reading: Reading,
    /// How many notes were played, each counted once its pitch settled.
    pub played: u64,
    /// How many times the deviation changed while a note rang.
    pub changed: u64,
    /// The deviation at the last of these, in cents.
    pub settled_cents: f64,
}

/// The least time between two things the tuner says by itself: what comes sooner waits, and gives
/// way to what comes next.
pub const TELL_EVERY_MS: u64 = 1000;

/// What the tuner says by itself while its dialog is open: each note played, then its deviation
/// alone when that changes.
#[derive(Debug, Default)]
pub struct Telling {
    played: u64,
    changed: u64,
    waiting: Option<Waiting>,
    /// When it last spoke.
    spoke: Option<u64>,
    /// The deviation last said, which is not said again by itself.
    deviation: Option<String>,
}

#[derive(Debug)]
struct Waiting {
    reading: Reading,
    /// The note's name is said, not its deviation alone.
    named: bool,
}

impl Telling {
    /// What to say now, `heard` being the tuner's state at `now`, in milliseconds.
    pub fn hear(
        &mut self,
        heard: Option<Heard>,
        settings: &TunerSettings,
        now: u64,
    ) -> Option<String> {
        if let Some(heard) = heard {
            // A count that goes down was started again from 0 with the tuner, as after an offline
            // render of the host: it then tells only what it has counted since.
            let more = |now: u64, before: &mut u64| {
                let before = std::mem::replace(before, now);
                now > before || (now < before && now > 0)
            };
            let played = more(heard.played, &mut self.played);
            let changed = more(heard.changed, &mut self.changed);
            if played || (changed && settings.say_deviation) {
                self.waiting = Some(Waiting {
                    reading: Reading {
                        note: heard.reading.note,
                        cents: heard.settled_cents,
                    },
                    named: played || self.waiting.as_ref().is_some_and(|w| w.named),
                });
            }
        }
        if !settings.say_notes {
            self.waiting = None;
        }
        if self.spoke.is_some_and(|at| now - at < TELL_EVERY_MS) {
            return None;
        }
        let Waiting { reading, named } = self.waiting.take()?;
        let threshold = settings.threshold_cents();
        let deviation = deviation_text(reading.cents, threshold);
        if !named && self.deviation.as_ref() == Some(&deviation) {
            return None;
        }
        self.spoke = Some(now);
        let text = if named {
            reading_text(Some(reading), threshold, settings.say_deviation)
        } else {
            deviation.clone()
        };
        self.deviation = Some(deviation);
        Some(text)
    }
}

/// A MIDI note's name as it is shown and said: its name in the language, then its octave, middle
/// C being C 4.
pub fn note_name(note: i32) -> String {
    format!("{} {}", pitch_class_name(note), note.div_euclid(12) - 1)
}

/// The name of the MIDI note `note` without its octave: 0 is C.
pub fn pitch_class_name(note: i32) -> String {
    match note.rem_euclid(12) {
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
    }
}

/// How far the input is from its note, as it is told: in tune when closer than the threshold, else
/// the direction and the whole cents, 1 at least.
enum Deviation {
    InTune,
    Away { sharp: bool, cents: f64 },
}

impl Deviation {
    fn of(cents: f64, threshold_cents: f64) -> Deviation {
        if cents.abs() < threshold_cents {
            return Deviation::InTune;
        }
        Deviation::Away {
            sharp: cents > 0.0,
            cents: cents.abs().round().max(1.0),
        }
    }
}

/// How the tuner works, for the help window over its dialog. Each sentence follows the engine
/// (`engine/tuner.h`): the tone sounds only while the input does; the octave above fades in from
/// eight thresholds away, the one two octaves above from within the threshold, which is also
/// where the deviation is said to be in tune.
pub fn explanation() -> String {
    t(
        "Play a string. The tuner says the nearest note and plays it for as long as the string rings: this is the reference note. Turn the tuning peg until your string sounds like it. The closer you get, the richer the sound: a note one octave up comes in as you get close, then another, two octaves up, once the string is in tune. When you hear all three, the string is in tune.",
    )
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
    let Deviation::Away { sharp, cents } = Deviation::of(reading.cents, threshold_cents) else {
        // TRANSLATORS: {0} is a note, such as A 2, which the guitar plays in tune.
        return fill(&t("{0}, in tune"), &[&note]);
    };
    let template = match (sharp, cents == 1.0) {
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

/// How far the input is from its note, `cents`, said without the note while it rings: in whole
/// cents with the direction, or in tune when closer than `threshold_cents`.
fn deviation_text(cents: f64, threshold_cents: f64) -> String {
    let Deviation::Away { sharp, cents } = Deviation::of(cents, threshold_cents) else {
        // TRANSLATORS: Said alone while a note rings: the guitar now plays it in tune.
        return t("in tune");
    };
    match (sharp, cents == 1.0) {
        // TRANSLATORS: Said alone while a note rings: the guitar plays it too high.
        (true, true) => t("1 cent sharp"),
        // TRANSLATORS: Said alone while a note rings: the guitar plays it too high by {0} cents.
        (true, false) => fill(&t("{0} cents sharp"), &[&format!("{cents}")]),
        // TRANSLATORS: Said alone while a note rings: the guitar plays it too low.
        (false, true) => t("1 cent flat"),
        // TRANSLATORS: Said alone while a note rings: the guitar plays it too low by {0} cents.
        (false, false) => fill(&t("{0} cents flat"), &[&format!("{cents}")]),
    }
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
                    "In-tune threshold, cents: 1 cents to 10 cents, 3 cents; steps 0.1 cents and 1 cents",
                    "Note hold, milliseconds: 50 ms to 500 ms, 100 ms; steps 10 ms and 50 ms",
                    "Reference tone volume, decibels: -60 dB to 6 dB, -18 dB; steps 0.5 dB and 3 dB",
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
            let under = descriptor(TUNER_UNDER);
            let Kind::Choice(values) = under.kind else {
                panic!("what is heard is a choice")
            };
            let names: Vec<String> = values.iter().map(|v| under.choice_label(*v)).collect();
            assert_eq!(
                names,
                [
                    "Reference tone only",
                    "Reference tone and dry guitar",
                    "Reference tone and chain"
                ]
            );
            assert_eq!(under.choice_label(under.default), "Reference tone only");
            assert_eq!(under.label(), "What you hear");
        });
    }

    #[test]
    fn the_defaults_say_notes_and_deviation_and_play_the_reference_tone_alone() {
        let read = TunerSettings::read(&Settings::default());
        assert_eq!(read, TunerSettings::default());
        assert!(read.say_notes);
        assert!(read.say_deviation);
        assert_eq!(read.under(), 2, "nothing under the tone");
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
            [440.0, 3.0, 100.0, -18.0, -12.0, -8.0, -6.0]
        );
    }

    #[test]
    fn the_settings_are_written_and_read_back() {
        let mut chosen = TunerSettings {
            say_notes: false,
            say_deviation: false,
            ..TunerSettings::default()
        };
        chosen.set(descriptor(TUNER_UNDER), parameters::UNDER_CHAIN);
        chosen.set(descriptor(TUNER_WAVE), 2.0);
        chosen.set(descriptor(TUNER_REFERENCE), 432.5);
        chosen.set(descriptor(TUNER_THRESHOLD), 3.5);
        chosen.set(descriptor(TUNER_HOLD), 250.0);
        chosen.set(descriptor(TUNER_OCTAVE_ONE), -10.5);
        let mut settings = Settings::default();
        chosen.write(&mut settings);
        assert_eq!(settings.value("tuner.say.notes"), Some("off"));
        assert_eq!(settings.value("tuner.under"), Some("0"));
        assert_eq!(settings.value("tuner.reference.hz"), Some("432.5"));
        assert_eq!(TunerSettings::read(&settings), chosen);
    }

    #[test]
    fn settings_kept_by_an_earlier_version_give_way_once_to_the_defaults() {
        let mut settings = Settings::parse(
            "language=fr\ntuner.say.notes=off\ntuner.say.deviation=off\ntuner.hear.chain=on\ntuner.wave=2\ntuner.reference.hz=432.5\ntuner.threshold.cents=1\ntuner.hold.ms=250\ntuner.tone.db=-20\ntuner.base.db=-3\ntuner.octave.one.db=-30\ntuner.octave.two.db=-40\n",
        );
        assert_eq!(TunerSettings::read(&settings), TunerSettings::default());
        let mut changed = TunerSettings::default();
        changed.set(descriptor(TUNER_THRESHOLD), 1.0);
        changed.write(&mut settings);
        let next = Settings::parse(&settings.to_text());
        let kept = TunerSettings::read(&next);
        assert_eq!(kept, changed);
        assert_eq!(kept.threshold_cents(), 1.0);
        assert_eq!(next.language.as_deref(), Some("fr"));
    }

    #[test]
    fn the_reference_tone_starts_at_minus_18_db_and_its_help_says_so() {
        assert_eq!(TunerSettings::default().tone_db(), -18.0);
        let tone = descriptor(TUNER_TONE);
        assert_eq!((tone.minimum, tone.maximum), (-60.0, 6.0));
        assert_eq!((tone.fine, tone.coarse), (0.5, 3.0));
        with_locale("en", || {
            let help = setting_help(tone);
            assert!(
                help.contains("from -60 dB to 6 dB, -18 dB by default"),
                "{help}"
            );
        });
        with_locale("fr", || {
            let help = setting_help(tone);
            assert!(help.contains("-18 dB"), "{help}");
        });
    }

    #[test]
    fn settings_kept_before_the_new_default_keep_their_values_and_the_former_default_gives_way() {
        let kept = |tone: &str| {
            Settings::parse(&format!(
                "tuner.version=2\ntuner.say.notes=off\ntuner.under=0\ntuner.wave=2\ntuner.threshold.cents=1.5\ntuner.tone.db={tone}\ntuner.base.db=-3\n"
            ))
        };
        let read = TunerSettings::read(&kept("-6"));
        assert_eq!(read.tone_db(), -18.0, "the former default");
        assert!(!read.say_notes);
        assert_eq!(read.under(), 0);
        assert_eq!(read.wave(), 2);
        assert_eq!(read.threshold_cents(), 1.5);
        assert_eq!(read.base_db(), -3.0);
        assert_eq!(
            TunerSettings::read(&kept("-20")).tone_db(),
            -20.0,
            "a value chosen"
        );
        // Written again under this version, -6 dB chosen now is kept.
        let mut chosen = read;
        chosen.set(descriptor(TUNER_TONE), -6.0);
        let mut settings = kept("-6");
        chosen.write(&mut settings);
        let next = Settings::parse(&settings.to_text());
        assert_eq!(next.value("tuner.version"), Some("3"));
        assert_eq!(TunerSettings::read(&next), chosen);
    }

    #[test]
    fn values_out_of_bounds_or_unreadable_are_brought_back() {
        let settings = Settings::parse(
            "tuner.version=3\ntuner.reference.hz=1000\ntuner.tone.db=-500\ntuner.threshold.cents=25\ntuner.wave=7\ntuner.say.notes=maybe\ntuner.hold.ms=123.4\ntuner.base.db=soon\n",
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

    /// What is said when the tuner's state is each of `states` at its time, polled every 50 ms.
    fn told(settings: &TunerSettings, states: &[(u64, Heard)], until: u64) -> Vec<(u64, String)> {
        let mut telling = Telling::default();
        (0..=until)
            .step_by(50)
            .filter_map(|now| {
                let heard = states.iter().rfind(|(at, _)| *at <= now).map(|(_, h)| *h);
                telling.hear(heard, settings, now).map(|text| (now, text))
            })
            .collect()
    }

    /// The tuner's state after `played` notes and `changed` changes, the last at `settled` cents
    /// from E 2; the reading itself is elsewhere.
    fn state(played: u64, changed: u64, settled: f64) -> Heard {
        Heard {
            reading: Reading {
                note: 40,
                cents: settled + 30.0,
            },
            played,
            changed,
            settled_cents: settled,
        }
    }

    fn at(said: &[(u64, &str)]) -> Vec<(u64, String)> {
        said.iter().map(|(at, t)| (*at, t.to_string())).collect()
    }

    #[test]
    fn each_note_played_is_said_at_its_settled_deviation_and_a_change_says_the_deviation_alone() {
        with_locale("fr", || {
            let states = [
                (0, state(0, 0, 0.0)),
                (300, state(1, 0, -12.0)),
                (2000, state(2, 0, -12.0)),
                (4000, state(2, 1, -5.0)),
                (6000, state(2, 2, -2.0)),
            ];
            assert_eq!(
                told(&TunerSettings::default(), &states, 9000),
                at(&[
                    (300, "Mi 2, 12 cents trop bas"),
                    (2000, "Mi 2, 12 cents trop bas"),
                    (4000, "5 cents trop bas"),
                    (6000, "juste"),
                ])
            );
        });
        with_locale("en", || {
            let one = |cents| deviation_text(cents, 1.0);
            assert_eq!(
                [one(1.2), one(-1.2), one(4.6), one(-4.6), one(0.9)],
                [
                    "1 cent sharp",
                    "1 cent flat",
                    "5 cents sharp",
                    "5 cents flat",
                    "in tune"
                ]
            );
        });
    }

    #[test]
    fn what_comes_within_a_second_waits_and_gives_way_to_what_follows_keeping_the_notes_name() {
        with_locale("en", || {
            let states = [
                (0, state(1, 0, -12.0)),
                (200, state(2, 0, -10.0)),
                (400, state(2, 1, -6.0)),
                (600, state(2, 2, -1.0)),
                (1200, state(2, 3, 6.0)),
                (1400, state(2, 4, 1.0)),
            ];
            // The last change comes back to what was said last: nothing is left to say.
            assert_eq!(
                told(&TunerSettings::default(), &states, 5000),
                at(&[(0, "E 2, 12 cents flat"), (1000, "E 2, in tune")])
            );
        });
    }

    #[test]
    fn a_tuner_started_again_tells_nothing_until_a_note_settles() {
        with_locale("en", || {
            // The counts start again from 0 with the tuner: a note is first locked, not settled.
            let states = [
                (0, state(3, 2, -12.0)),
                (2000, state(0, 0, 0.0)),
                (4000, state(1, 0, 5.0)),
                (6000, state(2, 1, -2.0)),
                // Started again, and a note already settled when it is next polled.
                (8000, state(1, 0, 7.0)),
            ];
            assert_eq!(
                told(&TunerSettings::default(), &states, 9000),
                at(&[
                    (0, "E 2, 12 cents flat"),
                    (4000, "E 2, 5 cents sharp"),
                    (6000, "E 2, in tune"),
                    (8000, "E 2, 7 cents sharp"),
                ])
            );
        });
    }

    #[test]
    fn the_two_boxes_choose_what_is_said() {
        with_locale("en", || {
            let states = [
                (0, state(1, 0, -12.0)),
                (2000, state(1, 1, -5.0)),
                (4000, state(2, 1, -5.0)),
            ];
            let name_alone = TunerSettings {
                say_deviation: false,
                ..TunerSettings::default()
            };
            assert_eq!(
                told(&name_alone, &states, 6000),
                at(&[(0, "E 2"), (4000, "E 2")])
            );
            let silent = TunerSettings {
                say_notes: false,
                ..TunerSettings::default()
            };
            assert_eq!(told(&silent, &states, 6000), []);
            // Checked again later, it says nothing of the notes before.
            let mut telling = Telling::default();
            assert_eq!(telling.hear(Some(states[0].1), &silent, 0), None);
            let defaults = TunerSettings::default();
            assert_eq!(telling.hear(Some(states[0].1), &defaults, 2000), None);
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
            let threshold = setting_help(descriptor(TUNER_THRESHOLD));
            assert!(
                threshold.contains("from 1 cents to 10 cents, 3 cents by default"),
                "{threshold}"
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
