//! The devices "Audio configuration…" offers, and the fields it shows, as each system has them.
//!
//! Windows: one list of ASIO drivers, each the input and the outputs, its control panel, and the
//! output device, the driver's outputs or a WASAPI endpoint. macOS: an input device and an output
//! device, the same one or two; Core Audio joins them in an aggregate the engine's JUCE makes and
//! keeps private. The channel lists follow: the input channel among the input device's, the left
//! and right among the output device's.

use super::Say;
use crate::parameters::INPUT_MAXIMUM;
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
    let mac = platform == Platform::Mac;
    match field {
        Field::Driver => with_list_keys(
            platform,
            &[t(
                "The ASIO driver of the audio interface Namplivi plays through: its input, and its outputs unless the output device is a Windows one. The lists after it show what this driver offers.",
            )],
        ),
        Field::DriverPanel => t(
            "Opens the driver's own control panel, which sets the driver itself. The lists are read again once it closes.",
        ),
        Field::InputDevice => t(
            "The device the guitar comes in on, such as an audio interface. Choosing it sets the output device to the same one when that device plays.",
        ),
        Field::InputMaximum => fill(
            &t(
                "The level, in dBu, that reaches the maximum of your interface's input. Its data sheet gives it for the instrument input, usually with the gain at its minimum, and it holds for that position of the gain knob only. With it, a model that declares its own input level receives the guitar at the level it was captured for. Empty, nothing is corrected: set your level with the interface's gain knob. From {0} to {1}. It also applies to the instances of the plugin, and is remembered for each interface.",
            ),
            &[
                &INPUT_MAXIMUM.format(INPUT_MAXIMUM.minimum),
                &INPUT_MAXIMUM.format(INPUT_MAXIMUM.maximum),
            ],
        ),
        Field::OutputDevice => t(
            "The device the sound goes to. A device other than the input one adds latency; Namplivi keeps the two devices in step.",
        ),
        Field::SampleRate if mac => t(
            "The sample rate the output device runs at. The chain always runs at 48 kHz: another rate is converted on the way in and out.",
        ),
        Field::SampleRate => t(
            "The sample rate the driver runs at. The chain always runs at 48 kHz: another rate is converted on the way in and out.",
        ),
        Field::Period if mac => t(
            "How many samples the device passes at a time: fewer give less latency, but more risk of dropouts. The device may not take the size asked for.",
        ),
        Field::Period => t(
            "How many samples the driver passes at a time: fewer give less latency, but more risk of dropouts. The driver may not take the size asked for.",
        ),
        Field::InputChannel if mac => t("The input device's channel the guitar comes in on."),
        Field::InputChannel => t("The driver's channel the guitar comes in on."),
        Field::WasapiOutput => t(
            "Where the sound goes: the ASIO driver's outputs, chosen in the two lists after this one, or a Windows output device such as a headset. A Windows output device adds latency; Namplivi keeps the two devices in step.",
        ),
        Field::LeftChannel if mac => {
            t("The output device's channel that plays the left side of the sound.")
        }
        Field::LeftChannel => t("The driver's channel that plays the left side of the sound."),
        Field::RightChannel if mac => {
            t("The output device's channel that plays the right side of the sound.")
        }
        Field::RightChannel => t("The driver's channel that plays the right side of the sound."),
        Field::TestSound => t(
            "Plays a short sound on the left output, then on the right one, with the choices shown here, applied or not. Only Apply keeps them.",
        ),
        Field::Oversampling => t(
            "Computes the NAM models at 2, 4 or 8 times the chain's rate. A strong distortion makes frequencies that the normal rate cannot hold and that come back as wrong notes: the higher the number, the fewer remain. The processor works about as many times more for each model. Models of the LSTM type stay at the normal rate. It also applies to the instances of the plugin.",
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
                    "The ASIO driver, then its sample rate, the requested period, the input channel, the output device and the output channels.",
                ),
                t(
                    "The driver's control panel sets the driver itself. Apply uses these choices; Cancel closes the window.",
                ),
            ],
        ),
        Platform::Mac => t(
            "The input device, then the output device, the sample rate, the requested period, the input channel and the output channels. Apply uses these choices; Cancel closes the window.",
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
        Platform::Windows => t(
            "Lists the ASIO drivers again, for an interface plugged in or a driver installed since the window opened.",
        ),
        Platform::Mac => {
            t("Lists the audio devices again, for an interface plugged in since the window opened.")
        }
    }
}

/// What the note says of the interface's maximum, in every tab.
fn input_maximum_note() -> String {
    t(
        "Maximum input level: your interface's data sheet gives it for the instrument input, usually with the gain at its minimum. If you do not know it, leave the field empty.",
    )
}

/// The window's title in an instance's tab, where the user hears at once why Tab goes to so few
/// controls.
pub fn instance_title() -> String {
    t("Audio configuration (the interface's settings are for the local tab only)")
}

/// The note above the lists in an instance's tab, where they are unavailable.
pub fn instance_note() -> String {
    format!(
        "{} {} {}",
        t(
            "The interface and its channels are unavailable here: they belong to the local tab, and your music software holds this instance's sound.",
        ),
        instance_settings(),
        input_maximum_note()
    )
}

/// What F1 says in the window in an instance's tab, on a control without a help of its own.
pub fn instance_help() -> String {
    format!(
        "{} {}",
        instance_settings(),
        t("Apply uses them; Cancel closes the window.")
    )
}

/// What can be set for an instance: in its tab's window, and in the help of the command that opens it.
pub fn instance_settings() -> String {
    t(
        "For an instance of the plugin, only the maximum input level and the NAM model oversampling can be set: Namplivi and every instance share them.",
    )
}

/// What is missing among `devices` for a guitar to be heard, and what to do about it.
fn missing(platform: Platform, devices: &[Device]) -> Option<String> {
    if output_devices(platform, devices).is_empty() {
        return Some(Say::NoDriver.text(platform));
    }
    // On Windows a driver that plays is the input too.
    input_devices(platform, devices).is_empty().then(|| {
        t(
            "No audio device records on this Mac. Connect your audio interface, then choose it in Audio configuration.",
        )
    })
}

/// The note above the lists: what is missing among the `devices` they show, if anything is, then
/// what the lists are, and why the device chosen did not load, if it did not.
pub fn note(platform: Platform, devices: &[Device], failed: Option<&Device>) -> String {
    let note = match platform {
        Platform::Windows => t(
            "The ASIO driver is the input and names its channels; the sound goes to its outputs or to a Windows output device. Capabilities are checked again when starting.",
        ),
        Platform::Mac => t(
            "The input device names the input channels, the output device the output channels. Capabilities are checked again when starting.",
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
