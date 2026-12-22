//! The devices "Audio configuration…" offers, and the fields it shows, as each system has them.
//!
//! Windows: one list of ASIO drivers, each the input and the outputs, its control panel, and the
//! output device, the driver's outputs or a WASAPI endpoint. macOS: an input device and an output
//! device, the same one or two; Core Audio joins them in an aggregate the engine's JUCE makes and
//! keeps private. The channel lists follow: the input channel among the input device's, the left
//! and right among the output device's.

use super::Say;
use crate::platform::Platform;
use crate::text::{fill, t};

/// The prefix of the aggregate device JUCE makes to join an input and an output, named after the
/// process that made it: never a device to offer.
const JUCE_AGGREGATE: &str = "_JucePrivateAggregateDevice_";

/// A device as the engine lists it: an ASIO driver, as its DLL describes itself once loaded, or a
/// Core Audio device.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    pub name: String,
    /// The channels, named by the driver, in its order.
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub sample_rates: Vec<u32>,
    pub buffer_sizes: Vec<u32>,
    /// 0 when the driver did not load.
    pub current_rate: u32,
    pub preferred_frames: u32,
    /// Why the driver did not load, in its words or the engine's, translated; empty when it did.
    pub error: String,
}

impl Device {
    /// Whether its driver loaded: only then are its channels, rates and sizes known.
    pub fn loaded(&self) -> bool {
        self.error.is_empty()
    }

    fn offered(&self) -> bool {
        !self.name.starts_with(JUCE_AGGREGATE)
    }
}

/// The devices the input list offers, in the engine's order. Windows: every ASIO driver, loaded or
/// not, a driver that did not load saying why. macOS: the devices that record.
pub fn input_devices(platform: Platform, devices: &[Device]) -> Vec<&Device> {
    match platform {
        Platform::Windows => devices.iter().collect(),
        Platform::Mac => devices
            .iter()
            .filter(|d| d.offered() && !d.inputs.is_empty())
            .collect(),
    }
}

/// The devices the output list offers, in the engine's order. Windows: the ASIO drivers, the same
/// list as the input one. macOS: the devices that play.
pub fn output_devices(platform: Platform, devices: &[Device]) -> Vec<&Device> {
    match platform {
        Platform::Windows => devices.iter().collect(),
        Platform::Mac => devices
            .iter()
            .filter(|d| d.offered() && !d.outputs.is_empty())
            .collect(),
    }
}

/// The output device once `input` is chosen: the same device when it plays, otherwise the one
/// chosen before when it is still offered, otherwise the first offered; `None` when none plays.
pub fn output_after_input(input: &str, outputs: &[&Device], before: &str) -> Option<String> {
    [input, before]
        .into_iter()
        .find(|name| outputs.iter().any(|d| d.name == *name))
        .map(str::to_string)
        .or_else(|| outputs.first().map(|d| d.name.clone()))
}

/// A field of "Audio configuration…".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// Windows: the ASIO driver, the input and the outputs.
    Driver,
    /// Windows: the button that shows the ASIO driver's own panel.
    DriverPanel,
    /// macOS: the device the guitar comes in on.
    InputDevice,
    /// The level that reaches the interface's maximum: a text field. Every tab can set it, as it can
    /// `Oversampling` (`sound_settings`), unlike the others.
    InputMaximum,
    /// macOS: the device the sound goes to.
    OutputDevice,
    SampleRate,
    Period,
    InputChannel,
    /// Windows: the ASIO driver's outputs, or a WASAPI endpoint.
    WasapiOutput,
    LeftChannel,
    RightChannel,
    /// The button that plays a sound on the left output, then on the right one.
    TestSound,
    /// How many times the chain's rate the NAM models are computed at.
    Oversampling,
}

/// The fields of the window, in reading order, before its buttons.
pub fn fields(platform: Platform) -> &'static [Field] {
    use Field::*;
    match platform {
        Platform::Windows => &[
            Driver,
            DriverPanel,
            InputMaximum,
            SampleRate,
            Period,
            InputChannel,
            WasapiOutput,
            LeftChannel,
            RightChannel,
            TestSound,
            Oversampling,
        ],
        Platform::Mac => &[
            InputDevice,
            InputMaximum,
            OutputDevice,
            SampleRate,
            Period,
            InputChannel,
            LeftChannel,
            RightChannel,
            TestSound,
            Oversampling,
        ],
    }
}

/// A field's label, with its mnemonic.
pub fn label(field: Field) -> String {
    match field {
        Field::Driver => t("ASIO dri&ver"),
        Field::DriverPanel => t("Driver control pa&nel…"),
        Field::InputDevice => t("&Input device"),
        Field::InputMaximum => t("&Maximum input level in dBu"),
        Field::OutputDevice | Field::WasapiOutput => t("&Output device"),
        Field::SampleRate => t("Sample &rate in hertz"),
        Field::Period => t("Requested &period in samples"),
        Field::InputChannel => t("Input &channel"),
        Field::LeftChannel => t("&Left output channel"),
        Field::RightChannel => t("Ri&ght output channel"),
        Field::TestSound => t("&Test sound"),
        Field::Oversampling => t("NAM model over&sampling"),
    }
}

/// What F1 says on a field.
pub fn help(field: Field, platform: Platform) -> String {
    match field {
        Field::Driver => with_list_keys(
            platform,
            &[t(
                "Chooses your audio interface, by its ASIO driver. The settings you last used with it come back.",
            )],
        ),
        Field::DriverPanel => t(
            "Opens the settings that the maker of your interface provides. Namplivi then takes the sample rate and the period you chose there.",
        ),
        Field::InputDevice => t(
            "Chooses the device your guitar is plugged into, usually your audio interface. If it can also play sound, it becomes the output device too.",
        ),
        Field::InputMaximum => t(
            "Type the maximum input level that your interface's data sheet gives for the instrument input, and set the gain to the position it states. A model that states its own level then distorts about as much as the original amp. If you do not know this level, leave the field empty.",
        ),
        Field::OutputDevice => t(
            "Chooses where the sound goes. For the least delay, keep the same device as the input.",
        ),
        Field::SampleRate => t(
            "Sets the sample rate. Choose 48000 if it is offered: Namplivi plays at this rate and converts the others.",
        ),
        Field::Period => t(
            "Sets how much sound is processed at a time. A small value reduces the delay, but asks more of the computer. Raise it if the sound crackles.",
        ),
        Field::InputChannel => t("Chooses the input your guitar is plugged into."),
        Field::WasapiOutput => t(
            "Chooses where the sound goes. ASIO driver outputs gives the least delay. A Windows device, such as a Bluetooth headset, adds some.",
        ),
        Field::LeftChannel => t("Chooses the output that plays the left side of the sound."),
        Field::RightChannel => t("Chooses the output that plays the right side of the sound."),
        Field::TestSound => t(
            "Plays a short sound on the left output, then on the right one, with the choices shown here, applied or not. Only Apply keeps them.",
        ),
        Field::Oversampling => t(
            "Reduces the unwanted sounds that heavy distortion adds to your notes. The higher the value, the fewer remain, but the harder the computer works. Lower it if the sound crackles.",
        ),
    }
}

/// What F1 says in the window, on a control without a help of its own.
pub fn window_help(platform: Platform) -> String {
    match platform {
        Platform::Windows => with_list_keys(
            platform,
            &[
                t(
                    "Choose your audio interface in ASIO driver, the input your guitar uses in Input channel and where the sound goes in Output device.",
                ),
                t("Your choices take effect when you choose Apply."),
            ],
        ),
        Platform::Mac => t(
            "Choose your audio interface in Input device, the input your guitar uses in Input channel and where the sound goes in Output device. Your choices take effect when you choose Apply.",
        ),
    }
}

/// `sentences` joined, the keys that open a list after the first where the system has them.
fn with_list_keys(platform: Platform, sentences: &[String]) -> String {
    let mut parts: Vec<String> = sentences[..1].to_vec();
    parts.extend(crate::dialog_keys::open_list_sentence(platform));
    parts.extend(sentences[1..].iter().cloned());
    parts.join(" ")
}

/// What F1 says on the button that lists the devices again.
pub fn refresh_help(platform: Platform) -> String {
    match platform {
        Platform::Windows => {
            t("Updates the lists after you plug in an interface or install a driver.")
        }
        Platform::Mac => t("Updates the lists after you plug in an interface."),
    }
}

/// What the note says of the interface's maximum, in every tab.
fn input_maximum_note() -> String {
    t(
        "The maximum input level is optional. Your interface's data sheet gives it for the instrument input.",
    )
}

/// The window's title in an instance's tab, where the user hears at once why Tab goes to so few
/// controls.
pub fn instance_title() -> String {
    t("Audio configuration (the interface is set in the local tab)")
}

/// The note above the lists in an instance's tab, where they are unavailable.
pub fn instance_note() -> String {
    format!(
        "{} {} {}",
        t("Your music software handles the sound of this track.",),
        instance_settings(),
        input_maximum_note()
    )
}

/// What F1 says in the window in an instance's tab, on a control without a help of its own.
pub fn instance_help() -> String {
    format!(
        "{} {}",
        instance_settings(),
        t("Your choices take effect when you choose Apply.")
    )
}

/// What can be set for an instance: in its tab's window, and in the help of the command that opens it.
pub fn instance_settings() -> String {
    t(
        "In a plugin's tab, only the maximum input level and the NAM model oversampling can be set. They apply to Namplivi and to all its plugins.",
    )
}

/// What is missing among `devices` for a guitar to be heard, and what to do about it.
fn missing(platform: Platform, devices: &[Device]) -> Option<String> {
    if output_devices(platform, devices).is_empty() {
        return Some(Say::NoDriver.text(platform));
    }
    // On Windows a driver that plays is the input too.
    input_devices(platform, devices).is_empty().then(|| {
        t("This Mac has no audio input. Connect your audio interface, then choose Refresh devices.")
    })
}

/// The note above the lists: what is missing among the `devices` they show, if anything is, then
/// what the lists are, and why the device chosen did not load, if it did not.
pub fn note(platform: Platform, devices: &[Device], failed: Option<&Device>) -> String {
    let note = match platform {
        Platform::Windows => t(
            "Choose your audio interface in ASIO driver, the input your guitar uses in Input channel and where the sound goes in Output device.",
        ),
        Platform::Mac => t(
            "Choose your audio interface in Input device, the input your guitar uses in Input channel and where the sound goes in Output device.",
        ),
    };
    let note = format!("{note} {}", input_maximum_note());
    let note = match missing(platform, devices) {
        Some(missing) => format!("{missing} {note}"),
        None => note,
    };
    match failed.filter(|d| !d.loaded()) {
        Some(device) => {
            let failure = match platform {
                Platform::Windows => t("This driver did not load: {0}"),
                Platform::Mac => t("This device did not load: {0}"),
            };
            format!("{note} {}", fill(&failure, &[&device.error]))
        }
        None => note,
    }
}

#[cfg(test)]
pub(crate) mod tests;
