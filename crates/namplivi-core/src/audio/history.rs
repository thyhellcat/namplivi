//! What each audio device was last used with: its input channel and its maximum level, and its rate, period and output
//! channels. Choosing the device again in "Audio configuration…" finds them again.

use serde_json::{Value, json};

use super::AudioConfiguration;
use crate::platform::Platform;
use crate::settings::Settings;
use crate::sound_settings::{SoundSettings, input_maximum};

/// The settings' key, a JSON list on one line: a device's name may hold `=`, which a key may not.
const DEVICES: &str = "audio_devices";

/// The devices used so far, as the settings keep them. On Windows an ASIO driver is an input and
/// an output at once; on macOS a device used as one alone keeps only what belongs to that one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct History(Vec<Used>);

#[derive(Clone, Debug, Default, PartialEq)]
struct Used {
    name: String,
    input_channel: Option<u8>,
    /// In dBu; `None` when the user gave none.
    input_maximum: Option<f64>,
    output: Option<UsedOutput>,
}

#[derive(Clone, Debug, PartialEq)]
struct UsedOutput {
    sample_rate: Option<u32>,
    requested_frames: Option<u32>,
    left: u8,
    right: u8,
}

impl History {
    /// The devices the settings remember, the configuration they hold among them: settings written
    /// before devices were remembered hold it alone. An entry damaged is left out.
    pub fn from_settings(settings: &Settings, platform: Platform) -> History {
        let listed = settings
            .value(DEVICES)
            .and_then(|text| serde_json::from_str::<Vec<Value>>(text).ok())
            .unwrap_or_default();
        let mut history = History(listed.iter().filter_map(Used::read).collect());
        if let Some(configuration) = AudioConfiguration::from_settings(settings, platform) {
            history.remember(&configuration, &SoundSettings::from_settings(settings));
        }
        history
    }

    fn write_to(&self, settings: &mut Settings) {
        let list: Vec<Value> = self.0.iter().map(Used::written).collect();
        settings.set_value(DEVICES, &Value::from(list).to_string());
    }

    /// Takes what `configuration` uses its devices with, in place of what they were used with
    /// before.
    pub fn remember(&mut self, configuration: &AudioConfiguration, sound: &SoundSettings) {
        if !configuration.has_driver() {
            return;
        }
        let input = self.entry(configuration.input());
        input.input_channel = Some(configuration.input_channel);
        input.input_maximum = sound.input_maximum;
        self.entry(&configuration.driver).output = Some(UsedOutput {
            sample_rate: configuration.sample_rate,
            requested_frames: configuration.requested_frames,
            left: configuration.output_left,
            right: configuration.output_right,
        });
    }

    /// Makes `choice` use `input` and `output`. A device other than the one it had brings what it
    /// was last used with; never used, it keeps the channels chosen, and its rate and period are
    /// its own, and its maximum level, another interface's until then, is not known. A device that
    /// stays keeps what was chosen for it.
    pub fn choose(
        &self,
        choice: &mut AudioConfiguration,
        sound: &mut SoundSettings,
        input: &str,
        output: &str,
    ) {
        if input != choice.input() {
            let used = self.find(input);
            if let Some(channel) = used.and_then(|used| used.input_channel) {
                choice.input_channel = channel;
            }
            // A maximum given before any interface was chosen is this one's.
            if choice.has_driver() {
                sound.input_maximum = used.and_then(|used| used.input_maximum);
            }
        }
        if output != choice.driver {
            match self.find(output).and_then(|used| used.output.as_ref()) {
                Some(used) => {
                    choice.sample_rate = used.sample_rate;
                    choice.requested_frames = used.requested_frames;
                    choice.output_left = used.left;
                    choice.output_right = used.right;
                }
                None => {
                    choice.sample_rate = None;
                    choice.requested_frames = None;
                }
            }
        }
        choice.input_device = (input != output).then(|| input.to_string());
        choice.driver = output.to_string();
    }

    fn find(&self, name: &str) -> Option<&Used> {
        self.0.iter().find(|used| used.name == name)
    }

    fn entry(&mut self, name: &str) -> &mut Used {
        let at = self
            .0
            .iter()
            .position(|used| used.name == name)
            .unwrap_or_else(|| {
                self.0.push(Used {
                    name: name.to_string(),
                    ..Used::default()
                });
                self.0.len() - 1
            });
        &mut self.0[at]
    }
}

impl Used {
    fn read(value: &Value) -> Option<Used> {
        fn number<T: TryFrom<u64>>(value: &Value) -> Option<T> {
            value.as_u64().and_then(|n| T::try_from(n).ok())
        }
        let name = value["name"].as_str().filter(|name| !name.is_empty())?;
        let mut used = Used {
            name: name.to_string(),
            input_channel: number(&value["input"]),
            input_maximum: input_maximum(&value["inputMaximumDbu"]),
            output: None,
        };
        let output = &value["output"];
        if let (Some(left), Some(right)) = (number(&output["left"]), number(&output["right"])) {
            used.output = Some(UsedOutput {
                sample_rate: number(&output["rate"]),
                requested_frames: number(&output["frames"]),
                left,
                right,
            });
        }
        // Within the engine's bounds, as any configuration.
        let output = used.output.as_ref();
        AudioConfiguration {
            driver: used.name.clone(),
            input_device: None,
            sample_rate: output.and_then(|o| o.sample_rate),
            requested_frames: output.and_then(|o| o.requested_frames),
            input_channel: used.input_channel.unwrap_or_default(),
            output_left: output.map_or(0, |o| o.left),
            output_right: output.map_or(0, |o| o.right),
            wasapi_output: None,
        }
        .validate()
        .ok()?;
        Some(used)
    }

    fn written(&self) -> Value {
        let mut value = json!({ "name": self.name });
        if let Some(channel) = self.input_channel {
            value["input"] = channel.into();
        }
        if let Some(maximum) = self.input_maximum {
            value["inputMaximumDbu"] = maximum.into();
        }
        if let Some(output) = &self.output {
            value["output"] = json!({
                "rate": output.sample_rate,
                "frames": output.requested_frames,
                "left": output.left,
                "right": output.right,
            });
        }
        value
    }
}

impl AudioConfiguration {
    /// Writes the configuration and `sound` to the settings, and what its devices are used with to
    /// their history. The configuration replaced stays in it.
    pub fn keep(&self, sound: &SoundSettings, settings: &mut Settings, platform: Platform) {
        let mut history = History::from_settings(settings, platform);
        history.remember(self, sound);
        history.write_to(settings);
        self.write_to(settings);
        sound.write_to(settings);
    }
}

impl SoundSettings {
    /// Writes these settings alone, the interface's maximum for the interface the settings hold. No
    /// configuration is written: one never applied stays so.
    pub fn keep(&self, settings: &mut Settings, platform: Platform) {
        self.write_to(settings);
        if AudioConfiguration::from_settings(settings, platform).is_some() {
            History::from_settings(settings, platform).write_to(settings);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound_settings::Oversampling;

    const NO_MAXIMUM: SoundSettings = SoundSettings {
        input_maximum: None,
        oversampling: Oversampling::No,
    };

    fn sound() -> SoundSettings {
        NO_MAXIMUM
    }

    fn maximum(dbu: f64) -> SoundSettings {
        SoundSettings {
            input_maximum: Some(dbu),
            ..NO_MAXIMUM
        }
    }

    /// The history as the next launch reads it.
    fn reread(settings: &Settings, platform: Platform) -> History {
        History::from_settings(&Settings::parse(&settings.to_text()), platform)
    }

    fn volt() -> AudioConfiguration {
        AudioConfiguration {
            driver: "Volt = 2".into(),
            sample_rate: Some(96_000),
            requested_frames: Some(64),
            input_channel: 1,
            output_left: 2,
            output_right: 3,
            ..AudioConfiguration::default()
        }
    }

    fn flexasio() -> AudioConfiguration {
        AudioConfiguration {
            driver: "FlexASIO".into(),
            sample_rate: Some(44_100),
            requested_frames: None,
            input_channel: 0,
            output_left: 1,
            output_right: 0,
            ..AudioConfiguration::default()
        }
    }

    #[test]
    fn two_asio_drivers_each_keep_their_settings() {
        let mut settings = Settings::default();
        volt().keep(&NO_MAXIMUM, &mut settings, Platform::Windows);
        flexasio().keep(&NO_MAXIMUM, &mut settings, Platform::Windows);
        let history = reread(&settings, Platform::Windows);
        let mut choice = flexasio();
        history.choose(&mut choice, &mut sound(), "Volt = 2", "Volt = 2");
        assert_eq!(choice, volt());
        history.choose(&mut choice, &mut sound(), "FlexASIO", "FlexASIO");
        assert_eq!(choice, flexasio());
    }

    #[test]
    fn a_device_never_used_keeps_the_channels_and_takes_its_own_rate_and_period() {
        let mut settings = Settings::default();
        volt().keep(&NO_MAXIMUM, &mut settings, Platform::Windows);
        let mut choice = volt();
        reread(&settings, Platform::Windows).choose(
            &mut choice,
            &mut sound(),
            "ASIO4ALL",
            "ASIO4ALL",
        );
        assert_eq!(
            choice,
            AudioConfiguration {
                driver: "ASIO4ALL".into(),
                sample_rate: None,
                requested_frames: None,
                ..volt()
            }
        );
    }

    #[test]
    fn a_device_that_stays_keeps_what_was_just_chosen_for_it() {
        let mut settings = Settings::default();
        volt().keep(&NO_MAXIMUM, &mut settings, Platform::Windows);
        let mut choice = AudioConfiguration {
            sample_rate: Some(48_000),
            input_channel: 0,
            ..volt()
        };
        let before = choice.clone();
        reread(&settings, Platform::Windows).choose(
            &mut choice,
            &mut sound(),
            "Volt = 2",
            "Volt = 2",
        );
        assert_eq!(choice, before);
    }

    #[test]
    fn on_a_mac_the_input_channel_follows_the_input_device_and_the_rest_the_output_device() {
        let microphone = AudioConfiguration {
            driver: "Speakers".into(),
            input_device: Some("Microphone".into()),
            sample_rate: Some(44_100),
            requested_frames: Some(512),
            input_channel: 0,
            output_left: 0,
            output_right: 1,
            wasapi_output: None,
        };
        let mut settings = Settings::default();
        volt().keep(&NO_MAXIMUM, &mut settings, Platform::Mac);
        microphone.keep(&NO_MAXIMUM, &mut settings, Platform::Mac);
        let history = reread(&settings, Platform::Mac);

        let mut choice = microphone.clone();
        history.choose(&mut choice, &mut sound(), "Volt = 2", "Speakers");
        assert_eq!(
            choice,
            AudioConfiguration {
                input_device: Some("Volt = 2".into()),
                input_channel: 1,
                ..microphone.clone()
            }
        );
        history.choose(&mut choice, &mut sound(), "Microphone", "Volt = 2");
        assert_eq!(
            choice,
            AudioConfiguration {
                input_device: Some("Microphone".into()),
                input_channel: 0,
                ..volt()
            }
        );
    }

    #[test]
    fn the_configuration_of_settings_written_before_the_history_is_remembered() {
        let mut settings = Settings::default();
        volt().write_to(&mut settings);
        flexasio().keep(&NO_MAXIMUM, &mut settings, Platform::Windows);
        let mut choice = flexasio();
        reread(&settings, Platform::Windows).choose(
            &mut choice,
            &mut sound(),
            "Volt = 2",
            "Volt = 2",
        );
        assert_eq!(choice, volt());
    }

    #[test]
    fn each_interface_keeps_its_maximum_and_another_one_has_none() {
        let mut settings = Settings::default();
        volt().keep(&maximum(12.2), &mut settings, Platform::Windows);
        flexasio().keep(&NO_MAXIMUM, &mut settings, Platform::Windows);
        let history = reread(&settings, Platform::Windows);
        let (mut choice, mut sound) = (flexasio(), NO_MAXIMUM);
        history.choose(&mut choice, &mut sound, "Volt = 2", "Volt = 2");
        assert_eq!(sound, maximum(12.2));
        // Typed for the interface that stays, it stays.
        sound = maximum(9.0);
        history.choose(&mut choice, &mut sound, "Volt = 2", "Volt = 2");
        assert_eq!(sound, maximum(9.0));
        history.choose(&mut choice, &mut sound, "ASIO4ALL", "ASIO4ALL");
        assert_eq!(sound, NO_MAXIMUM);
    }

    #[test]
    fn a_maximum_set_from_an_instances_tab_is_the_applied_interfaces() {
        let mut settings = Settings::default();
        volt().keep(&NO_MAXIMUM, &mut settings, Platform::Windows);
        maximum(12.2).keep(&mut settings, Platform::Windows);
        let held = Settings::parse(&settings.to_text());
        assert_eq!(SoundSettings::from_settings(&held), maximum(12.2));
        assert_eq!(
            AudioConfiguration::from_settings(&held, Platform::Windows),
            Some(volt())
        );
        flexasio().keep(&NO_MAXIMUM, &mut settings, Platform::Windows);
        let mut sound = NO_MAXIMUM;
        reread(&settings, Platform::Windows).choose(
            &mut flexasio(),
            &mut sound,
            "Volt = 2",
            "Volt = 2",
        );
        assert_eq!(sound, maximum(12.2));
        // Before any configuration was applied, none is written for it.
        let mut settings = Settings::default();
        maximum(12.2).keep(&mut settings, Platform::Windows);
        assert_eq!(
            AudioConfiguration::from_settings(&settings, Platform::Windows),
            None
        );
        assert_eq!(SoundSettings::from_settings(&settings), maximum(12.2));
    }

    #[test]
    fn a_damaged_history_leaves_out_what_it_cannot_read() {
        for text in [
            "audio_devices=[\n",
            "audio_devices={}\n",
            "audio_devices=[3,{\"name\":\"Volt = 2\",\"input\":200}]\n",
        ] {
            let history = History::from_settings(&Settings::parse(text), Platform::Windows);
            assert_eq!(history, History::default(), "{text}");
        }
    }
}
