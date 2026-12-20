//! The sound settings of the machine: the same for the local tab and for every instance of the
//! plugin, unlike the devices, which are the local tab's alone. "Audio configuration…" shows them in
//! every tab.
//!
//! One line of the settings file holds them, a JSON object on one line, which the plugin reads itself
//! as each instance is made (`plugin/processor.cpp`); the channel carries the same object to the linked
//! instances ([`crate::channel::sound_settings`]); and the engine takes it as it is
//! (`namplivi_sound_settings`), leaving aside a key it does not know. A setting added here is one
//! field, its key in [`SoundSettings::to_json`] and in [`SoundSettings::read`], and what the engine
//! does of it: neither the plugin nor the channel changes.

use serde_json::{Map, Value};

use crate::parameters::{INPUT_MAXIMUM, Refused};
use crate::settings::Settings;
use crate::text::t;

/// The settings' key of the object. The plugin reads the line itself: a test pins it.
const KEY: &str = "sound_settings";
/// The engine's name of the interface's maximum.
const INPUT_MAXIMUM_DBU: &str = "inputMaximumDbu";
/// The engine's name of the rate the NAM models are computed at.
const OVERSAMPLING: &str = "oversampling";

/// How many times the chain's rate the NAM models are computed at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Oversampling {
    #[default]
    No,
    Two,
    Four,
    Eight,
}

impl Oversampling {
    /// In the order of the list.
    pub const ALL: [Oversampling; 4] = [
        Oversampling::No,
        Oversampling::Two,
        Oversampling::Four,
        Oversampling::Eight,
    ];

    fn factor(self) -> u64 {
        match self {
            Oversampling::No => 1,
            Oversampling::Two => 2,
            Oversampling::Four => 4,
            Oversampling::Eight => 8,
        }
    }

    pub fn label(self) -> String {
        match self {
            // TRANSLATORS: in the list of the NAM model oversampling: none.
            Oversampling::No => t("No"),
            _ => format!("{}×", self.factor()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoundSettings {
    /// The level in dBu at the interface's input that reaches its maximum, as its data sheet gives
    /// it: the applied interface's, which `audio::history` remembers for each. `None`, not known: no
    /// model's input is calibrated.
    pub input_maximum: Option<f64>,
    /// The engine takes another one with the next chain it is given alone: who changes it publishes
    /// the chain that plays again. An instance of the plugin does it itself.
    pub oversampling: Oversampling,
}

impl SoundSettings {
    /// What the settings hold; a value missing, unreadable or out of its bounds is not set.
    pub fn from_settings(settings: &Settings) -> SoundSettings {
        let held = settings
            .value(KEY)
            .and_then(|text| serde_json::from_str::<Value>(text).ok())
            .unwrap_or_default();
        SoundSettings::read(&held)
    }

    fn read(held: &Value) -> SoundSettings {
        SoundSettings {
            input_maximum: input_maximum(&held[INPUT_MAXIMUM_DBU]),
            oversampling: Oversampling::ALL
                .into_iter()
                .find(|one| held[OVERSAMPLING].as_u64() == Some(one.factor()))
                .unwrap_or_default(),
        }
    }

    pub fn write_to(&self, settings: &mut Settings) {
        settings.set_value(KEY, &self.to_json().to_string());
    }

    /// The object the engine, the plugin and the settings file read: a setting not set has no key.
    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        if let Some(maximum) = self.input_maximum {
            object.insert(INPUT_MAXIMUM_DBU.into(), maximum.into());
        }
        if self.oversampling != Oversampling::No {
            object.insert(OVERSAMPLING.into(), self.oversampling.factor().into());
        }
        Value::Object(object)
    }
}

/// An interface's maximum as JSON holds it.
pub(crate) fn input_maximum(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| INPUT_MAXIMUM.is_valid(*v))
}

/// The interface's maximum as its field shows it, with its unit; empty when it is not known.
pub fn input_maximum_text(value: Option<f64>) -> String {
    value.map_or_else(String::new, |value| INPUT_MAXIMUM.format(value))
}

/// The interface's maximum typed in the field, the unit optional; an empty field is one not known.
pub fn parse_input_maximum(text: &str) -> Result<Option<f64>, Refused> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    INPUT_MAXIMUM.parse(text).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::with_locale;

    #[test]
    fn the_settings_hold_one_line_the_plugin_and_the_engine_read() {
        let mut settings = Settings::parse("language=fr\n");
        assert_eq!(
            SoundSettings::from_settings(&settings),
            SoundSettings::default()
        );
        let known = SoundSettings {
            input_maximum: Some(12.2),
            oversampling: Oversampling::Four,
        };
        known.write_to(&mut settings);
        assert_eq!(
            settings.to_text(),
            "language=fr\nsound_settings={\"inputMaximumDbu\":12.2,\"oversampling\":4}\n"
        );
        assert_eq!(SoundSettings::from_settings(&settings), known);
        SoundSettings::default().write_to(&mut settings);
        assert_eq!(settings.to_text(), "language=fr\nsound_settings={}\n");
    }

    #[test]
    fn a_value_damaged_or_out_of_its_bounds_is_not_set() {
        for text in [
            "sound_settings=\n",
            "sound_settings=[12]\n",
            "sound_settings={\"inputMaximumDbu\":\"12\"}\n",
            "sound_settings={\"inputMaximumDbu\":400}\n",
            "sound_settings={\"oversampling\":3}\n",
            "sound_settings={\"oversampling\":\"4\"}\n",
        ] {
            assert_eq!(
                SoundSettings::from_settings(&Settings::parse(text)),
                SoundSettings::default(),
                "{text}"
            );
        }
    }

    #[test]
    fn the_models_are_not_oversampled_unless_the_user_chooses_a_factor() {
        with_locale("fr", || {
            assert_eq!(SoundSettings::default().oversampling, Oversampling::ALL[0]);
            assert_eq!(
                Oversampling::ALL.map(Oversampling::label),
                ["Non", "2×", "4×", "8×"]
            );
        });
    }

    #[test]
    fn the_interfaces_maximum_is_read_with_its_unit_and_may_be_left_empty() {
        with_locale("fr", || {
            assert_eq!(input_maximum_text(Some(12.2)), "12,2 dBu");
            assert_eq!(input_maximum_text(None), "");
            for typed in ["12,2", "12.2 dBu", " 12,2 DBU "] {
                assert_eq!(parse_input_maximum(typed), Ok(Some(12.2)), "{typed}");
            }
            assert_eq!(parse_input_maximum("  "), Ok(None));
            for refused in ["fort", "41", "-20,1"] {
                assert_eq!(parse_input_maximum(refused), Err(Refused), "{refused}");
            }
        });
    }
}
